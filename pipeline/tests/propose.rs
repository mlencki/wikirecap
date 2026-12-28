//! The commands `stories` and `propose` on a small extract.

#[expect(dead_code, reason = "only the packing is needed here")]
mod support;

use std::{
    fmt::Write as _,
    fs,
    process::{Command, Output},
};

use serde_json::json;
use support::gzip;
use tempfile::TempDir;
use wikirecap_pipeline::{
    groups,
    links::Links,
    review::{self, question},
    stories,
    top::Top,
};
use wikirecap_shared_types::{Proposal, Review, Split};

const MODEL: &str = "anthropic::test";

/// A folder with a sound extract of 2026-11 in English: every story is one `Cat` and one `Dog`.
/// The links between the articles are saved already, so nothing is asked for.
fn extracted(stories: usize) -> TempDir {
    let dir = TempDir::new().unwrap();
    let month = dir.path().join("extracts/2026-11");
    fs::create_dir_all(&month).unwrap();
    let mut articles =
        "title\tdaily\ttotal\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other\n".to_owned();
    let mut transitions = "prev\tcurr\ttype\tn\n".to_owned();
    for number in 0..stories {
        for (name, best_day) in [("Cat", 2000 - number), ("Dog", 1000 - number)] {
            let daily = format!("{best_day}{}", ";10".repeat(29));
            writeln!(articles, "{name}_{number}\t{daily}\t{}\t1\t0\t0\t0\t0", best_day + 290).unwrap();
        }
        writeln!(transitions, "Cat_{number}\tDog_{number}\tlink\t500").unwrap();
    }
    fs::write(month.join("en-articles.tsv.gz"), gzip(&articles)).unwrap();
    fs::write(month.join("en-transitions.tsv.gz"), gzip(&transitions)).unwrap();
    let manifest = json!({
        "month": "2026-11", "days": 30,
        "settings": {"format": 4, "top": 5000, "daily_top": 200, "min_views": 100},
        "pageviews_rows": 10_000, "pageviews_malformed": 0,
        "wikis": {"en": {
            "clickstream_rows": 10_000, "clickstream_malformed": 0, "articles": 2 * stories,
            "transitions": stories, "kept_articles": 2 * stories, "suspects": 0, "moved_views": 0,
            "unmatched": 0, "kept_transitions": stories, "lowest_top_views": 0, "empty_days": []
        }},
        "sources": []
    });
    fs::write(month.join("manifest.json"), manifest.to_string()).unwrap();

    let top = Top::read(&month, "en", 5000).unwrap();
    let found = stories::find(&top).unwrap();
    assert_eq!(found.len(), stories, "the test data should give one story for every pair");
    let links = dir.path().join("links/2026-11/en.json");
    Links::load_or_fetch(&links, groups::titles(&found), |_| Ok([].into())).unwrap();
    dir
}

/// Saves `review` as the model's answer about the extract in `dir`.
fn save_review(dir: &TempDir, review: &Review) {
    let top = Top::read(&dir.path().join("extracts/2026-11"), "en", 5000).unwrap();
    let question = question(&top, &stories::find(&top).unwrap(), &[]);
    let path = dir.path().join("reviews/2026-11/en.json");
    review::load_or_ask(&path, MODEL, &question, |_| Ok(review.clone())).unwrap();
}

/// No key is passed on, and the proxy does not exist, so no request can leave the computer.
fn run(dir: &TempDir, command: &str, more: &[&str]) -> Output {
    let folder = |name: &str| dir.path().join(name).into_os_string();
    let mut program = Command::new(env!("CARGO_BIN_EXE_wikirecap-pipeline"));
    program.env_clear().env("ALL_PROXY", "http://127.0.0.1:9").env("HTTPS_PROXY", "http://127.0.0.1:9");
    program.args([command, "2026-11", "--model", MODEL]);
    for name in ["extracts", "links", "reviews"] {
        program.arg(format!("--{name}")).arg(folder(name));
    }
    if command == "propose" {
        program.arg("--out").arg(folder("proposals"));
    }
    program.args(more).output().unwrap()
}

fn proposal(dir: &TempDir) -> Proposal {
    serde_json::from_slice(&fs::read(dir.path().join("proposals/2026-11/en.json")).unwrap()).unwrap()
}

fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

#[test]
fn a_sound_month_has_no_problems() {
    let dir = extracted(35);
    let output = run(&dir, "propose", &["--languages", "en"]);
    assert!(output.status.success(), "{}", text(&output));
    let proposal = proposal(&dir);
    assert_eq!(proposal.problems, Vec::<String>::new());
    assert_eq!(proposal.stories.len(), 30, "only the strongest are for the website");
}

#[test]
fn a_month_whose_review_failed_is_not_sound() {
    let dir = extracted(35);
    let output = run(&dir, "propose", &["--languages", "en", "--review"]);
    assert!(text(&output).contains("the stories were not reviewed"), "{}", text(&output));
    let proposal = proposal(&dir);
    assert_eq!(proposal.review, None);
    assert!(
        !proposal.problems.is_empty(),
        "the review failed, but `problems` is empty and {}",
        output.status
    );
    assert!(!output.status.success(), "{}", text(&output));
}

#[test]
fn propose_checks_the_stories_that_the_review_leaves() {
    let dir = extracted(30);
    let split = |title: &str| Split { story: 1, articles: vec![title.into()], reason: "why".into() };
    // Without `Dog_0` only one article is left, and that is not a story.
    save_review(&dir, &Review { splits: vec![split("Dog_0"), split("Invented")], groups: vec![] });
    let output = run(&dir, "propose", &["--languages", "en", "--review"]);
    assert_eq!(proposal(&dir).problems, ["only 29 stories, expected at least 30"], "{}", text(&output));
    assert!(text(&output).contains("1 corrections by AI were rejected"), "{}", text(&output));
}

/// The help of `--languages` says: "A language without a clickstream in a month is skipped."
#[test]
fn a_language_that_the_extract_skipped_is_skipped() {
    let dir = extracted(35);
    for command in ["stories", "propose"] {
        let output = run(&dir, command, &["--languages", "en,nl"]);
        assert!(output.status.success(), "{}", text(&output));
    }
    assert_eq!(proposal(&dir).lang, "en");
}

#[test]
fn an_extract_without_any_chosen_language_is_an_error() {
    let output = run(&extracted(30), "propose", &["--languages", "nl"]);
    assert!(!output.status.success());
    assert!(text(&output).contains("none of the chosen languages"), "{}", text(&output));
}

/// Rows after the monthly top are articles of a single day.
#[test]
fn more_articles_than_the_extract_has_are_refused() {
    let output = run(&extracted(30), "stories", &["--languages", "en", "--top", "5001"]);
    assert!(!output.status.success() && text(&output).contains("--top"), "{}", text(&output));
}

#[test]
fn a_damaged_file_is_reported_without_the_titles_in_it() {
    let dir = extracted(30);
    fs::write(dir.path().join("links/2026-11/en.json"), r#"{"titles": "Secret_Cat", "links": []}"#).unwrap();
    let output = run(&dir, "propose", &["--languages", "en"]);
    let text = text(&output);
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("cannot understand") && text.contains("links/2026-11/en.json"), "{text}");
    assert!(!text.contains("Secret_Cat"), "{text}");
}
