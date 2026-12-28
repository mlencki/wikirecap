mod common;

use app::years::{self, Year, blocks};
use common::{Views, document, extract, import, most_read_of, most_read_with_a_story, views};
use laravel::testing::prelude::*;

fn months(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn all_of(year: u32) -> Vec<String> {
    (1..=12).map(|month| format!("{year}-{month:02}")).collect()
}

#[test]
fn a_month_is_cut_into_blocks_of_seven_days() {
    let blocks = blocks(&months(&["2026-01"])).unwrap();
    assert_eq!(blocks.len(), 5);
    assert_eq!(
        (blocks[0].from.as_str(), blocks[0].to.as_str(), blocks[0].days),
        ("2026-01-01", "2026-01-07", 7)
    );
    assert_eq!(
        (blocks[4].from.as_str(), blocks[4].to.as_str(), blocks[4].days),
        ("2026-01-29", "2026-01-31", 3)
    );
}

#[test]
fn the_last_days_of_a_year_join_the_last_block() {
    let usual = blocks(&all_of(2026)).unwrap();
    assert_eq!(usual.len(), 52);
    assert_eq!(
        (usual[51].from.as_str(), usual[51].to.as_str(), usual[51].days),
        ("2026-12-24", "2026-12-31", 8)
    );
    let leap = blocks(&all_of(2024)).unwrap();
    assert_eq!((leap.len(), leap[51].days), (52, 9));
}

#[test]
fn a_year_that_is_not_over_ends_with_a_shorter_block() {
    let blocks = blocks(&all_of(2026)[..11]).unwrap();
    let last = blocks.last().unwrap();
    assert_eq!((last.from.as_str(), last.to.as_str(), last.days), ("2026-11-26", "2026-11-30", 5));
}

#[test]
fn days_of_a_month_that_is_not_published_are_in_no_block() {
    let blocks = blocks(&months(&["2026-01", "2026-03"])).unwrap();
    assert!(
        blocks.iter().all(|block| !block.from.starts_with("2026-02") && !block.to.starts_with("2026-02"))
    );
    assert!(blocks.iter().any(|block| block.from == "2026-03-01"));
    assert_eq!(blocks.iter().map(|block| block.days).sum::<u32>(), 62);
}

/// The counted months of 2026 in English, and what they add up to.
async fn year() -> (Vec<String>, Year) {
    let months = years::months_of(&years::counted("en").await.unwrap(), "2026");
    let year = years::year("en", &months).await.unwrap();
    (months, year)
}

async fn publish(app: &Application, month: &str) {
    let mut document = document();
    document["month"] = json!(month);
    import(app, &document, "--publish").await;
}

#[laravel::test]
async fn a_year_adds_up_its_published_months(app: Application) {
    publish(&app, "2026-01").await;
    publish(&app, "2026-02").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[10, 20], 5)]).await;
    views(&app, "2026-02", "en", &[Views("Cat", &[50], 5)]).await;
    let (counted, year) = year().await;
    assert_eq!(counted, months(&["2026-01", "2026-02"]));
    let cat = &year.titles[0];
    assert_eq!((cat.title.as_str(), cat.views, cat.best_month.as_str()), ("Cat", 80, "2026-02"));
    assert_eq!(cat.steps.len(), year.steps.len());
    assert_eq!(cat.steps.iter().sum::<u64>(), 80);
    assert_eq!(cat.steps[0], 30);
}

#[laravel::test]
async fn a_held_month_is_not_counted(app: Application) {
    publish(&app, "2026-01").await;
    publish(&app, "2026-02").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[10, 20], 5)]).await;
    views(&app, "2026-02", "en", &[Views("Cat", &[50], 5)]).await;
    app.command("month:hold 2026-02").await.assert_successful();
    let (counted, year) = year().await;
    assert_eq!((counted, year.titles[0].views), (months(&["2026-01"]), 30));
}

#[laravel::test]
async fn an_article_read_only_some_months_counts_zero_elsewhere(app: Application) {
    publish(&app, "2026-01").await;
    publish(&app, "2026-02").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[9], 5)]).await;
    views(&app, "2026-02", "en", &[Views("Cat", &[1], 5), Views("Café", &[5], 5)]).await;
    let (_, year) = year().await;
    let cafe = year.titles.iter().find(|article| article.title == "Café").unwrap();
    assert_eq!((cafe.views, cafe.steps[0], cafe.best_month.as_str()), (5, 0, "2026-02"));
}

#[laravel::test]
async fn traffic_without_a_source_is_left_out(app: Application) {
    publish(&app, "2026-01").await;
    views(
        &app,
        "2026-01",
        "en",
        &[Views("Cat", &[9], 89), Views("Café", &[90], 95), Views("Dog_(film)", &[5], 90)],
    )
    .await;
    let (_, year) = year().await;
    let titles: Vec<_> = year.titles.iter().map(|article| article.title.as_str()).collect();
    assert_eq!(titles, ["Cat"]);
}

#[laravel::test]
async fn only_the_most_read_are_kept(app: Application) {
    publish(&app, "2026-01").await;
    let read: Vec<(String, [u32; 1])> = (0..45).map(|n| (format!("Cat_{n:02}"), [100 - n])).collect();
    let articles: Vec<_> = read.iter().map(|(title, days)| Views(title, days, 5)).collect();
    views(&app, "2026-01", "en", &articles).await;
    let (_, year) = year().await;
    assert_eq!(year.titles.len(), 40);
    assert_eq!((year.titles[0].title.as_str(), year.titles[39].title.as_str()), ("Cat_00", "Cat_39"));
}

#[laravel::test]
async fn a_year_without_published_months_does_not_exist(app: Application) {
    import(&app, &document(), "").await;
    views(&app, "2026-11", "en", &[Views("Cat", &[9], 5)]).await;
    app.get("/en/2026").await.assert_not_found();
    assert!(years::years("en").await.unwrap().is_empty());
    app.command("month:publish 2026-11").await.assert_successful();
    app.get("/en/2026").await.assert_ok();
    assert_eq!(years::years("en").await.unwrap(), ["2026"]);
    app.get("/pl/2026").await.assert_not_found();
}

async fn november(app: &Application) {
    import(app, &document(), "--publish").await;
    views(
        app,
        "2026-11",
        "en",
        &[Views("Cat", &[60, 40], 5), Views("Café", &[30], 5), Views("Dog_(film)", &[7], 5)],
    )
    .await;
}

#[laravel::test]
async fn a_year_has_a_page_with_its_most_read_titles(app: Application) {
    november(&app).await;
    app.get("/en/2026")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Year")
        .equals("year", json!("2026"))
        .equals("covered", json!(["2026-11"]))
        .equals("languages", json!(["en"]))
        .equals("steps.0", json!({"from": "2026-11-01", "to": "2026-11-04", "days": 4}))
        .equals(
            "stories.0.titles.0",
            json!({"title": "Cat", "views": 100, "peak": 25, "steps": [100, 0, 0, 0, 0], "month": "2026-11", "lead": "Cat", "opens": "story"}),
        )
        .equals("stories.1.titles.0.lead", json!("Cat"))
        .equals("stories.1.titles.0.title", json!("Café"))
        .equals("stories.1.titles.0.opens", "article")
        .equals("stories.2.titles.0.title", json!("Dog (film)"))
        .equals("stories.2.titles.0.opens", "month");
}

#[laravel::test]
async fn a_title_read_most_in_a_most_read_month_leads_to_its_story_or_to_that_month(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    let read = [Views("Cat", &[60, 40], 5), Views("Café", &[80], 5), Views("Dog", &[60], 5)];
    views(&app, "2026-11", "en", &read).await;
    let page = app.get("/en/2026").await;
    page.assert_see(r#"<a href="/en/2026-11/Cat">Cat</a>"#)
        .assert_see(r#"<a href="/en/2026-11/Cat">Café</a>"#)
        .assert_see(r#"<a href="/en/2026-11">Dog</a>"#);
    page.assert_inertia()
        .equals("stories.1.titles.0.title", "Café")
        .equals("stories.1.titles.0.lead", "Cat")
        .equals("stories.1.titles.0.opens", "story")
        .equals("stories.2.titles.0.title", "Dog")
        .equals("stories.2.titles.0.opens", "month");
}

/// The page of a story shows sixteen titles. Where articles have views of their own, the year leads to any of them.
#[laravel::test]
async fn a_title_that_its_story_does_not_show_leads_to_the_month(app: Application) {
    let names: Vec<String> = (1..=17).map(|number| format!("Cat_{number}")).collect();
    let titles: Vec<(&str, u64)> = names.iter().map(String::as_str).zip((1..=17).rev()).collect();
    let mut month = most_read_of(&[&titles]);
    import(&app, &month, "--publish").await;
    views(&app, "2026-11", "en", &[Views("Cat_16", &[2], 5), Views("Cat_17", &[1], 5)]).await;
    app.get("/en/2026")
        .await
        .assert_see(r#"<a href="/en/2026-11/Cat_1">Cat 16</a>"#)
        .assert_see(r#"<a href="/en/2026-11">Cat 17</a>"#);
    month["kind"] = json!("stories");
    import(&app, &month, "--publish").await;
    app.get("/en/2026").await.assert_see(r#"<a href="/en/2026-11/Cat_1/Cat_17">Cat 17</a>"#);
}

#[laravel::test]
async fn a_year_without_counted_months_is_not_found_and_a_month_is_no_year(app: Application) {
    november(&app).await;
    for address in ["/en/2025", "/en/20261", "/en/abcd", "/pl/2026", "/pictures/en/2025"] {
        app.get(address).await.assert_not_found();
    }
    app.get("/en/2026-11").await.assert_ok().assert_inertia().component("Month");
}

#[laravel::test]
async fn a_year_describes_itself_and_has_a_picture(app: Application) {
    november(&app).await;
    app.get("/en/2026")
        .await
        .assert_head()
        .title("Most read on English Wikipedia in 2026 · WikiRecap")
        .meta(
            "description",
            "The most read articles of 2026 on the English Wikipedia: Cat, Café, Dog (film).",
        )
        .has("og:image");
    let picture = app.get("/pictures/en/2026").await;
    picture.assert_ok().assert_header("content-type", "image/png");
    assert!(picture.bytes().starts_with(b"\x89PNG"));
    app.get("/sitemaps/en.xml").await.assert_see("/en/2026</loc>");
}

#[laravel::test]
async fn a_year_that_was_shown_follows_what_is_published_and_loaded(app: Application) {
    publish(&app, "2026-01").await;
    publish(&app, "2026-02").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[10], 5)]).await;
    views(&app, "2026-02", "en", &[Views("Cat", &[50], 5)]).await;
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", json!(60));
    app.command("month:hold 2026-02").await.assert_successful();
    app.get("/en/2026").await.assert_inertia().equals("covered", json!(["2026-01"]));
    // Loaded while the month is held.
    views(&app, "2026-02", "en", &[Views("Cat", &[70], 5)]).await;
    app.command("month:publish 2026-02").await.assert_successful();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", json!(80));
    views(&app, "2026-02", "en", &[Views("Cat", &[90], 5)]).await;
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", json!(100));
    publish(&app, "2026-03").await;
    views(&app, "2026-03", "en", &[Views("Cat", &[5], 5)]).await;
    app.get("/en/2026").await.assert_inertia().equals("covered", json!(["2026-01", "2026-02", "2026-03"]));
}

#[laravel::test]
async fn holding_a_month_does_not_bring_back_an_older_page_of_its_year(app: Application) {
    publish(&app, "2026-01").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[10], 5)]).await;
    views(&app, "2026-02", "en", &[Views("Cat", &[50], 5)]).await;
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", json!(10));
    publish(&app, "2026-02").await;
    views(&app, "2026-01", "en", &[Views("Cat", &[20], 5)]).await;
    app.command("month:hold 2026-02").await.assert_successful();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", json!(20));
}

#[laravel::test]
async fn a_published_month_without_views_is_not_part_of_a_year(app: Application) {
    publish(&app, "2026-01").await;
    assert!(years::years("en").await.unwrap().is_empty());
    app.get("/en/2026").await.assert_not_found();
    app.get("/en/2026-01").await.assert_inertia().equals("years", json!([]));
    app.get("/sitemaps/en.xml").await.assert_ok().assert_dont_see("/en/2026</loc>");

    publish(&app, "2026-02").await;
    views(&app, "2026-02", "en", &[Views("Cat", &[50], 5)]).await;
    // Its views are missing in Polish.
    let mut polish = document();
    (polish["month"], polish["lang"]) = (json!("2026-02"), json!("pl"));
    import(&app, &polish, "--publish").await;
    app.get("/en/2026")
        .await
        .assert_inertia()
        .equals("covered", json!(["2026-02"]))
        .equals("languages", json!(["en"]))
        .equals("years", json!(["2026"]));
    app.get("/en/2026-01").await.assert_inertia().equals("years", json!(["2026"]));
}

#[laravel::test]
async fn an_article_without_any_known_visit_stays_in_the_year(app: Application) {
    publish(&app, "2026-01").await;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-01");
    let days = vec!["1"; 31].join(";");
    extract(&dir, "en", &[format!("Cat\t{days}\t31\t0.5\t0\t0\t0\t0\t0")]);
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
    let (_, year) = year().await;
    assert_eq!(year.titles[0].title, "Cat");
}

/// A fifth of the visits have a source other than a search, each time another one.
#[laravel::test]
async fn visits_from_every_known_source_keep_an_article_in_the_year(app: Application) {
    publish(&app, "2026-01").await;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("2026-01");
    let days = vec!["1"; 31].join(";");
    let lines = [
        format!("Cat\t{days}\t31\t0.5\t0\t80\t20\t0\t0"),
        format!("Dog\t{days}\t31\t0.5\t0\t80\t0\t20\t0"),
        format!("Emu\t{days}\t31\t0.5\t0\t80\t0\t0\t20"),
    ];
    extract(&dir, "en", &lines);
    app.command(&format!("views:import {}", dir.display())).await.assert_successful();
    let (_, year) = year().await;
    let titles: Vec<_> = year.titles.iter().map(|article| article.title.as_str()).collect();
    assert_eq!(titles, ["Cat", "Dog", "Emu"]);
}

#[laravel::test]
async fn a_year_that_was_shown_follows_the_stories_of_a_month_imported_again(app: Application) {
    november(&app).await;
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.lead", json!("Cat"));
    let mut newer = document();
    // Now Café is read most and gives the story its name.
    newer["stories"][0]["members"].as_array_mut().unwrap().reverse();
    import(&app, &newer, "--publish").await;
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.lead", json!("Café"));
    // Also when it is published only later.
    import(&app, &document(), "").await;
    app.command("month:publish 2026-11").await.assert_successful();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.lead", json!("Cat"));
}
