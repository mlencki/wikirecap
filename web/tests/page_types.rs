//! The TypeScript types of what the server sends to the pages, made from the Rust structs.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use app::http::handlers::{about, articles, months, stories, years};
use ts_rs::{Config, TS};

#[test]
fn the_types_of_the_pages_are_up_to_date() {
    let made = tempfile::tempdir().unwrap();
    // Without this the big numbers would be `bigint`, which JSON never gives.
    let config = Config::new().with_large_int("number").with_out_dir(made.path());
    months::MonthPage::export_all(&config).unwrap();
    stories::StoryPage::export_all(&config).unwrap();
    articles::ArticlePage::export_all(&config).unwrap();
    years::YearPage::export_all(&config).unwrap();
    about::AboutPage::export_all(&config).unwrap();

    let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/js/generated");
    fs::create_dir_all(&kept).unwrap();
    let (new, old) = (files(made.path()), files(&kept));
    if new == old {
        return;
    }
    for name in old.keys() {
        fs::remove_file(kept.join(name)).unwrap();
    }
    for (name, text) in &new {
        fs::write(kept.join(name), text).unwrap();
    }
    panic!("web/resources/js/generated was out of date and is now written again: run the test once more");
}

/// The files of a folder, by name.
fn files(folder: &Path) -> BTreeMap<String, String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|file| {
            let file = file.unwrap();
            (file.file_name().into_string().unwrap(), fs::read_to_string(file.path()).unwrap())
        })
        .collect()
}
