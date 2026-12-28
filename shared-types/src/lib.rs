//! The document that the pipeline sends to the website, and how its corrections are applied. Both use this crate,
//! so it must stay small: the website should not compile what only the pipeline needs.

pub mod corrections;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Raise it when documents stored before can no longer be read. A new field with `#[serde(default)]` does not need it.
pub const VERSION: u32 = 1;

/// The stories of one month and language as the program found them, for the website.
/// Corrections by AI are kept apart, and the website applies them when it stores the month.
/// Stories are given by their number, counted from 1. In a most read month the stories are final: `groups` and
/// `review` are not used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Proposal {
    pub version: u32,
    /// Version of the program that made the document.
    pub pipeline: String,
    pub month: String,
    pub lang: String,
    pub days: usize,
    /// Missing in documents written before there were two kinds.
    #[serde(default)]
    pub kind: Kind,
    /// In a month of stories the one that stands out most comes first, in a most read month the most read one.
    pub stories: Vec<ProposedStory>,
    /// Numbers of related stories.
    pub groups: Vec<Vec<usize>>,
    /// Corrections by AI, not applied here. Null if there was no review.
    pub review: Option<Review>,
    /// What is wrong with the data. A month with problems must not be published automatically.
    pub problems: Vec<String>,
}

/// What a month is made from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Articles that readers moved between, from the clickstream.
    #[default]
    Stories,
    /// The most read articles: the month has no clickstream, so its stories are not made of clicks.
    MostRead,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ProposedStory {
    /// How far the best day stands out from a usual one, in views. The website does not use it.
    pub strength: u64,
    /// The most read article comes first and gives the story its name.
    pub members: Vec<Member>,
    /// Clicks between the members. Empty in a most read month.
    pub clicks: Vec<MemberClicks>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Member {
    pub title: String,
    pub total: u64,
    /// Views on every day of the month.
    pub daily: Vec<u64>,
    pub sources: Sources,
    /// Where readers came from, strongest first.
    pub incoming: Vec<Transition>,
    /// Where readers went, strongest first.
    pub outgoing: Vec<Transition>,
}

/// Entries to an article in the month.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Sources {
    pub search: u64,
    /// The browser did not say where the reader came from.
    pub empty: u64,
    /// Other Wikimedia pages.
    pub internal: u64,
    pub external: u64,
    pub other: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Transition {
    pub title: String,
    pub clicks: u64,
}

/// Articles are given by their position in the story, counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MemberClicks {
    pub from: usize,
    pub to: usize,
    pub clicks: u64,
}

/// Corrections proposed by the model. Stories are given by their number, counted from 1.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Review {
    pub splits: Vec<Split>,
    pub groups: Vec<Join>,
}

/// Articles that leave a story and become their own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Split {
    pub story: usize,
    pub articles: Vec<String>,
    pub reason: String,
}

/// Stories that belong in one group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Join {
    pub stories: Vec<usize>,
    pub reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_without_a_kind_is_a_month_of_stories() {
        let proposal = Proposal {
            version: VERSION,
            pipeline: "0.1.0".into(),
            month: "2026-11".into(),
            lang: "en".into(),
            days: 30,
            kind: Kind::MostRead,
            stories: vec![],
            groups: vec![],
            review: None,
            problems: vec![],
        };
        let mut document = serde_json::to_value(proposal).unwrap();
        document.as_object_mut().unwrap().remove("kind");
        let read: Proposal = serde_json::from_value(document).unwrap();
        assert_eq!(read.kind, Kind::Stories);
    }

    /// Stored documents and those made outside the pipeline hold these words.
    #[test]
    fn the_kinds_are_written_stories_and_most_read() {
        assert_eq!(serde_json::to_value(Kind::Stories).unwrap(), "stories");
        assert_eq!(serde_json::to_value(Kind::MostRead).unwrap(), "most_read");
    }
}
