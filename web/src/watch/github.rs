//! Starts the workflow `Month` and asks how a run is. Errors give only the month and the HTTP status. GitHub's
//! answer and the address asked are left out: both name the repository, which must not reach a log.

use laravel::http::client::{self, PendingRequest};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use super::{Outside, TIMEOUT_SECONDS, agent};
use crate::config::watch::Access;
use crate::languages;

const WORKFLOW: &str = "month.yml";
const BRANCH: &str = "main";

#[derive(Deserialize)]
struct Started {
    workflow_run_id: i64,
}

#[derive(Deserialize)]
struct Run {
    status: String,
    conclusion: Option<String>,
}

/// The number of the run, or none when GitHub started it without telling.
pub async fn start(access: &Access, month: &str) -> laravel::Result<Option<i64>> {
    let languages: Vec<_> = languages::codes().collect();
    let answer = request(access)
        .await?
        .post(format!("/repos/{{owner}}/{{name}}/actions/workflows/{WORKFLOW}/dispatches"))
        .json(json!({"ref": BRANCH, "inputs": {"month": month, "languages": languages.join(",")}}))
        .await
        .with_context(|| format!("the run of {month} could not be started"))?;
    if !answer.successful() {
        let status = answer.status().as_u16();
        return Err(laravel::Error::msg(format!("GitHub answered {status} to the start of {month}")));
    }
    Ok(answer.json::<Started>().ok().map(|started| started.workflow_run_id))
}

/// How a run ended, such as `success` or `failure`; none while it has not.
pub async fn conclusion(access: &Access, month: &str, run: i64) -> laravel::Result<Option<String>> {
    let answer = request(access)
        .await?
        .get(format!("/repos/{{owner}}/{{name}}/actions/runs/{run}"))
        .await
        .with_context(|| format!("GitHub could not be asked about the run of {month}"))?;
    // A run that was deleted would otherwise hold back every later month.
    if answer.status() == 404 {
        return Ok(Some("not found".to_owned()));
    }
    if !answer.successful() {
        let status = answer.status().as_u16();
        return Err(laravel::Error::msg(format!("GitHub answered {status} about the run of {month}")));
    }
    let Ok(run) = answer.json::<Run>() else {
        return Err(laravel::Error::msg(format!("GitHub does not say how the run of {month} is")));
    };
    if run.status != "completed" {
        return Ok(None);
    }
    Ok(Some(run.conclusion.unwrap_or_else(|| "unknown".to_owned())))
}

/// Where a person can look at a run.
pub fn page(access: &Access, run: i64) -> String {
    format!("https://github.com/{}/{}/actions/runs/{run}", access.owner, access.name)
}

async fn request(access: &Access) -> laravel::Result<PendingRequest> {
    let outside = laravel::resolve::<Outside>().await?;
    Ok(client::base_url(&outside.github)
        .redact_url()
        .url_parameters([("owner", &access.owner), ("name", &access.name)])
        .token(&access.token)
        .accept("application/vnd.github+json")
        // From this version on the answer to a start always names the run.
        .header("X-GitHub-Api-Version", "2026-03-10")
        .user_agent(agent())
        .timeout(TIMEOUT_SECONDS.seconds()))
}
