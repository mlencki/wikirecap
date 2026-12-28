use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::Serialize;
use wikirecap_shared_types::Proposal;

use crate::imports::{read_views, refusal, store_month};

/// What the monthly run made for one language.
#[laravel::input]
#[validate(anyone)] // `require_import_token` has already asked who it is
pub struct Handover {
    /// The daily views, `{lang}-articles.tsv.gz` of the extract.
    #[validate(required)]
    views: UploadedFile,
    /// The document of the month, `{lang}.json`.
    #[validate(required)]
    proposal: UploadedFile,
}

/// Counts only: the month may not be public.
#[derive(Serialize)]
pub struct Stored {
    month: String,
    lang: String,
    published: bool,
    articles: usize,
    problems: usize,
}

/// Stores a month in one language and publishes it when its document lists no problems.
pub async fn store(
    Params((month, lang)): Params<(String, String)>,
    Valid(files): Valid<Handover>,
) -> laravel::Result<Json<Stored>> {
    let proposal: Proposal = match serde_json::from_slice(&files.proposal.bytes().await?) {
        Ok(proposal) => proposal,
        // The whole message could quote a title.
        Err(error) => {
            laravel::abort!(
                422,
                "the proposal cannot be read: line {}, column {}",
                error.line(),
                error.column()
            );
        }
    };
    if let Some(reason) = refusal(&proposal) {
        laravel::abort!(422, "{reason}");
    }
    if proposal.month != month || proposal.lang != lang {
        laravel::abort!(422, "the address names another month or language than the proposal");
    }
    let lines = match read_views(files.views.path(), &month) {
        Ok(lines) => lines,
        Err(problem) => laravel::abort!(422, "the views cannot be read: {problem}"),
    };
    let articles = lines.len();
    let problems = proposal.problems.len();
    let published = problems == 0;
    store_month(&proposal, published, &lines).await?;
    Ok(Json(Stored { month, lang, published, articles, problems }))
}
