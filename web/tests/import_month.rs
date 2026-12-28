//! What `month:import` refuses.

mod common;

use common::document;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_file_that_cannot_be_read_is_named(app: Application) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("2026-11-en.json");
    let import = format!("month:import {}", file.display());
    app.command(&import).await.assert_failed().assert_error_output_contains("2026-11-en.json");
    std::fs::write(&file, "{").unwrap();
    app.command(&import).await.assert_failed().assert_error_output_contains("2026-11-en.json");
}

#[laravel::test]
async fn a_document_of_another_version_or_without_a_real_month_is_not_imported(app: Application) {
    for (field, value) in [("version", json!(99)), ("month", json!("2026-13"))] {
        let mut document = document();
        document[field] = value;
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), document.to_string()).unwrap();
        app.command(&format!("month:import {}", file.path().display())).await.assert_failed();
        app.assert_database_count("months", 0).await;
    }
}

#[laravel::test]
async fn a_month_with_problems_is_not_imported_as_public(app: Application) {
    let mut document = document();
    document["problems"] = json!(["Cat has no views"]);
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), document.to_string()).unwrap();
    app.command(&format!("month:import {} --publish", file.path().display()))
        .await
        .assert_failed()
        .assert_error_output_contains("lists 1 problem(s)")
        .assert_error_output_missing("Cat");
    app.assert_database_count("months", 0).await;
}
