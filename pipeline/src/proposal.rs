use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    path::Path,
};

use anyhow::{Context, Result};
use serde::Deserialize;
use wikirecap_shared_types::{
    Kind, Member, MemberClicks, Proposal, ProposedStory, Review, Sources, Transition,
};

use crate::{
    groups,
    manifest::{Manifest, too_many_malformed},
    review::Reviewed,
    saved,
    stories::Story,
    top::{Top, TransitionRow, read_table},
    wiki::Wiki,
};

/// The strongest transitions kept for every article, in each direction.
const TRANSITIONS: usize = 12;

const MIN_STORIES: usize = groups::STORIES;
/// Catches stories glued together by a fault. Real ones reached 180 articles in 107 months of English (March 2020,
/// the pandemic), and grew smoothly up to that, so a fault shows as something much bigger.
const MAX_ARTICLES: usize = 250;

/// Everything found in the extract of one month and language.
pub struct Detected<'a> {
    pub top: &'a Top,
    pub stories: Vec<Story<'a>>,
    pub groups: Vec<Vec<usize>>,
    /// Corrections by AI, if there was a review.
    pub review: Option<Review>,
    /// The stories and groups with these corrections, as readers will see them.
    pub reviewed: Reviewed<'a>,
}

/// The JSON schema of [`Proposal`].
#[must_use]
pub fn schema() -> serde_json::Value {
    schemars::schema_for!(Proposal).to_value()
}

/// `dir` is the extract that `manifest` describes. Only the strongest stories are included, with all
/// their articles.
pub fn build(dir: &Path, manifest: &Manifest, wiki: Wiki, detected: &Detected) -> Result<Proposal> {
    let lang = wiki.code();
    let problems = problems(manifest, lang, detected.top, &detected.reviewed.stories)?;
    let stories = &detected.stories[..detected.stories.len().min(groups::STORIES)];
    let mut details = Details::read(dir, lang, stories)?;
    Ok(Proposal {
        version: wikirecap_shared_types::VERSION,
        pipeline: env!("CARGO_PKG_VERSION").to_owned(),
        month: manifest.month.clone(),
        lang: lang.to_owned(),
        days: manifest.days,
        kind: Kind::Stories,
        stories: stories.iter().map(|story| details.describe(story)).collect(),
        groups: detected.groups.iter().map(|group| group.iter().map(|index| index + 1).collect()).collect(),
        review: detected.review.clone(),
        problems,
    })
}

pub fn save(path: &Path, proposal: &Proposal) -> Result<()> {
    saved::write(path, proposal)
}

/// The messages must not contain titles: they are printed in public logs.
fn problems(manifest: &Manifest, lang: &str, top: &Top, stories: &[Story]) -> Result<Vec<String>> {
    let wiki = manifest.wikis.get(lang).with_context(|| format!("the extract has no {lang}"))?;
    let mut problems = Vec::new();
    if !wiki.empty_days.is_empty() {
        problems.push(format!("days without views: {:?}", wiki.empty_days));
    }
    if top.articles.iter().any(|article| article.daily.len() != manifest.days) {
        problems.push(format!("some articles do not have views for all {} days", manifest.days));
    }
    for (dump, malformed, rows) in [
        ("pageviews", manifest.pageviews_malformed, manifest.pageviews_rows),
        ("clickstream", wiki.clickstream_malformed, wiki.clickstream_rows),
    ] {
        if too_many_malformed(rows, malformed) {
            problems.push(format!("{malformed} of {} rows of the {dump} are malformed", rows + malformed));
        }
    }
    if stories.len() < MIN_STORIES {
        problems.push(format!("only {} stories, expected at least {MIN_STORIES}", stories.len()));
    }
    let largest = stories.iter().map(|story| story.members.len()).max().unwrap_or(0);
    if largest > MAX_ARTICLES {
        problems.push(format!("a story has {largest} articles, expected at most {MAX_ARTICLES}"));
    }
    Ok(problems)
}

/// What [`Top`] leaves out: sources, and transitions from and to less read articles.
struct Details {
    sources: HashMap<String, Sources>,
    incoming: HashMap<String, Vec<Transition>>,
    outgoing: HashMap<String, Vec<Transition>>,
}

#[derive(Deserialize)]
struct SourcesRow {
    title: String,
    from_search: u64,
    from_empty: u64,
    from_internal: u64,
    from_external: u64,
    from_other: u64,
}

impl Details {
    fn read(dir: &Path, lang: &str, stories: &[Story]) -> Result<Self> {
        let members = || stories.iter().flat_map(|story| &story.members).map(|article| article.title.clone());
        let mut sources: HashMap<_, _> = members().map(|title| (title, Sources::default())).collect();
        read_table(&dir.join(format!("{lang}-articles.tsv.gz")), |row: SourcesRow| {
            if let Some(sources) = sources.get_mut(&row.title) {
                *sources = Sources {
                    search: row.from_search,
                    empty: row.from_empty,
                    internal: row.from_internal,
                    external: row.from_external,
                    other: row.from_other,
                };
            }
            Ok(())
        })?;

        let mut incoming: HashMap<_, Vec<_>> = members().map(|title| (title, Vec::new())).collect();
        let mut outgoing = incoming.clone();
        read_table(&dir.join(format!("{lang}-transitions.tsv.gz")), |row: TransitionRow| {
            if row.prev != row.curr {
                if let Some(list) = incoming.get_mut(&row.curr) {
                    list.push(Transition { title: row.prev.clone(), clicks: row.n.into() });
                }
                if let Some(list) = outgoing.get_mut(&row.prev) {
                    list.push(Transition { title: row.curr, clicks: row.n.into() });
                }
            }
            Ok(())
        })?;
        Ok(Self { sources, incoming, outgoing })
    }

    fn describe(&mut self, story: &Story) -> ProposedStory {
        let positions: HashMap<_, _> = story
            .members
            .iter()
            .enumerate()
            .map(|(index, article)| (article.title.as_str(), index))
            .collect();
        let mut clicks = BTreeMap::new();
        let mut members = Vec::new();
        for (from, article) in story.members.iter().enumerate() {
            let outgoing = self.outgoing.remove(&article.title).unwrap_or_default();
            for transition in &outgoing {
                if let Some(&to) = positions.get(transition.title.as_str()) {
                    *clicks.entry((from, to)).or_default() += transition.clicks;
                }
            }
            members.push(Member {
                title: article.title.clone(),
                total: article.total,
                daily: article.daily.clone(),
                sources: self.sources.remove(&article.title).unwrap_or_default(),
                incoming: strongest(self.incoming.remove(&article.title).unwrap_or_default()),
                outgoing: strongest(outgoing),
            });
        }
        let clicks =
            clicks.into_iter().map(|((from, to), clicks)| MemberClicks { from, to, clicks }).collect();
        ProposedStory { strength: story.strength, members, clicks }
    }
}

fn strongest(mut transitions: Vec<Transition>) -> Vec<Transition> {
    transitions.sort_by(|a, b| (Reverse(a.clicks), &a.title).cmp(&(Reverse(b.clicks), &b.title)));
    transitions.truncate(TRANSITIONS);
    transitions
}

#[cfg(test)]
mod tests {
    use std::{fmt::Write as _, fs::File, io::Write as _};

    use flate2::{Compression, write::GzEncoder};
    use serde_json::json;
    use tempfile::TempDir;

    use super::*;
    use crate::review;

    const ARTICLES: &str = "title\tdaily\ttotal\tdesktop_share\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other\n\
        Cat\t10;90\t100\t0.2\t50\t20\t5\t3\t1\nDog\t10;70\t80\t0.2\t40\t0\t0\t0\t0\nEmu\t9;9\t18\t0.2\t0\t0\t0\t0\t0\n";

    /// An extract with two related articles. `Zoo` is not among the most read ones, and `Cat` links to itself.
    fn extract(change: impl FnOnce(&mut serde_json::Value)) -> TempDir {
        let dir = TempDir::new().unwrap();
        let mut transitions = "prev\tcurr\ttype\tn\nCat\tDog\tlink\t30\nDog\tCat\tlink\t20\n\
            Zoo\tCat\tlink\t40\nCat\tCat\tlink\t99\n"
            .to_owned();
        for index in 0..20 {
            writeln!(transitions, "Cat\tOther_{index}\tlink\t{}", 10 + index).unwrap();
        }
        for (name, text) in [("en-articles", ARTICLES), ("en-transitions", transitions.as_str())] {
            let file = File::create(dir.path().join(format!("{name}.tsv.gz"))).unwrap();
            let mut file = GzEncoder::new(file, Compression::fast());
            file.write_all(text.as_bytes()).unwrap();
            file.finish().unwrap();
        }
        let mut manifest = json!({
            "month": "2026-11", "days": 2,
            "settings": {"format": 4, "top": 3, "daily_top": 1, "min_views": 1},
            "pageviews_rows": 10_000, "pageviews_malformed": 0,
            "wikis": {"en": {
                "clickstream_rows": 10_000, "clickstream_malformed": 0, "articles": 3, "transitions": 24,
                "kept_articles": 3, "suspects": 0, "moved_views": 0, "unmatched": 0, "kept_transitions": 24,
                "lowest_top_views": 18, "empty_days": []
            }},
            "sources": []
        });
        change(&mut manifest);
        std::fs::write(dir.path().join("manifest.json"), manifest.to_string()).unwrap();
        dir
    }

    fn build_from(dir: &TempDir) -> Result<Proposal> {
        let top = Top::read(dir.path(), "en", 3)?;
        let stories = vec![Story::new(top.articles[..2].iter().collect())];
        build_with(dir, &top, stories, &[])
    }

    fn build_with(dir: &TempDir, top: &Top, stories: Vec<Story>, groups: &[Vec<usize>]) -> Result<Proposal> {
        let manifest = Manifest::load_month(dir.path(), "2026-11".parse()?)?;
        let reviewed = review::apply(stories.clone(), groups, &Review::default());
        let detected = Detected { top, stories, groups: groups.to_vec(), review: None, reviewed };
        build(dir.path(), &manifest, "en".parse().unwrap(), &detected)
    }

    #[test]
    fn describes_every_member_of_a_story() {
        let proposal = build_from(&extract(|_| ())).unwrap();
        assert_eq!((proposal.version, proposal.days, proposal.lang.as_str()), (1, 2, "en"));
        let story = &proposal.stories[0];
        assert_eq!(story.strength, 70);
        assert_eq!(
            story.clicks,
            [MemberClicks { from: 0, to: 1, clicks: 30 }, MemberClicks { from: 1, to: 0, clicks: 20 }]
        );

        let cat = &story.members[0];
        assert_eq!((cat.title.as_str(), cat.total, cat.daily.as_slice()), ("Cat", 100, &[10, 90][..]));
        assert_eq!(cat.sources, Sources { search: 50, empty: 20, internal: 5, external: 3, other: 1 });
        let transition = |title: &str, clicks| Transition { title: title.into(), clicks };
        assert_eq!(cat.incoming, [transition("Zoo", 40), transition("Dog", 20)]);
        assert_eq!(cat.outgoing.len(), TRANSITIONS);
        assert_eq!(cat.outgoing[..2], [transition("Dog", 30), transition("Other_19", 29)]);
    }

    #[test]
    fn groups_use_the_same_numbers_as_corrections() {
        let dir = extract(|_| ());
        let top = Top::read(dir.path(), "en", 3).unwrap();
        let stories = vec![Story::new(vec![&top.articles[0]]), Story::new(vec![&top.articles[1]])];
        let proposal = build_with(&dir, &top, stories, &[vec![0, 1]]).unwrap();
        assert_eq!(proposal.groups, [[1, 2]]);
    }

    #[test]
    fn reports_what_is_wrong_with_the_data() {
        let good = build_from(&extract(|_| ())).unwrap();
        assert_eq!(good.problems, ["only 1 stories, expected at least 30"]);

        let broken = build_from(&extract(|manifest| {
            manifest["days"] = json!(3);
            manifest["pageviews_malformed"] = json!(11);
            manifest["wikis"]["en"]["clickstream_malformed"] = json!(12);
            manifest["wikis"]["en"]["empty_days"] = json!([2]);
        }));
        assert_eq!(
            broken.unwrap().problems,
            [
                "days without views: [2]",
                "some articles do not have views for all 3 days",
                "11 of 10011 rows of the pageviews are malformed",
                "12 of 10012 rows of the clickstream are malformed",
                "only 1 stories, expected at least 30",
            ]
        );
    }

    #[test]
    fn only_a_story_far_bigger_than_real_ones_is_a_problem() {
        let dir = extract(|_| ());
        let top = Top::read(dir.path(), "en", 3).unwrap();
        let problems_with = |size| {
            let stories = vec![Story::new(vec![&top.articles[0]; size])];
            build_with(&dir, &top, stories, &[]).unwrap().problems
        };
        assert_eq!(problems_with(250).len(), 1);
        assert_eq!(problems_with(251)[1], "a story has 251 articles, expected at most 250");
    }

    #[test]
    fn refuses_an_extract_of_something_else() {
        let error = build_from(&extract(|manifest| manifest["month"] = json!("2026-10"))).unwrap_err();
        assert_eq!(error.to_string(), "the extract is of 2026-10, not of 2026-11");
        let error = build_from(&extract(|manifest| manifest["wikis"] = json!({}))).unwrap_err();
        assert_eq!(error.to_string(), "the extract has no en");
    }
}
