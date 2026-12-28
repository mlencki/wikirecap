use std::time::Duration;

use anyhow::{Context, Result, bail};
use backon::{BlockingRetryable, ExponentialBuilder};
use genai::{
    Client, ServiceTarget,
    chat::{ChatMessage, ChatOptions, ChatRequest, JsonSpec, ReasoningEffort, StopReason},
    resolver::{AuthData, Endpoint, ServiceTargetResolver},
    webc,
};
use schemars::{JsonSchema, Schema, generate::SchemaSettings, transform::RecursiveTransform};
use serde::de::DeserializeOwned;
use thiserror::Error;

/// Includes the model's thinking.
const MAX_TOKENS: u32 = 32_000;
const TIMEOUT: Duration = Duration::from_mins(10);
const RETRIES: usize = 4;

/// A language model of any provider.
///
/// This is the only place that knows the library, so that it can be replaced.
pub struct Ai {
    client: Client,
    model: String,
    first_pause: Duration,
}

impl Ai {
    /// `model` is `provider::name`, for example `openai::some-model`. The library reads the key from the
    /// provider's usual environment variable.
    pub fn new(model: &str) -> Result<Self> {
        let client = Client::new().context("cannot prepare the connection")?;
        Ok(Self { client, model: model.to_owned(), first_pause: Duration::from_secs(2) })
    }

    /// Asks another server that speaks the provider's language. For tests.
    pub fn at(model: &str, url: String, first_pause: Duration) -> Result<Self> {
        let resolver = ServiceTargetResolver::from_resolver_fn(
            move |target: ServiceTarget| -> Result<ServiceTarget, genai::resolver::Error> {
                let endpoint = Endpoint::from_owned(url.clone());
                Ok(ServiceTarget { endpoint, auth: AuthData::from_single("test-key"), ..target })
            },
        );
        let client = Client::builder().with_service_target_resolver(resolver).build()?;
        Ok(Self { client, model: model.to_owned(), first_pause })
    }

    /// The outermost message of an error never quotes the question or the answer.
    pub fn ask<T: DeserializeOwned + JsonSchema>(&self, instructions: &str, question: &str) -> Result<T> {
        let request = ChatRequest::new(vec![ChatMessage::system(instructions), ChatMessage::user(question)]);
        let options = ChatOptions::default()
            .with_max_tokens(MAX_TOKENS)
            .with_reasoning_effort(ReasoningEffort::Medium)
            .with_response_format(JsonSpec::new("answer", schema::<T>()));

        // The library is asynchronous and the rest of the program is not.
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        let attempt = || {
            let answer = self.client.exec_chat(&self.model, request.clone(), Some(&options));
            runtime
                .block_on(async { tokio::time::timeout(TIMEOUT, answer).await })
                .map_err(|_| Failure::TimedOut)?
                .map_err(Failure::Request)
        };
        let pauses = ExponentialBuilder::default().with_min_delay(self.first_pause).with_max_times(RETRIES);
        let reply = attempt.retry(pauses).when(Failure::is_temporary).call()?;

        if let Some(StopReason::MaxTokens(_)) = reply.stop_reason {
            bail!("the answer was longer than allowed");
        }
        let text = reply.first_text().context("the answer is empty")?;
        serde_json::from_str(text).context("the answer does not have the expected form")
    }
}

/// Without limits of numbers, which not every provider accepts. The caller has to check them anyway.
fn schema<T: JsonSchema>() -> serde_json::Value {
    let remove_limits = RecursiveTransform(|schema: &mut Schema| {
        for name in ["minimum", "maximum", "format"] {
            schema.remove(name);
        }
    });
    let settings = SchemaSettings::draft2020_12().with_transform(remove_limits);
    settings.into_generator().into_root_schema_for::<T>().to_value()
}

#[derive(Debug, Error)]
enum Failure {
    #[error("there was no answer in time")]
    TimedOut,
    #[error("{}", describe(.0))]
    Request(#[source] genai::Error),
}

/// Never quotes the library's own message, which can contain the question or the answer.
fn describe(error: &genai::Error) -> String {
    if let Some(status) = error.status() {
        return format!("the request failed with status {status}");
    }
    if is_connection_failure(error) {
        return "there is no connection to the model's provider".to_owned();
    }
    match error {
        genai::Error::RequiresApiKey { .. }
        | genai::Error::NoAuthResolver { .. }
        | genai::Error::NoAuthData { .. }
        | genai::Error::Resolver { .. } => "there is no API key for the model".to_owned(),
        _ => "the request failed".to_owned(),
    }
}

/// The request did not reach the provider, so it has cost nothing.
fn is_connection_failure(error: &genai::Error) -> bool {
    matches!(error, genai::Error::WebModelCall { webc_error: webc::Error::Reqwest(error), .. } if error.is_connect())
}

impl Failure {
    /// Asking again costs money, so only failures that can pass by themselves are repeated.
    fn is_temporary(&self) -> bool {
        match self {
            Self::TimedOut => false,
            Self::Request(error) => {
                is_connection_failure(error)
                    || error.status().is_some_and(|status| status.is_server_error() || status.as_u16() == 429)
            }
        }
    }
}
