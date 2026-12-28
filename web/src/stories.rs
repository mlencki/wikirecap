use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wikirecap_shared_types::{Kind, Member, MemberClicks, Proposal, Review, corrections};

use crate::text::readable;

pub struct Story<'a> {
    /// Related stories have the same number. None without relatives.
    pub group: Option<usize>,
    /// The most read article comes first and gives the story its name.
    pub members: Vec<&'a Member>,
}

/// What a title opens.
#[derive(Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Opens {
    /// The page of its month.
    Month,
    /// The page of its story.
    Story,
    /// Its own view in its story.
    Article,
    Wikipedia,
}

/// Whether a story with this many titles has a page of its own in such a month.
/// Stored months have a row in the table `stories` only for those that had one, so a change needs a migration that
/// cuts them again.
#[must_use]
pub fn has_page(kind: Kind, titles: usize) -> bool {
    match kind {
        Kind::Stories => true,
        // The page of a single title would show nothing that the month does not.
        Kind::MostRead => titles > 1,
    }
}

/// Whether the articles of a story have views of their own in such a month: they are made of clicks.
#[must_use]
pub fn has_articles(kind: Kind) -> bool {
    match kind {
        Kind::Stories => true,
        Kind::MostRead => false,
    }
}

/// What the titles of a story with this many open on the page of its month.
#[must_use]
pub fn opens_in_month(kind: Kind, titles: usize) -> Opens {
    if has_page(kind, titles) { Opens::Story } else { Opens::Wikipedia }
}

/// What the titles of a story open on its page.
#[must_use]
pub fn opens_in_story(kind: Kind) -> Opens {
    if has_articles(kind) { Opens::Article } else { Opens::Wikipedia }
}

/// What the title at this position of a story with this many opens on the page of a year.
#[must_use]
pub fn opens_in_year(kind: Kind, titles: usize, position: usize) -> Opens {
    if !has_page(kind, titles) {
        return Opens::Month;
    }
    if position == 0 {
        return Opens::Story;
    }
    if has_articles(kind) {
        return Opens::Article;
    }
    // The page of a story shows only the first titles.
    if position < IN_STORY { Opens::Story } else { Opens::Month }
}

/// What a month shows, in the words of a sentence about it.
#[must_use]
pub fn content(kind: Kind) -> &'static str {
    match kind {
        Kind::Stories => "stories",
        Kind::MostRead => "most read articles",
    }
}

/// How the page of a story and its picture say what its articles have in common.
pub struct Bond {
    /// After the name of the story.
    pub title: &'static str,
    /// Before the name of the story.
    pub description: &'static str,
    /// Before the name of the Wikipedia.
    pub caption: &'static str,
}

#[must_use]
pub fn bond(kind: Kind) -> Bond {
    match kind {
        Kind::Stories => Bond {
            title: "and what its readers also read",
            description: "Articles read together with",
            caption: "Read together",
        },
        // Without clicks nobody knows what the readers of one article also read.
        Kind::MostRead => Bond {
            title: "and related articles",
            description: "Most read articles related to",
            caption: "Related articles",
        },
    }
}

/// The stories after the review, the one with the most read article first.
#[must_use]
pub fn reviewed(proposal: &Proposal) -> Vec<Story<'_>> {
    let mut stories = match proposal.kind {
        Kind::Stories => corrected(proposal),
        // The corrections take one article for no story and drop it, also when there is no review. In such a month
        // most stories are of one article.
        Kind::MostRead => proposal
            .stories
            .iter()
            .map(|story| Story { group: None, members: story.members.iter().collect() })
            .collect(),
    };
    stories.sort_by(|a, b| {
        let (a, b) = (a.members[0], b.members[0]);
        b.total.cmp(&a.total).then_with(|| a.title.cmp(&b.title))
    });
    stories
}

fn corrected(proposal: &Proposal) -> Vec<Story<'_>> {
    let members = proposal.stories.iter().map(|story| story.members.iter().collect()).collect();
    let nothing = Review::default();
    let review = proposal.review.as_ref().unwrap_or(&nothing);
    let corrected = corrections::apply(members, &proposal.groups, review, |member: &&Member| &member.title);
    let groups: Vec<usize> = corrected.stories.iter().map(|story| story.group).collect();
    let mut stories = Vec::new();
    for story in corrected.stories {
        let has_relatives = groups.iter().filter(|group| **group == story.group).count() > 1;
        stories.push(Story { group: has_relatives.then_some(story.group), members: story.members });
    }
    stories
}

/// Clicks between the members of a story, the strongest first. Members are given by their position in it.
/// A pair that points outside its story is ignored, as corrections that do not fit are.
#[must_use]
pub fn clicks(proposal: &Proposal, story: &Story<'_>) -> Vec<MemberClicks> {
    let position_of: HashMap<&str, usize> = story
        .members
        .iter()
        .enumerate()
        .map(|(position, member)| (member.title.as_str(), position))
        .collect();
    let mut clicks = Vec::new();
    for proposed in &proposal.stories {
        let position = |old: usize| position_of.get(proposed.members.get(old)?.title.as_str()).copied();
        for pair in &proposed.clicks {
            if let (Some(from), Some(to)) = (position(pair.from), position(pair.to)) {
                clicks.push(MemberClicks { from, to, clicks: pair.clicks });
            }
        }
    }
    let title = |position: usize| &story.members[position].title;
    clicks.sort_by(|a, b| {
        b.clicks.cmp(&a.clicks).then_with(|| (title(a.from), title(a.to)).cmp(&(title(b.from), title(b.to))))
    });
    clicks
}

/// How many titles of a story its month gets; more are on the page of the story.
/// `web/resources/js/layout.ts` leaves out those that would be too small.
/// Months keep what was cut with it, so a change needs a migration that cuts them again.
const IN_MONTH: usize = 8;

/// How many titles the page of a story gets at most. `web/resources/js/plan.ts` chooses how many of them it draws.
pub const IN_STORY: usize = 16;

/// A story as `months.overview` keeps it.
#[derive(Serialize, Deserialize)]
pub struct StoredStory {
    /// Related stories have the same number.
    pub group: Option<usize>,
    pub titles: Vec<Title>,
}

#[derive(Serialize, Deserialize, TS)]
pub struct Title {
    pub title: String,
    pub views: u64,
    /// Views on the strongest day.
    pub peak: u64,
    /// Views on every day of the month.
    pub daily: Vec<u64>,
}

impl From<&Member> for Title {
    fn from(member: &Member) -> Self {
        Self {
            title: readable(&member.title),
            views: member.total,
            peak: member.daily.iter().copied().max().unwrap_or(0),
            daily: member.daily.clone(),
        }
    }
}

/// What the page of a month needs of its stories.
#[must_use]
pub fn overview(stories: &[Story<'_>]) -> Vec<StoredStory> {
    let titles =
        |story: &Story| story.members.iter().take(IN_MONTH).map(|member| Title::from(*member)).collect();
    stories.iter().map(|story| StoredStory { group: story.group, titles: titles(story) }).collect()
}

#[cfg(test)]
mod tests {
    use wikirecap_shared_types::{Join, ProposedStory, Sources, Split};

    use super::*;

    fn proposal(splits: &[(usize, &[&str])]) -> Proposal {
        let member = |(title, total): (&str, u64)| Member {
            title: title.into(),
            total,
            daily: vec![total],
            sources: Sources::default(),
            incoming: vec![],
            outgoing: vec![],
        };
        let story = |members: &[(&str, u64)]| ProposedStory {
            strength: 1,
            members: members.iter().copied().map(member).collect(),
            clicks: vec![],
        };
        let split = |&(story, articles): &(usize, &[&str])| Split {
            story,
            articles: articles.iter().map(|&title| title.into()).collect(),
            reason: "why".into(),
        };
        Proposal {
            version: 1,
            pipeline: "0.1.0".into(),
            month: "2026-11".into(),
            lang: "en".into(),
            days: 1,
            kind: Kind::Stories,
            stories: vec![
                story(&[("Gnu", 20), ("Hen", 10)]),
                story(&[("Cat", 90), ("Dog", 80), ("Emu", 70), ("Fox", 60)]),
            ],
            groups: vec![],
            review: Some(Review { splits: splits.iter().map(split).collect(), groups: vec![] }),
            problems: vec![],
        }
    }

    fn members(proposal: &Proposal) -> Vec<Vec<&str>> {
        let stories = reviewed(proposal);
        stories
            .iter()
            .map(|story| story.members.iter().map(|member| member.title.as_str()).collect())
            .collect()
    }

    #[test]
    fn the_story_with_the_most_read_article_comes_first() {
        assert_eq!(members(&proposal(&[])), [vec!["Cat", "Dog", "Emu", "Fox"], vec!["Gnu", "Hen"]]);
    }

    #[test]
    fn a_split_makes_a_story_of_its_own() {
        let proposal = proposal(&[(2, &["Fox", "Emu"])]);
        assert_eq!(members(&proposal), [["Cat", "Dog"], ["Emu", "Fox"], ["Gnu", "Hen"]]);
    }

    #[test]
    fn a_single_article_only_leaves() {
        assert_eq!(members(&proposal(&[(2, &["Emu"]), (1, &["Hen"])])), [["Cat", "Dog", "Fox"]]);
    }

    #[test]
    fn a_split_that_does_not_fit_changes_nothing() {
        let all: &[&str] = &["Gnu", "Hen"];
        let proposal = proposal(&[(0, &["Cat"]), (3, &["Cat"]), (1, &["Gnu", "Cat"]), (1, &[]), (1, all)]);
        assert_eq!(members(&proposal).len(), 2);
        assert_eq!(members(&proposal)[1], ["Gnu", "Hen"]);
    }

    #[test]
    fn clicks_stay_inside_the_story() {
        let mut proposal = proposal(&[(2, &["Fox", "Emu"])]);
        let pair = |from, to, clicks| MemberClicks { from, to, clicks };
        proposal.stories[1].clicks =
            vec![pair(0, 1, 5), pair(1, 0, 9), pair(0, 2, 7), pair(0, 4, 8), pair(2, 3, 6)];
        let stories = reviewed(&proposal);
        assert_eq!(clicks(&proposal, &stories[0]), [pair(1, 0, 9), pair(0, 1, 5)]);
        // Emu and Fox are the first and the second of their own story now.
        assert_eq!(clicks(&proposal, &stories[1]), [pair(0, 1, 6)]);
    }

    #[test]
    fn a_most_read_month_keeps_single_titles_and_takes_no_corrections() {
        let mut proposal = proposal(&[(2, &["Fox", "Emu"])]);
        proposal.kind = Kind::MostRead;
        proposal.groups = vec![vec![1, 2]];
        proposal.stories[0].members.truncate(1);
        assert_eq!(members(&proposal), [vec!["Cat", "Dog", "Emu", "Fox"], vec!["Gnu"]]);
        assert_eq!(groups(&proposal), [None, None]);
    }

    /// Numbers of the groups, in the order of the stories.
    fn groups(proposal: &Proposal) -> Vec<Option<usize>> {
        reviewed(proposal).iter().map(|story| story.group).collect()
    }

    #[test]
    fn groups_that_share_a_story_become_one() {
        let mut proposal = proposal(&[]);
        let third =
            ProposedStory { strength: 1, clicks: vec![], members: proposal.stories[0].members.clone() };
        proposal.stories.push(third);
        assert_eq!(groups(&proposal), [None, None, None]);
        proposal.groups = vec![vec![1, 2], vec![1, 9]];
        assert_eq!(groups(&proposal), [Some(0), Some(0), None]);
        proposal.review =
            Some(Review { splits: vec![], groups: vec![Join { stories: vec![2, 3], reason: "why".into() }] });
        assert_eq!(groups(&proposal), [Some(0), Some(0), Some(0)]);
    }

    #[test]
    fn a_join_of_one_story_makes_no_group() {
        let mut proposal = proposal(&[]);
        let join = |stories| Join { stories, reason: "why".into() };
        proposal.review = Some(Review { splits: vec![], groups: vec![join(vec![1]), join(vec![2, 2])] });
        assert_eq!(groups(&proposal), [None, None]);
    }

    #[test]
    fn the_group_goes_with_the_old_lead() {
        for articles in [["Fox", "Emu"], ["Cat", "Dog"]] {
            let mut proposal = proposal(&[(2, &articles)]);
            proposal.groups = vec![vec![1, 2]];
            assert_eq!(members(&proposal)[1], ["Emu", "Fox"]);
            let groups = groups(&proposal);
            assert!(groups[0].is_some() && groups[0] == groups[2] && groups[1].is_none(), "{groups:?}");
        }
    }

    #[test]
    fn a_group_never_goes_with_a_single_article() {
        for articles in [&["Cat"][..], &["Emu"], &["Dog", "Emu", "Fox"]] {
            let mut proposal = proposal(&[(2, articles)]);
            proposal.groups = vec![vec![1, 2]];
            let groups = groups(&proposal);
            assert!(groups.len() == 2 && groups[0].is_some() && groups[0] == groups[1], "{articles:?} left");
        }
    }

    #[test]
    fn a_story_whose_only_relative_is_gone_has_no_group() {
        let mut proposal = proposal(&[(1, &["Hen"])]);
        proposal.groups = vec![vec![1, 2]];
        assert_eq!(groups(&proposal), [None]);
    }
}
