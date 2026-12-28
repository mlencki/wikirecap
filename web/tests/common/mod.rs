//! The month every test imports, and how it is imported.
#![allow(dead_code)]

use laravel::testing::prelude::*;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use flate2::Compression;
use flate2::write::GzEncoder;
use sentry::test::TestTransport;
use serde_json::Value;

/// The website as search engines and link previews name it.
pub fn app_at_its_address() -> Application {
    app::testing::configure().with_envs([("APP_URL", "https://example.com")]).create()
}

/// What the reports that `collect` gathers name as the release.
pub const RELEASE: &str = "wikirecap-web@1.2.3";

/// Reports of errors go to this test's own collector, never to Sentry.
pub fn collect() -> Arc<TestTransport> {
    let transport = TestTransport::new();
    let options =
        app::error_reports::options("https://public@sentry.invalid/1", "testing", Some(RELEASE.to_owned()))
            .expect("a valid address")
            .transport(transport.clone());
    sentry::Hub::current().bind_client(Some(Arc::new(options.into())));
    transport
}

pub fn document() -> Value {
    let member = |title: &str, total: u64| {
        json!({
            "title": title, "total": total, "daily": [total / 4, total - total / 4],
            "incoming": [{"title": "Zoo", "clicks": 40}], "outgoing": [{"title": "Dog_(film)", "clicks": 30}],
            "sources": {"search": 9, "empty": 3, "internal": 2, "external": 5, "other": 1}
        })
    };
    json!({
        "version": 1, "pipeline": "0.1.0", "month": "2026-11", "lang": "en", "days": 2,
        "stories": [{"strength": 70, "members": [member("Cat", 100), member("Café", 80)], "clicks": [
            {"from": 0, "to": 1, "clicks": 30}
        ]}],
        "groups": [], "review": null, "problems": []
    })
}

/// The same month without a clickstream: its most read articles, each on its own.
pub fn most_read() -> Value {
    most_read_of(&[&[("Cat", 100)], &[("Café", 80)]])
}

/// Such a month with a story of two titles and one of a single title.
pub fn most_read_with_a_story() -> Value {
    most_read_of(&[&[("Cat", 100), ("Café", 80)], &[("Dog", 60)]])
}

/// A month without a clickstream, made of these stories.
pub fn most_read_of(stories: &[&[(&str, u64)]]) -> Value {
    let member = |&(title, total): &(&str, u64)| {
        json!({
            "title": title, "total": total, "daily": [total / 4, total - total / 4],
            "incoming": [], "outgoing": [],
            "sources": {"search": 0, "empty": 0, "internal": 0, "external": 0, "other": 0}
        })
    };
    let story = |members: &&[(&str, u64)]| {
        let members: Vec<Value> = members.iter().map(member).collect();
        json!({"strength": 70, "clicks": [], "members": members})
    };
    let stories: Vec<Value> = stories.iter().map(story).collect();
    let mut document = document();
    document["kind"] = json!("most_read");
    document["stories"] = json!(stories);
    document
}

pub async fn import(app: &Application, document: &Value, options: &str) {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), document.to_string()).unwrap();
    let command = format!("month:import {} {options}", file.path().display());
    app.command(&command).await.assert_successful();
}

/// One article of an extract: title, views on every day, and visits without a source out of 100.
pub struct Views<'a>(pub &'a str, pub &'a [u32], pub u32);

/// Writes `{lang}-articles.tsv.gz` as the pipeline does, into a directory named after the month.
pub fn extract(dir: &Path, lang: &str, lines: &[String]) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(format!("{lang}-articles.tsv.gz")), articles_file(lines)).unwrap();
}

/// The content of an articles file: a header and these lines, compressed.
pub fn articles_file(lines: &[String]) -> Vec<u8> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    let header = "title\tdaily\ttotal\tdesktop_share\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other";
    writeln!(gz, "{header}").unwrap();
    for line in lines {
        writeln!(gz, "{line}").unwrap();
    }
    gz.finish().unwrap()
}

/// A line of the file. The days given are the first days of the month; the rest had no views.
pub fn line(month: &str, Views(title, daily, empty): &Views) -> String {
    let mut days: Vec<_> = daily.iter().map(u32::to_string).collect();
    days.resize(app::calendar::days_in(month).unwrap(), "0".to_string());
    let total: u32 = daily.iter().sum();
    format!("{title}\t{}\t{total}\t0.5\t{}\t{empty}\t0\t0\t0", days.join(";"), 100 - empty)
}

/// Loads the views of one month in one language.
pub async fn views(app: &Application, month: &str, lang: &str, articles: &[Views<'_>]) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(month);
    extract(&dir, lang, &articles.iter().map(|article| line(month, article)).collect::<Vec<_>>());
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
}
