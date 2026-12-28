//! What search engines and other programs that do not run scripts get from the server.

mod common;

use common::{Views, app_at_its_address, document, import, most_read_with_a_story, views};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn both_languages(app: &Application) {
    import(app, &document(), "--publish").await;
    let mut polish = document();
    polish["lang"] = json!("pl");
    import(app, &polish, "--publish").await;
}

async fn november_with_views(app: &Application) {
    import(app, &document(), "--publish").await;
    views(
        app,
        "2026-11",
        "en",
        &[Views("Cat", &[60, 40], 5), Views("Café", &[30], 5), Views("Dog", &[7], 5)],
    )
    .await;
}

#[laravel::test]
async fn an_article_has_a_short_title_and_description(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["incoming"] = json!([{"title": "Zoo", "clicks": 40}, {"title": "Owl", "clicks": 20}, {"title": "Emu", "clicks": 10}]);
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11/Cat/Cat")
        .await
        .assert_head()
        .title("Cat: where its readers came from, November 2026 · WikiRecap")
        .meta(
            "description",
            "In November 2026 readers came to Cat from Zoo, Owl, and went on to Dog (film).",
        );
}

#[laravel::test(app = app_at_its_address)]
async fn the_sitemap_is_an_index_of_one_map_per_language(app: Application) {
    both_languages(&app).await;
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "xml")
        .assert_see("<sitemapindex")
        .assert_see("<loc>https://example.com/sitemaps/en.xml</loc>")
        .assert_see("<loc>https://example.com/sitemaps/pl.xml</loc>");
}

#[laravel::test(app = app_at_its_address)]
async fn a_language_map_has_its_months_and_stories_with_their_dates(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["title"] = json!("Cat_(film)");
    import(&app, &document, "--publish").await;
    let mut held = document.clone();
    held["month"] = json!("2026-10");
    import(&app, &held, "").await;
    // A day long past, so that the time of the test cannot pass for it.
    db::query!("UPDATE months SET updated_at = '2026-12-03 04:05:06+00'").update().await.unwrap();
    let map = app.get("/sitemaps/en.xml").await;
    let changed = "<lastmod>2026-12-03T04:05:06Z</lastmod>";
    map.assert_ok()
        .assert_header_contains("content-type", "xml")
        .assert_see(&format!("<loc>https://example.com/en/2026-11</loc>{changed}"))
        .assert_see(&format!("<loc>https://example.com/en/2026-11/Cat_(film)</loc>{changed}"))
        .assert_see("<loc>https://example.com/about</loc>")
        .assert_dont_see("2026-10");
    // Articles stay out: tens of thousands of pages, most of them about the same articles month after month.
    map.assert_dont_see("Caf");
    app.get("/sitemaps/pl.xml").await.assert_not_found();
    app.get("/sitemaps/xx.xml").await.assert_not_found();
}

#[laravel::test(app = app_at_its_address)]
async fn a_most_read_month_is_in_the_map_with_its_stories_that_have_pages(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/sitemaps/en.xml")
        .await
        .assert_see("<loc>https://example.com/en/2026-11</loc>")
        .assert_see("<loc>https://example.com/en/2026-11/Cat</loc>")
        .assert_dont_see("Dog");
}

#[laravel::test(app = app_at_its_address)]
async fn a_new_month_reaches_the_map_that_was_kept(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/sitemaps/en.xml").await.assert_dont_see("2026-10");
    let mut october = document();
    october["month"] = json!("2026-10");
    import(&app, &october, "--publish").await;
    app.get("/sitemaps/en.xml").await.assert_see("<loc>https://example.com/en/2026-10</loc>");
    app.command("month:hold 2026-10").await.assert_successful();
    app.get("/sitemaps/en.xml").await.assert_dont_see("2026-10");
}

#[laravel::test]
async fn a_month_is_a_plain_list_before_its_scripts_run(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["total"] = json!(12345);
    import(&app, &document, "--publish").await;
    let mut october = document.clone();
    october["month"] = json!("2026-10");
    import(&app, &october, "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_ok()
        .assert_see("<h1>What people read on Wikipedia, November 2026</h1>")
        .assert_see(r#"<a href="/en/2026-11/Cat">Cat</a>"#)
        .assert_see("12,345 views")
        .assert_see("Café")
        .assert_see(r#"<a href="/en/2026-10">October 2026</a>"#)
        .assert_see(r#"<a href="/about">About this site</a>"#);
}

#[laravel::test]
async fn a_most_read_month_is_a_plain_list_of_links_to_stories_and_wikipedia(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_see(r#"<a href="/en/2026-11/Cat">Cat</a>"#)
        .assert_see("<li>Café")
        .assert_see(r#"<a href="https://en.wikipedia.org/wiki/Dog">Dog</a>"#);
}

#[laravel::test]
async fn a_story_of_a_most_read_month_lists_its_titles_as_links_to_wikipedia(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/en/2026-11/Cat")
        .await
        .assert_ok()
        .assert_see(r#"<a href="https://en.wikipedia.org/wiki/Cat">Cat</a>"#)
        .assert_see(r#"<a href="https://en.wikipedia.org/wiki/Caf%C3%A9">Café</a>"#)
        .assert_see(r#"<a href="/en/2026-11">All stories</a>"#)
        .assert_dont_see("Clicks between the articles");
}

#[laravel::test]
async fn a_story_lists_its_articles_as_links(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["title"] = json!("Cat/Dog_(film)");
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11/Cat%2FDog_(film)")
        .await
        .assert_ok()
        .assert_see("<h1>What people read on Wikipedia, November 2026: Cat/Dog (film)</h1>")
        .assert_see(r#"<a href="/en/2026-11/Cat%2FDog_(film)/Caf%C3%A9">Café</a>"#)
        .assert_see("80 views")
        .assert_see(r#"<a href="/en/2026-11">All stories</a>"#);
}

#[laravel::test]
async fn an_article_lists_where_its_readers_came_from_and_went(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11/Cat/Caf%C3%A9")
        .await
        .assert_ok()
        .assert_see("<h1>What people read on Wikipedia, November 2026: Café</h1>")
        .assert_see(r#"<a href="https://en.wikipedia.org/wiki/Zoo">Zoo</a>"#)
        .assert_see("40 clicks")
        .assert_see("Search engines")
        // The list is in the language of the Wikipedia, but these words are ours.
        .assert_see(r#"<li lang="en">"#)
        .assert_see(r#"<a href="/en/2026-11/Cat">Back to the story</a>"#);
}

#[laravel::test]
async fn a_year_lists_its_titles_where_they_were_read_most(app: Application) {
    november_with_views(&app).await;
    app.get("/en/2026")
        .await
        .assert_ok()
        .assert_see("<h1>What people read on Wikipedia, 2026</h1>")
        .assert_see(r#"<a href="/en/2026-11/Cat">Cat</a>"#)
        .assert_see(r#"<a href="/en/2026-11/Cat/Caf%C3%A9">Café</a>"#)
        .assert_see(r#"<a href="/en/2026-11">Dog</a>"#)
        .assert_see(r#"<a href="/en/2026-11">November 2026</a>"#);
}

#[laravel::test]
async fn the_about_page_is_text_before_its_scripts_run(app: Application) {
    app.get("/about")
        .await
        .assert_ok()
        .assert_see("<h1>About this site</h1>")
        .assert_see("WikiRecap shows what people read on Wikipedia each month")
        .assert_see("for 14 days");
}

/// The block of structured data of this type.
fn schema(page: &TestResponse, name: &str) -> Value {
    page.assert_head().schema(name);
    page.text()
        .split(r#"type="application/ld+json""#)
        .skip(1)
        .filter_map(|rest| rest.split_once('>')?.1.split_once("</script>"))
        .map(|(block, _)| serde_json::from_str::<Value>(block).unwrap())
        .find(|block| block["@type"] == name)
        .unwrap()
}

#[laravel::test(app = app_at_its_address)]
async fn every_page_names_the_site_for_search_engines(app: Application) {
    import(&app, &document(), "--publish").await;
    for address in ["/en/2026-11", "/about"] {
        let site = schema(&app.get(address).await, "WebSite");
        assert_eq!(site["name"], "WikiRecap");
        assert_eq!(site["url"], "https://example.com/");
    }
}

#[laravel::test(app = app_at_its_address)]
async fn stories_and_articles_have_breadcrumbs(app: Application) {
    import(&app, &document(), "--publish").await;
    let month = ("November 2026", "https://example.com/en/2026-11");
    let story = ("Cat", "https://example.com/en/2026-11/Cat");
    let article = ("Café", "https://example.com/en/2026-11/Cat/Caf%C3%A9");
    for (address, expected) in
        [("/en/2026-11/Cat", vec![month, story]), ("/en/2026-11/Cat/Caf%C3%A9", vec![month, story, article])]
    {
        let crumbs = schema(&app.get(address).await, "BreadcrumbList");
        let items = crumbs["itemListElement"].as_array().unwrap();
        let items: Vec<_> = items
            .iter()
            .map(|item| (item["name"].as_str().unwrap(), item["item"].as_str().unwrap()))
            .collect();
        assert_eq!(items, expected, "{address}");
    }
}

#[laravel::test(app = app_at_its_address)]
async fn a_story_has_one_canonical_address(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["title"] = json!("Cat_(film)");
    import(&app, &document, "--publish").await;
    for address in ["/en/2026-11/Cat_(film)", "/en/2026-11/Cat_%28film%29"] {
        app.get(address).await.assert_head().link("canonical", "https://example.com/en/2026-11/Cat_(film)");
    }
    app.get("/en/2026-11/Cat_%28film%29/Caf%C3%A9")
        .await
        .assert_head()
        .link("canonical", "https://example.com/en/2026-11/Cat_(film)/Caf%C3%A9");
}

#[laravel::test(app = app_at_its_address)]
async fn robots_are_told_where_the_map_is(app: Application) {
    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_see("Sitemap: https://example.com/sitemap.xml");
}

#[laravel::test]
async fn crawlers_for_training_models_are_kept_out_and_others_let_in(app: Application) {
    let robots = app.get("/robots.txt").await.text();
    let group =
        |name: &str| robots.split("\n\n").find(|group| group.contains(&format!("User-agent: {name}\n")));
    assert!(group("*").unwrap().ends_with("\nDisallow:"));
    assert!(group("GPTBot").unwrap().ends_with("\nDisallow: /"));
}

/// An article of the story opens its own view, any other opens Wikipedia.
#[laravel::test]
async fn a_transition_inside_the_story_stays_on_the_site(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["outgoing"] =
        json!([{"title": "Café", "clicks": 30}, {"title": "Zoo", "clicks": 20}]);
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11/Cat/Cat")
        .await
        .assert_see(r#"<a href="/en/2026-11/Cat/Caf%C3%A9">Café</a>"#)
        .assert_see(r#"<a href="https://en.wikipedia.org/wiki/Zoo">Zoo</a>"#);
}

#[laravel::test]
async fn titles_with_signs_of_markup_are_text_in_the_plain_list(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["title"] = json!("<b>Cat</b>_&_\"Dog\"");
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11").await.assert_see_html("&lt;b&gt;Cat&lt;").assert_dont_see_html("<b>Cat");
}

#[laravel::test]
async fn a_year_reaches_the_map_when_its_views_are_loaded(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/sitemaps/en.xml").await.assert_see("/en/2026-11</loc>").assert_dont_see("/en/2026</loc>");
    views(&app, "2026-11", "en", &[Views("Cat", &[60, 40], 5)]).await;
    app.get("/en/2026").await.assert_ok();
    app.get("/sitemaps/en.xml").await.assert_see("/en/2026</loc>");
}
