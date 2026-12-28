//! Asking small fakes of two providers, to keep the program independent of either.

use std::{thread, time::Duration};

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use tiny_http::{Header, Response, Server};
use wikirecap_pipeline::ai::Ai;

#[derive(Debug, PartialEq, Deserialize, JsonSchema)]
struct Animals {
    names: Vec<String>,
    count: usize,
}

const ANSWER: &str = r#"{"names": ["Cat", "Café"], "count": 2}"#;

/// Answers with the given bodies, one per request, and returns the requests it got.
fn serve(model: &str, answers: Vec<(u16, Value)>) -> (Ai, thread::JoinHandle<Vec<Value>>) {
    let server = Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1/", server.server_addr());
    let requests = thread::spawn(move || {
        let mut requests = Vec::new();
        for (status, answer) in answers {
            let mut request = server.recv_timeout(Duration::from_secs(10)).unwrap().expect("another request");
            requests.push(serde_json::from_reader(request.as_reader()).unwrap());
            let json: Header = "Content-Type: application/json".parse().unwrap();
            let answer = Response::from_string(answer.to_string()).with_status_code(status).with_header(json);
            request.respond(answer).unwrap();
        }
        requests
    });
    (Ai::at(model, url, Duration::ZERO).unwrap(), requests)
}

fn anthropic(text: &str, stop_reason: &str) -> Value {
    json!({
        "id": "1", "type": "message", "role": "assistant", "model": "test", "stop_reason": stop_reason,
        "content": [{"type": "text", "text": text}], "usage": {"input_tokens": 1, "output_tokens": 1}
    })
}

fn openai(text: &str) -> Value {
    json!({
        "id": "1", "object": "chat.completion", "model": "test",
        "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": text}}],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    })
}

#[test]
fn the_name_of_the_model_chooses_the_provider() {
    let expected = Animals { names: vec!["Cat".into(), "Café".into()], count: 2 };

    let (ai, requests) = serve("anthropic::some-model", vec![(200, anthropic(ANSWER, "end_turn"))]);
    assert_eq!(ai.ask::<Animals>("Be brief.", "Which animals?").unwrap(), expected);
    let request = &requests.join().unwrap()[0];
    assert_eq!(request["model"], "some-model");
    assert_eq!(request["output_config"]["format"]["type"], "json_schema");
    assert!(!request.to_string().contains("minimum"), "Anthropic refuses limits of numbers: {request}");

    let (ai, requests) = serve("openai::other-model", vec![(200, openai(ANSWER))]);
    assert_eq!(ai.ask::<Animals>("Be brief.", "Which animals?").unwrap(), expected);
    let request = &requests.join().unwrap()[0];
    assert_eq!(request["model"], "other-model");
    assert_eq!(request["response_format"]["type"], "json_schema");
}

#[test]
fn a_busy_server_is_asked_again() {
    let busy = (529, json!({"error": {"message": "overloaded"}}));
    let (ai, requests) = serve("anthropic::m", vec![busy, (200, anthropic(ANSWER, "end_turn"))]);
    ai.ask::<Animals>("", "Which animals?").unwrap();
    assert_eq!(requests.join().unwrap().len(), 2);
}

#[test]
fn a_server_that_stays_busy_is_given_up() {
    let busy = (429, json!({"error": {"message": "Cat"}}));
    let (ai, requests) = serve("anthropic::m", vec![busy; 5]);
    let error = ai.ask::<Animals>("", "Which animals?").unwrap_err();
    assert_eq!(error.to_string(), "the request failed with status 429 Too Many Requests");
    assert_eq!(requests.join().unwrap().len(), 5, "one question and four repetitions");
}

#[test]
fn says_that_there_is_no_connection() {
    let ai = Ai::at("anthropic::m", "http://127.0.0.1:9/v1/".into(), Duration::ZERO).unwrap();
    let error = ai.ask::<Animals>("", "Which animals?").unwrap_err();
    assert_eq!(error.to_string(), "there is no connection to the model's provider");
}

#[test]
fn a_refused_key_is_not_tried_again() {
    let (ai, requests) = serve("anthropic::m", vec![(401, json!({"error": {"message": "Cat"}}))]);
    let error = ai.ask::<Animals>("", "Which animals?").unwrap_err();
    assert_eq!(error.to_string(), "the request failed with status 401 Unauthorized");
    assert_eq!(requests.join().unwrap().len(), 1);
}

#[test]
fn says_why_an_answer_cannot_be_used() {
    let (ai, _requests) = serve("anthropic::m", vec![(200, anthropic(r#"{"names": ["Ca"#, "max_tokens"))]);
    let error = ai.ask::<Animals>("", "Which animals?").unwrap_err();
    assert_eq!(error.to_string(), "the answer was longer than allowed");

    let (ai, _requests) = serve("anthropic::m", vec![(200, anthropic("I would rather not.", "end_turn"))]);
    let error = ai.ask::<Animals>("", "Which animals?").unwrap_err();
    assert_eq!(error.to_string(), "the answer does not have the expected form");
}
