mod common;

use std::io::Write;

use common::{Views, extract, line, views};
use flate2::Compression;
use flate2::write::GzEncoder;
use laravel::db;
use laravel::testing::prelude::*;

/// Title, the days up to the last one with views, and the total.
async fn stored(month: &str) -> Vec<(String, String, i64)> {
    let rows = db::query!(
        "SELECT title, array_to_string(daily, ';') AS daily, total FROM article_views WHERE month = {month} ORDER BY title"
    )
    .select()
    .await
    .unwrap();
    rows.iter()
        .map(|row| {
            let daily: String = row.try_get("daily").unwrap();
            let read = daily.trim_end_matches(";0").to_string();
            (row.try_get("title").unwrap(), read, row.try_get("total").unwrap())
        })
        .collect()
}

#[laravel::test]
async fn a_month_of_views_is_loaded(app: Application) {
    views(&app, "2026-11", "en", &[Views("Cat", &[10, 20], 5), Views("Café", &[1, 2], 5)]).await;
    assert_eq!(
        stored("2026-11").await,
        [("Café".to_string(), "1;2".to_string(), 3), ("Cat".to_string(), "10;20".to_string(), 30)]
    );
}

/// A real month has about 5,400 articles, and one query stores a thousand.
#[laravel::test]
async fn a_month_of_more_articles_than_one_query_takes_is_loaded(app: Application) {
    let names: Vec<String> = (1..=1001).map(|number| format!("Cat_{number:04}")).collect();
    let articles: Vec<_> = names.iter().map(|name| Views(name, &[1], 5)).collect();
    views(&app, "2026-11", "en", &articles).await;
    let stored: Vec<_> = stored("2026-11").await.into_iter().map(|row| row.0).collect();
    assert_eq!(stored, names);
}

#[laravel::test]
async fn loading_again_replaces_the_month(app: Application) {
    views(&app, "2026-10", "en", &[Views("Dog_(film)", &[4], 5)]).await;
    views(&app, "2026-11", "en", &[Views("Cat", &[10, 20], 5), Views("Café", &[1, 2], 5)]).await;
    views(&app, "2026-11", "en", &[Views("Cat", &[7], 5)]).await;
    assert_eq!(stored("2026-11").await, [("Cat".to_string(), "7".to_string(), 7)]);
    assert_eq!(stored("2026-10").await.len(), 1);
}

#[laravel::test]
async fn titles_with_quotes_are_kept_as_written(app: Application) {
    views(&app, "2026-11", "en", &[Views("\"Cat!\"", &[1], 5), Views("The_\\\"Big\\\"_Cat", &[2], 5)]).await;
    let titles: Vec<_> = stored("2026-11").await.into_iter().map(|row| row.0).collect();
    assert_eq!(titles, ["\"Cat!\"", "The_\\\"Big\\\"_Cat"]);
}

#[laravel::test]
async fn a_damaged_line_stops_the_import(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    let cat = line("2026-11", &Views("Cat", &[1], 5));
    // The sound file is not stored either.
    extract(&dir, "en", std::slice::from_ref(&cat));
    extract(&dir, "pl", &[cat, "Café\t1;2".to_string()]);
    app.command(&format!("views:import {}", dir.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("pl-articles.tsv.gz")
        .assert_error_output_contains("line 3");
    assert_eq!(stored("2026-11").await, []);
}

#[laravel::test]
async fn a_missing_language_is_skipped(app: Application) {
    views(&app, "2026-11", "pl", &[Views("Cat", &[1], 5)]).await;
    assert_eq!(stored("2026-11").await.len(), 1);
}

async fn refused(app: &Application, dir: &std::path::Path) -> laravel::testing::TestCommandResult {
    app.command(&format!("views:import {}", dir.display())).await
}

#[laravel::test]
async fn a_line_without_a_number_for_every_day_stops_the_import(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    extract(&dir, "en", &["Cat\t1;2\t3\t0.5\t95\t5\t0\t0\t0".to_string()]);
    refused(&app, &dir).await.assert_failed().assert_error_output_contains("line 2: 2 days, 30 expected");
    assert_eq!(stored("2026-11").await, []);
}

#[laravel::test]
async fn a_directory_that_is_not_a_month_is_refused(app: Application) {
    let root = tempfile::tempdir().unwrap();
    for name in ["extracts", "2026-13", "2026-1"] {
        let dir = root.path().join(name);
        extract(&dir, "en", &[]);
        refused(&app, &dir).await.assert_failed().assert_error_output_contains("is not a month");
    }
    let empty = root.path().join("2026-11");
    std::fs::create_dir_all(&empty).unwrap();
    refused(&app, &empty).await.assert_failed().assert_error_output_contains("no articles file");
}

#[laravel::test]
async fn a_file_without_articles_does_not_remove_what_is_stored(app: Application) {
    views(&app, "2026-11", "en", &[Views("Cat", &[1], 5)]).await;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    extract(&dir, "en", &[]);
    refused(&app, &dir).await.assert_failed().assert_error_output_contains("no articles in the file");
    assert_eq!(stored("2026-11").await.len(), 1);
}

#[laravel::test]
async fn an_unknown_language_is_named(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    extract(&dir, "en", &[line("2026-11", &Views("Cat", &[1], 5))]);
    app.command(&format!("views:import {} --lang xx", dir.display()))
        .await
        .assert_failed()
        .assert_error_output_contains("the language xx");
}

/// The dumps do not promise valid UTF-8, and a title may hold `\r`.
#[laravel::test]
async fn a_damaged_title_does_not_stop_the_import(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::create(dir.join("en-articles.tsv.gz")).unwrap();
    let mut gz = GzEncoder::new(file, Compression::fast());
    let days = vec!["1"; 30].join(";");
    let header = "title\tdaily\ttotal\tdesktop_share\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other";
    writeln!(gz, "{header}").unwrap();
    for title in [&b"Big\rCat"[..], b"Caf\xFF", b"Dog"] {
        gz.write_all(title).unwrap();
        writeln!(gz, "\t{days}\t30\t0.5\t95\t5\t0\t0\t0").unwrap();
    }
    gz.finish().unwrap();
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
    let titles: Vec<_> = stored("2026-11").await.into_iter().map(|row| row.0).collect();
    assert_eq!(titles, ["Big\rCat", "Caf\u{FFFD}", "Dog"]);
}

#[laravel::test]
async fn views_with_columns_in_another_order_are_not_mixed_up(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    std::fs::create_dir_all(&dir).unwrap();
    let file = std::fs::File::create(dir.join("en-articles.tsv.gz")).unwrap();
    let mut gz = GzEncoder::new(file, Compression::fast());
    let days = vec!["1"; 30].join(";");
    let header = "title\tdaily\ttotal\tdesktop_share\tfrom_empty\tfrom_search\tfrom_internal\tfrom_external\tfrom_other";
    writeln!(gz, "{header}\nCat\t{days}\t30\t0.5\t5\t95\t0\t0\t0").unwrap();
    gz.finish().unwrap();
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
    let rows = db::query!("SELECT from_search FROM article_views").select().await.unwrap();
    assert_eq!(rows[0].try_get::<i64>("from_search").unwrap(), 95, "visits from search engines");
}
