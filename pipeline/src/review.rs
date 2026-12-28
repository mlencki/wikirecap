use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
    fmt::Write as _,
    path::Path,
};

use anyhow::Result;
use petgraph::{
    algo::bridges::bridges,
    graph::UnGraph,
    visit::{Dfs, EdgeFiltered, EdgeRef, Walker},
};
use serde::{Deserialize, Serialize};
use wikirecap_shared_types::{Review, corrections};

use crate::{
    ai::Ai,
    communities::Edge,
    groups, saved,
    stories::{self, Story},
    top::Top,
};

const INSTRUCTIONS: &str = include_str!("review.md");

/// The strongest click connections shown for every article.
const CONNECTIONS: usize = 3;

/// A weak link to fewer articles is not pointed out: there are many, and the model sees strays by itself.
const MIN_PART: usize = 3;

/// The result of applying a [`Review`].
#[derive(Debug)]
pub struct Reviewed<'a> {
    pub stories: Vec<Story<'a>>,
    pub groups: Vec<Vec<usize>>,
    /// What was changed, to be printed.
    pub applied: Vec<String>,
    /// Corrections that do not fit the data, and why.
    pub rejected: Vec<String>,
}

/// A saved answer is used again only for exactly the same question.
#[derive(Serialize, Deserialize)]
struct Saved {
    model: String,
    instructions: String,
    question: String,
    review: Review,
}

/// Describes the strongest stories and their groups to the model.
#[must_use]
pub fn question(top: &Top, stories: &[Story], groups: &[Vec<usize>]) -> String {
    let connections = connections(top);
    let edges = stories::edges(top);
    let mut text = String::new();
    for (index, story) in stories.iter().take(groups::STORIES).enumerate() {
        let _ = writeln!(text, "STORY {}", index + 1);
        for article in &story.members {
            let is_member = |title: &str| story.members.iter().any(|member| member.title == title);
            let strongest: Vec<_> = connections
                .get(article.title.as_str())
                .into_iter()
                .flatten()
                .filter(|(title, _)| is_member(title))
                .take(CONNECTIONS)
                .map(|(title, count)| format!("{title}: {count}"))
                .collect();
            // `max_by_key` gives the last of equal days, so from the end that is the first one.
            let best_day = (1..=article.daily.len()).rev().max_by_key(|day| article.daily[day - 1]);
            let _ = writeln!(
                text,
                "{} | {} views | day {} | {}",
                article.title,
                article.total,
                best_day.unwrap_or(0),
                strongest.join("; ")
            );
        }
        for (from, to, part) in weak_links(top, &edges, story) {
            let _ = writeln!(text, "WEAK LINK: {from} - {to} | behind it: {}", part.join(", "));
        }
        text.push('\n');
    }
    for group in groups {
        let numbers: Vec<_> = group.iter().map(|index| (index + 1).to_string()).collect();
        let _ = writeln!(text, "GROUP: {}", numbers.join(", "));
    }
    text
}

/// The connections that alone hold two parts of a story together, each with the articles of the smaller
/// part. Unrelated topics usually share a story because of such a link.
fn weak_links<'a>(top: &'a Top, edges: &[Edge], story: &Story<'a>) -> Vec<(&'a str, &'a str, Vec<&'a str>)> {
    let mut graph = UnGraph::new_undirected();
    let nodes: HashMap<_, _> = story
        .members
        .iter()
        .map(|article| (article.title.as_str(), graph.add_node(article.title.as_str())))
        .collect();
    for edge in edges {
        let node = |index: usize| nodes.get(top.articles[index].title.as_str());
        if let (Some(&a), Some(&b)) = (node(edge.a), node(edge.b)) {
            graph.add_edge(a, b, ());
        }
    }
    let mut links = Vec::new();
    for link in bridges(&graph) {
        let without_link = EdgeFiltered::from_fn(&graph, |edge| edge.id() != link.id());
        let reachable: HashSet<_> =
            Dfs::new(&without_link, link.source()).iter(&without_link).map(|node| graph[node]).collect();
        let titles = story.members.iter().map(|article| article.title.as_str());
        let (one, other): (Vec<_>, Vec<_>) = titles.partition(|title| reachable.contains(title));
        let part = if one.len() < other.len() { one } else { other };
        if part.len() >= MIN_PART {
            links.push((graph[link.source()], graph[link.target()], part));
        }
    }
    links
}

/// For every article, the others it shares clicks with in either direction, strongest first.
fn connections(top: &Top) -> HashMap<&str, Vec<(&str, u64)>> {
    let mut clicks: HashMap<(usize, usize), u64> = HashMap::new();
    for row in &top.clicks {
        if row.from != row.to {
            *clicks.entry((row.from, row.to)).or_default() += row.count;
            *clicks.entry((row.to, row.from)).or_default() += row.count;
        }
    }
    let title = |index: usize| top.articles[index].title.as_str();
    let mut connections: HashMap<_, Vec<_>> = HashMap::new();
    for ((a, b), count) in clicks {
        connections.entry(title(a)).or_default().push((title(b), count));
    }
    for list in connections.values_mut() {
        list.sort_unstable_by_key(|&(title, count)| (Reverse(count), title));
    }
    connections
}

/// Uses the saved answer if the question is the same, so that a repeated run gives the same stories.
pub fn load_or_ask(
    path: &Path,
    model: &str,
    question: &str,
    ask: impl FnOnce(&str) -> Result<Review>,
) -> Result<Review> {
    // A damaged answer, or one of an older version of this program, is asked for again.
    let saved = saved::read::<Saved>(path).unwrap_or_else(|error| {
        eprintln!("WARNING {error}; asking again");
        None
    });
    if let Some(saved) = saved
        && (saved.model.as_str(), saved.instructions.as_str(), saved.question.as_str())
            == (model, INSTRUCTIONS, question)
    {
        return Ok(saved.review);
    }
    let review = ask(question)?;
    let saved = Saved {
        model: model.to_owned(),
        instructions: INSTRUCTIONS.to_owned(),
        question: question.to_owned(),
        review,
    };
    saved::write(path, &saved)?;
    Ok(saved.review)
}

pub fn ask(ai: &Ai, question: &str) -> Result<Review> {
    ai.ask(INSTRUCTIONS, question)
}

/// Applies the corrections that fit the data. The others are only reported.
#[must_use]
pub fn apply<'a>(stories: Vec<Story<'a>>, groups: &[Vec<usize>], review: &Review) -> Reviewed<'a> {
    let members = stories.into_iter().map(|story| story.members).collect();
    // Counted from 0 here and from 1 in the document.
    let numbers: Vec<Vec<usize>> =
        groups.iter().map(|group| group.iter().map(|story| story + 1).collect()).collect();
    let corrected = corrections::apply(members, &numbers, review, |article| &article.title);
    let mut stories: Vec<_> =
        corrected.stories.into_iter().map(|story| (Story::new(story.members), story.group)).collect();
    stories.sort_by_key(|(story, _)| story.place());
    let (stories, group_of): (Vec<_>, Vec<_>) = stories.into_iter().unzip();
    Reviewed {
        stories,
        groups: groups::collect(&group_of),
        applied: corrected.applied,
        rejected: corrected.rejected,
    }
}

#[cfg(test)]
mod tests {
    use anyhow::bail;
    use proptest::prelude::*;
    use tempfile::TempDir;

    use wikirecap_shared_types::{Join, Split};

    use super::*;
    use crate::top::{Article, Clicks};

    /// Articles get fewer views one after another; `Emu` and `Fox` are read on another day.
    fn top() -> Top {
        let article = |title: &str, daily: [u64; 3]| Article {
            title: title.into(),
            daily: daily.to_vec(),
            total: daily.iter().sum(),
        };
        Top {
            articles: vec![
                article("Cat", [10, 90, 10]),
                article("Dog", [10, 80, 10]),
                article("Emu", [70, 10, 10]),
                article("Fox", [60, 10, 10]),
                article("Gnu", [10, 30, 10]),
                article("Hen", [10, 20, 10]),
            ],
            clicks: vec![
                Clicks { from: 0, to: 1, count: 40 },
                Clicks { from: 1, to: 0, count: 2 },
                Clicks { from: 1, to: 2, count: 5 },
                Clicks { from: 0, to: 0, count: 7 },
            ],
        }
    }

    /// `Cat`, `Dog`, `Emu` and `Fox` are one story, `Gnu` and `Hen` another.
    fn stories(top: &Top) -> Vec<Story<'_>> {
        vec![Story::new(top.articles[..4].iter().collect()), Story::new(top.articles[4..].iter().collect())]
    }

    fn split(story: usize, articles: &[&str]) -> Split {
        Split { story, articles: articles.iter().map(|&title| title.into()).collect(), reason: "why".into() }
    }

    fn titles<'a>(reviewed: &Reviewed<'a>) -> Vec<Vec<&'a str>> {
        let titles = |story: &Story<'a>| story.members.iter().map(|article| article.title.as_str()).collect();
        reviewed.stories.iter().map(titles).collect()
    }

    #[test]
    fn a_split_makes_a_new_story_with_its_own_numbers() {
        let top = top();
        let review = Review { splits: vec![split(1, &["Fox", "Emu"])], groups: vec![] };
        let reviewed = apply(stories(&top), &[], &review);
        assert_eq!(titles(&reviewed), [["Cat", "Dog"], ["Emu", "Fox"], ["Gnu", "Hen"]]);
        assert_eq!(reviewed.stories[0].daily, [20, 170, 20]);
        assert_eq!(reviewed.applied.len(), 1);
        assert_eq!(reviewed.rejected, Vec::<String>::new());
    }

    #[test]
    fn a_single_article_only_leaves() {
        let top = top();
        let review = Review { splits: vec![split(1, &["Emu"]), split(2, &["Hen"])], groups: vec![] };
        let reviewed = apply(stories(&top), &[], &review);
        assert_eq!(titles(&reviewed), [["Cat", "Dog", "Fox"]], "one article is not a story");
    }

    #[test]
    fn a_group_stays_with_the_part_that_gave_the_story_its_name() {
        let top = top();
        let review = Review { splits: vec![split(1, &["Cat", "Dog"])], groups: vec![] };
        let reviewed = apply(stories(&top), &[vec![0, 1]], &review);
        assert_eq!(titles(&reviewed), [["Cat", "Dog"], ["Emu", "Fox"], ["Gnu", "Hen"]]);
        assert_eq!(reviewed.groups, [[0, 2]]);
    }

    #[test]
    fn a_group_never_goes_with_a_single_article() {
        let top = top();
        for articles in [&["Cat"][..], &["Emu"], &["Dog", "Emu", "Fox"]] {
            let review = Review { splits: vec![split(1, articles)], groups: vec![] };
            let reviewed = apply(stories(&top), &[vec![0, 1]], &review);
            assert_eq!(reviewed.stories.len(), 2);
            assert_eq!(reviewed.groups, [[0, 1]], "{articles:?} left");
        }
    }

    #[test]
    fn a_new_group_stays_when_only_its_lead_leaves() {
        let top = top();
        let group = Join { stories: vec![1, 2], reason: "why".into() };
        let review = Review { splits: vec![split(1, &["Cat"])], groups: vec![group] };
        assert_eq!(apply(stories(&top), &[], &review).groups, [[0, 1]]);
    }

    #[test]
    fn an_article_can_leave_a_story_only_once() {
        let top = top();
        let review =
            Review { splits: vec![split(1, &["Emu", "Fox", "Fox"]), split(1, &["Fox"])], groups: vec![] };
        let reviewed = apply(stories(&top), &[], &review);
        assert_eq!(titles(&reviewed), [["Cat", "Dog"], ["Emu", "Fox"], ["Gnu", "Hen"]]);
        assert_eq!((reviewed.applied.len(), reviewed.rejected.len()), (1, 1));
    }

    #[test]
    fn a_group_does_not_go_with_articles_that_leave() {
        let top = top();
        let review = Review { splits: vec![split(1, &["Emu", "Fox"])], groups: vec![] };
        let reviewed = apply(stories(&top), &[vec![0, 1]], &review);
        assert_eq!(titles(&reviewed), [["Cat", "Dog"], ["Emu", "Fox"], ["Gnu", "Hen"]]);
        assert_eq!(reviewed.groups, [[0, 2]]);
    }

    #[test]
    fn only_the_strongest_30_stories_are_reviewed() {
        let article = |number: u64| Article {
            title: format!("Cat_{number}"),
            daily: vec![100 - number],
            total: 100 - number,
        };
        let top = Top { articles: (0..62).map(article).collect(), clicks: vec![] };
        let stories: Vec<_> = top.articles.chunks(2).map(|pair| Story::new(pair.iter().collect())).collect();
        let question = question(&top, &stories, &[]);
        assert!(question.contains("STORY 30\n") && !question.contains("STORY 31\n"), "{question}");

        let group = |stories: &[usize]| Join { stories: stories.to_vec(), reason: "why".into() };
        let review =
            Review { splits: vec![split(31, &["Cat_60"])], groups: vec![group(&[1, 30]), group(&[1, 31])] };
        let reviewed = apply(stories, &[], &review);
        assert_eq!((reviewed.applied.len(), reviewed.rejected.len()), (1, 2), "{:?}", reviewed.rejected);
        assert_eq!(reviewed.stories.len(), 31, "the last one is kept as it is");
    }

    #[test]
    fn stories_can_be_put_in_one_group() {
        let top = top();
        let review =
            Review { splits: vec![], groups: vec![Join { stories: vec![2, 1], reason: "why".into() }] };
        assert_eq!(apply(stories(&top), &[], &review).groups, [[0, 1]]);
    }

    #[test]
    fn corrections_that_do_not_fit_the_data_change_nothing() {
        let top = top();
        let group = |stories: &[usize]| Join { stories: stories.to_vec(), reason: "why".into() };
        let review = Review {
            splits: vec![
                split(1, &["Emu", "Invented"]),
                split(1, &["Gnu"]),
                split(1, &["Cat", "Dog", "Emu", "Fox"]),
                split(1, &[]),
                split(0, &["Cat"]),
                split(3, &["Cat"]),
            ],
            groups: vec![group(&[1, 3]), group(&[1, 1]), group(&[0, 1]), group(&[1]), group(&[])],
        };
        let reviewed = apply(stories(&top), &[], &review);
        assert_eq!(titles(&reviewed), [vec!["Cat", "Dog", "Emu", "Fox"], vec!["Gnu", "Hen"]]);
        assert!(reviewed.groups.is_empty() && reviewed.applied.is_empty());
        assert_eq!(reviewed.rejected.len(), 11, "{:?}", reviewed.rejected);
    }

    #[test]
    fn the_question_shows_every_article_with_its_connections() {
        let top = top();
        let question = question(&top, &stories(&top), &[vec![0, 1]]);
        assert!(question.contains("STORY 1\nCat | 110 views | day 2 | Dog: 42\n"), "{question}");
        assert!(question.contains("Dog | 100 views | day 2 | Cat: 42; Emu: 5\n"), "{question}");
        assert!(question.contains("STORY 2\nGnu | 50 views | day 2 | \n"), "{question}");
        assert!(question.contains("GROUP: 1, 2\n"), "{question}");
    }

    #[test]
    fn the_question_shows_the_three_strongest_connections_and_the_first_of_equal_days() {
        let articles = ["Cat", "Dog", "Emu", "Fox", "Gnu"];
        let articles = articles.map(|title| Article { title: title.into(), daily: vec![1, 9, 9], total: 19 });
        let clicks = [(1, 10), (2, 40), (3, 30), (4, 20)];
        let clicks = clicks.map(|(to, count)| Clicks { from: 0, to, count }).into();
        let top = Top { articles: articles.into(), clicks };
        let question = question(&top, &[Story::new(top.articles.iter().collect())], &[]);
        assert!(question.contains("Cat | 19 views | day 2 | Emu: 40; Fox: 30; Gnu: 20\n"), "{question}");
    }

    #[test]
    fn the_question_points_at_links_that_alone_hold_two_parts_together() {
        let titles = ["Cat", "Dog", "Emu", "Fox", "Gnu", "Hen", "Yak"];
        let articles = titles.iter().zip([900, 800, 700, 600, 500, 400, 300]);
        let articles = articles
            .map(|(title, total)| Article { title: (*title).to_owned(), daily: vec![total], total })
            .collect();
        // Two triangles joined by one link. `Yak` hangs on a link as well, but is only one article.
        let clicks = [(0, 1), (1, 2), (0, 2), (3, 4), (4, 5), (3, 5), (2, 3), (6, 0)];
        let clicks = clicks.map(|(from, to)| Clicks { from, to, count: 90 }).into();
        let top = Top { articles, clicks };
        let story = Story::new(top.articles.iter().collect());
        let question = question(&top, &[story], &[]);
        assert!(question.contains("\nWEAK LINK: Emu - Fox | behind it: Fox, Gnu, Hen\n"), "{question}");
        assert_eq!(question.matches("WEAK LINK").count(), 1, "{question}");
    }

    #[test]
    fn the_same_question_is_asked_only_once() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("2026-11/en.json");
        let review = Review { splits: vec![split(1, &["Emu"])], groups: vec![] };
        let first = load_or_ask(&path, "model", "question", |_| Ok(review.clone())).unwrap();
        assert_eq!(first, review);
        let again = load_or_ask(&path, "model", "question", |_| bail!("no requests expected")).unwrap();
        assert_eq!(again, review);
        let other = load_or_ask(&path, "model", "other question", |_| Ok(Review::default())).unwrap();
        assert_eq!(other, Review::default());
        let other_model = load_or_ask(&path, "new model", "other question", |_| Ok(review.clone())).unwrap();
        assert_eq!(other_model, review);
    }

    #[test]
    fn a_damaged_answer_is_asked_for_again() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("en.json");
        std::fs::write(&path, "{").unwrap();
        load_or_ask(&path, "model", "question", |_| Ok(Review::default())).unwrap();
        load_or_ask(&path, "model", "question", |_| bail!("no requests expected")).unwrap();
    }

    #[test]
    fn a_failed_question_is_not_saved() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("en.json");
        assert!(load_or_ask(&path, "model", "question", |_| bail!("no connection")).is_err());
        assert!(!path.exists());
    }

    /// Stories and articles that exist, and now and then one that does not.
    fn any_review() -> impl Strategy<Value = Review> {
        let articles = vec!["Cat", "Dog", "Emu", "Fox", "Gnu", "Hen", "Yak", "Zebra", "Invented"];
        let articles = prop::collection::vec(prop::sample::select(articles), 0..4);
        let splits = (1_usize..=4, articles).prop_map(|(story, articles)| split(story, &articles));
        let groups = prop::collection::vec(1_usize..=4, 0..4)
            .prop_map(|stories| Join { stories, reason: "why".into() });
        (prop::collection::vec(splits, 0..5), prop::collection::vec(groups, 0..4))
            .prop_map(|(splits, groups)| Review { splits, groups })
    }

    proptest! {
        #[test]
        fn any_review_leaves_sound_stories(review in any_review(), are_grouped in any::<bool>()) {
            let titles_of_stories = [&["Cat", "Dog", "Emu", "Fox"][..], &["Gnu", "Hen"], &["Yak", "Zebra"]];
            let article = |title: &&str| Article { title: (*title).into(), daily: vec![1], total: 1 };
            let articles = titles_of_stories.map(|titles| titles.iter().map(article).collect::<Vec<_>>());
            let stories = articles.iter().map(|members| Story::new(members.iter().collect())).collect();
            let groups = if are_grouped { vec![vec![0, 2]] } else { vec![] };
            let reviewed = apply(stories, &groups, &review);
            let answered = reviewed.applied.len() + reviewed.rejected.len();
            prop_assert_eq!(answered, review.splits.len() + review.groups.len());

            let stories = titles(&reviewed);
            prop_assert!(stories.iter().all(|members| members.len() > 1));
            let members = stories.concat();
            let different: HashSet<_> = members.iter().collect();
            prop_assert_eq!(different.len(), members.len(), "an article is in two stories");

            let grouped = reviewed.groups.concat();
            prop_assert!(grouped.iter().all(|&story| story < stories.len()));
            let different: HashSet<_> = grouped.iter().collect();
            prop_assert_eq!(different.len(), grouped.len(), "a story is in two groups");
        }
    }
}
