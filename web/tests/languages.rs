mod common;

use app::languages::LANGUAGES;
use common::{Views, document, extract, import, line, views};
use laravel::db;
use laravel::testing::prelude::*;

fn in_language(lang: &str) -> serde_json::Value {
    let mut document = document();
    document["lang"] = json!(lang);
    document
}

#[laravel::test]
async fn every_language_of_the_list_has_its_pages_under_its_own_name(app: Application) {
    for language in LANGUAGES {
        let lang = language.code;
        import(&app, &in_language(lang), "--publish").await;
        app.get(format!("/{lang}/2026-11"))
            .await
            .assert_head()
            .title(&format!("Most read on {} Wikipedia, November 2026 · WikiRecap", language.name))
            .meta(
                "description",
                &format!("The stories of November 2026 on the {} Wikipedia: Cat.", language.name),
            );
        app.get(format!("/{lang}/2026-11/Cat")).await.assert_ok();
        app.get(format!("/{lang}/2026-11/Cat/Café")).await.assert_ok();
        app.get(format!("/pictures/{lang}/2026-11")).await.assert_ok();
    }
}

/// The website skips a language without a file, so one that the pipeline does not make would stay empty in silence.
#[test]
fn the_pipeline_makes_every_language_of_the_list() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../pipeline/src/wiki.rs");
    let pipeline = std::fs::read_to_string(file).unwrap();
    for language in LANGUAGES {
        assert!(pipeline.contains(&format!("code: \"{}\"", language.code)), "{}", language.name);
    }
}

#[laravel::test]
async fn a_language_without_a_published_month_cannot_be_reached(app: Application) {
    import(&app, &document(), "--publish").await;
    import(&app, &in_language("de"), "").await;
    app.get("/de/2026-11").await.assert_not_found();
    app.get("/pictures/de/2026-11").await.assert_not_found();
    app.get("/sitemaps/de.xml").await.assert_not_found();
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/sitemaps/en.xml")
        .assert_dont_see("/sitemaps/de.xml");
    app.get("/en/2026-11").await.assert_inertia().equals("languages", json!(["en"]));
}

#[laravel::test]
async fn a_published_language_is_offered_and_mapped(app: Application) {
    import(&app, &document(), "--publish").await;
    import(&app, &in_language("de"), "--publish").await;
    app.get("/en/2026-11").await.assert_inertia().equals("languages", json!(["de", "en"]));
    app.get("/sitemap.xml").await.assert_see("/sitemaps/de.xml");
    app.get("/sitemaps/de.xml").await.assert_ok().assert_see("/de/2026-11/Cat").assert_dont_see("/about");
}

#[laravel::test]
async fn a_language_that_is_not_on_the_list_is_refused(app: Application) {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), in_language("xx").to_string()).unwrap();
    app.command(&format!("month:import {}", file.path().display()))
        .await
        .assert_failed()
        .assert_error_output_contains("xx");
    app.assert_database_count("months", 0).await;
    app.get("/xx/2026-11").await.assert_not_found();
}

#[laravel::test]
async fn a_year_offers_every_language_that_has_it(app: Application) {
    import(&app, &document(), "--publish").await;
    import(&app, &in_language("de"), "--publish").await;
    views(&app, "2026-11", "en", &[Views("Cat", &[10], 5)]).await;
    views(&app, "2026-11", "de", &[Views("Cat", &[10], 5)]).await;
    app.get("/de/2026")
        .await
        .assert_ok()
        .assert_head()
        .title("Most read on German Wikipedia in 2026 · WikiRecap");
    app.get("/de/2026").await.assert_inertia().equals("languages", json!(["de", "en"]));
}

async fn languages_stored() -> Vec<String> {
    let rows = db::query!("SELECT DISTINCT lang FROM article_views ORDER BY lang").select().await.unwrap();
    rows.iter().map(|row| row.try_get("lang").unwrap()).collect()
}

#[laravel::test]
async fn views_of_every_language_of_the_list_are_loaded(app: Application) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    for lang in ["de", "en", "pt"] {
        extract(&dir, lang, &[line("2026-11", &Views("Cat", &[1], 5))]);
    }
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
    assert_eq!(languages_stored().await, ["de", "en", "pt"]);
}

#[laravel::test]
async fn views_of_one_language_can_be_loaded_alone(app: Application) {
    views(&app, "2026-11", "en", &[Views("Cat", &[7], 5)]).await;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-11");
    extract(&dir, "en", &[line("2026-11", &Views("Café", &[1], 5))]);
    extract(&dir, "fr", &[line("2026-11", &Views("Café", &[1], 5))]);
    app.command(&format!("views:import {} --lang fr", dir.display())).await.assert_successful();
    assert_eq!(languages_stored().await, ["en", "fr"]);
    let cat: i64 = db::query!("SELECT count(*) AS n FROM article_views WHERE lang = 'en' AND title = 'Cat'")
        .select()
        .await
        .unwrap()[0]
        .try_get("n")
        .unwrap();
    assert_eq!(cat, 1, "English was left as it was");
}
