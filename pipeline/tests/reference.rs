//! Compares a real extract of 2026-11 with the results of the earlier prototype.
//!
//! Both are local files that are not in the repository, so this is not part of the
//! normal tests. Run it with `task verify`.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs::{self, File},
    io::{BufRead, BufReader},
    path::PathBuf,
};

use flate2::read::GzDecoder;
use serde_json::Value;
use wikirecap_pipeline::{
    groups,
    links::Links,
    stories,
    titles::unescape,
    top::{Article, Clicks, Top},
};

const TOP: usize = 5000;

/// The prototype joined views by title only, so it lost those of renamed articles.
/// In 2026-11 this concerns 91 of the top articles in EN and 15 in PL.
const MAX_RENAMED: usize = 100;

fn data(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data").join(path)
}

fn rows(path: &str) -> Vec<Vec<String>> {
    let file = File::open(data(path)).unwrap_or_else(|error| panic!("cannot open {path}: {error}"));
    let lines = BufReader::new(GzDecoder::new(file)).lines();
    // The prototype kept the escaped spelling of titles with quotes.
    let cell = |text: &str| String::from_utf8(unescape(text.as_bytes()).into_owned()).unwrap();
    lines.map(|line| line.unwrap().split('\t').map(cell).collect()).collect()
}

fn json(path: PathBuf) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
#[ignore = "needs a real extract; run `task verify`"]
fn the_extract_of_2026_11_matches_the_prototype() {
    let manifest = json(data("extracts/2026-11/manifest.json"));
    let expected =
        json(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/2026-11/expected.json"));
    for wiki in ["pl", "en"] {
        for count in ["clickstream_rows", "articles", "transitions"] {
            assert_eq!(manifest["wikis"][wiki][count], expected[wiki][count], "{wiki} {count}");
        }

        let lowest = manifest["wikis"][wiki]["lowest_top_views"].as_u64().unwrap();
        assert!(lowest >= expected[wiki]["lowest_top_views"].as_u64().unwrap());

        // The month's top articles are the first rows; the rest were kept for a single day.
        let articles = rows(&format!("extracts/2026-11/{wiki}-articles.tsv.gz"));
        let ours: HashMap<&str, &[String]> =
            articles[1..=TOP].iter().map(|row| (row[0].as_str(), &row[1..])).collect();
        let reference = rows(&format!("reference/2026-11/{wiki}-top.tsv.gz"));
        assert_eq!(reference.len(), TOP);
        let (mut common, mut renamed) = (HashSet::new(), 0);
        for row in &reference {
            let Some(article) = ours.get(row[0].as_str()) else {
                // Pushed out by a renamed article, or tied for the last place.
                assert!(row[2].parse::<u64>().unwrap() <= lowest, "{wiki}: {} is missing", row[0]);
                continue;
            };
            common.insert(row[0].as_str());
            let views = |text: &str| text.parse::<u64>().unwrap();
            let is_renamed = views(&article[1]) > views(&row[2]);
            renamed += usize::from(is_renamed);
            // Daily views, their total and the desktop share differ; the sources do not.
            let first_column = if is_renamed { 3 } else { 0 };
            for column in first_column..8 {
                let (left, right) = (&article[column], &row[column + 1]);
                let same_number = || {
                    left.parse::<f64>()
                        .ok()
                        .zip(right.parse::<f64>().ok())
                        .is_some_and(|(a, b)| (a - b).abs() < 1e-9)
                };
                assert!(left == right || same_number(), "{wiki} {}: {left} instead of {right}", row[0]);
            }
        }

        assert!(renamed <= MAX_RENAMED, "{wiki}: {renamed} articles have more views");

        // Both lists hold transitions that start or end at a top article.
        let touching = |rows: &[Vec<String>], count: usize| -> BTreeSet<[String; 3]> {
            rows.iter()
                .filter(|row| common.contains(row[0].as_str()) || common.contains(row[1].as_str()))
                .map(|row| [row[0].clone(), row[1].clone(), row[count].clone()])
                .collect()
        };
        let ours = touching(&rows(&format!("extracts/2026-11/{wiki}-transitions.tsv.gz"))[1..], 3);
        let reference = touching(&rows(&format!("reference/2026-11/{wiki}-touch.tsv.gz")), 2);
        assert!(
            ours == reference,
            "{wiki}: {} transitions differ",
            ours.symmetric_difference(&reference).count()
        );
        println!(
            "{wiki}: {} articles are identical, {renamed} have more views; {} transitions are identical",
            common.len() - renamed,
            ours.len()
        );
    }
}

/// The prototype's own extract. Newer ones contain the views of renamed articles, which changes the stories.
fn reference_top(wiki: &str) -> Top {
    let articles: Vec<_> = rows(&format!("reference/2026-11/{wiki}-top.tsv.gz"))
        .into_iter()
        .map(|row| Article {
            title: row[0].clone(),
            daily: row[1].split(';').map(|views| views.parse().unwrap()).collect(),
            total: row[2].parse().unwrap(),
        })
        .collect();
    let positions: HashMap<_, _> =
        articles.iter().enumerate().map(|(index, article)| (article.title.clone(), index)).collect();
    let clicks = rows(&format!("reference/2026-11/{wiki}-inner.tsv.gz"))
        .iter()
        .map(|row| Clicks {
            from: positions[&row[0]],
            to: positions[&row[1]],
            count: row[2].parse().unwrap(),
        })
        .collect();
    Top { articles, clicks }
}

fn titles(list: &Value) -> Vec<String> {
    let titles = list.as_array().unwrap().iter().map(|title| title.as_str().unwrap().as_bytes());
    titles.map(|title| String::from_utf8(unescape(title).into_owned()).unwrap()).collect()
}

/// Other implementations of Leiden do not match the prototype exactly either.
#[test]
#[ignore = "needs the prototype's results; run `task verify`"]
fn the_stories_of_2026_11_match_the_prototype() {
    let expected = json(data("reference/2026-11/expected-stories.json"));
    for (wiki, required) in [("pl", 65), ("en", 71)] {
        let top = reference_top(wiki);
        let stories = stories::find(&top).unwrap();
        let mut story_of = HashMap::new();
        for (index, story) in stories.iter().enumerate() {
            story_of.extend(story.members.iter().map(|article| (article.title.as_str(), index)));
        }

        let (mut together, mut members) = (0, 0);
        for story in expected[wiki]["stories"].as_array().unwrap() {
            let lead = story_of.get(story["lead"].as_str().unwrap());
            for title in titles(&story["members"]) {
                members += 1;
                together += usize::from(lead.is_some() && story_of.get(title.as_str()) == lead);
            }
        }
        assert!(together >= required, "{wiki}: only {together} of {members} are with their lead");

        // The check above would also pass if everything were one story.
        let largest = stories.iter().map(|story| story.members.len()).max().unwrap();
        assert!(largest <= 150, "{wiki}: a story has {largest} articles");
        for pair in expected[wiki]["must_stay_apart"].as_array().unwrap() {
            let pair = titles(pair);
            let same = story_of.get(pair[0].as_str()) == story_of.get(pair[1].as_str());
            assert!(!same, "{wiki}: {pair:?} are in one story");
        }

        let again = stories::find(&top).unwrap();
        assert_eq!(format!("{stories:?}"), format!("{again:?}"), "{wiki}: the second run differs");
        println!(
            "{wiki}: {together} of {members} with their lead, {} stories, largest {largest}",
            stories.len()
        );
    }
}

#[test]
#[ignore = "needs the extract of 2026-11 and its links; run `task stories -- 2026-11`, then `task verify`"]
fn the_groups_of_2026_11_match_the_prototype() {
    let expected = json(data("reference/2026-11/expected-stories.json"));
    for (wiki, required) in [("pl", 4), ("en", 14)] {
        let top = Top::read(&data("extracts/2026-11"), wiki, 5000).unwrap();
        let stories = stories::find(&top).unwrap();
        let file = data(&format!("links/2026-11/{wiki}.json"));
        let links = Links::load_or_fetch(&file, groups::titles(&stories), |_| {
            anyhow::bail!("links are missing; run `task stories -- 2026-11` first")
        })
        .unwrap();
        let groups = groups::find(&top, &stories, &links);
        let group_of = |lead: &str| {
            let story = stories.iter().position(|story| story.lead().title == lead)?;
            groups.iter().position(|group| group.contains(&story))
        };

        for pair in expected[wiki]["must_stay_apart"].as_array().unwrap() {
            let pair = titles(pair);
            let group = group_of(&pair[0]);
            assert!(group.is_none() || group != group_of(&pair[1]), "{wiki}: {pair:?} are in one group");
        }
        // Politics in EN was one large group that also pulled in general articles, so four pairs are apart.
        let pairs = expected[wiki]["joined_pairs"].as_array().unwrap();
        let mut joined_pairs = 0;
        for pair in pairs {
            let (a, b) = (pair["a"].as_str().unwrap(), pair["b"].as_str().unwrap());
            let joined = group_of(a).is_some() && group_of(a) == group_of(b);
            joined_pairs += usize::from(joined);
            if !joined {
                println!("{wiki}: {a} and {b} are no longer in one group");
            }
        }
        println!("{wiki}: {joined_pairs} of {} pairs are in one group", pairs.len());
        assert!(joined_pairs >= required, "{wiki}: only {joined_pairs} of {} pairs", pairs.len());
    }
}
