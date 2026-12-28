use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;

mod common;

use common::{Views, document, import, most_read, most_read_of, most_read_with_a_story, views};

#[laravel::test]
async fn a_published_month_shows_its_stories(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Month")
        .equals("stories.0.titles.0", json!({"title": "Cat", "views": 100, "peak": 75, "daily": [25, 75]}))
        .equals("stories.0.titles.1", json!({"title": "Café", "views": 80, "peak": 60, "daily": [20, 60]}))
        .equals("stories.0.group", Value::Null)
        .equals("stories.0.opens", "story")
        .equals("languages", json!(["en"]));
}

#[laravel::test]
async fn related_stories_of_a_month_have_the_same_number(app: Application) {
    let mut document = document();
    let mut related = document["stories"][0].clone();
    (related["members"][0]["title"], related["members"][1]["title"]) = (json!("Dog"), json!("Emu"));
    document["stories"].as_array_mut().unwrap().push(related);
    document["groups"] = json!([[1, 2]]);
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_inertia()
        .has_count("stories", 2)
        .equals("stories.0.group", 0)
        .equals("stories.1.group", 0);
}

#[laravel::test]
async fn in_a_most_read_month_a_story_of_one_title_opens_wikipedia_and_others_their_page(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Month")
        .has_count("stories", 2)
        .equals("stories.0.titles.1.title", "Café")
        .equals("stories.0.opens", "story")
        .equals("stories.1.titles.0.title", "Dog")
        .equals("stories.1.opens", "wikipedia");
}

#[laravel::test]
async fn a_month_of_any_kind_shows_eight_titles_of_a_story_and_its_page_sixteen(app: Application) {
    let names: Vec<String> = (1..=20).map(|number| format!("Cat_{number}")).collect();
    let titles: Vec<(&str, u64)> = names.iter().map(String::as_str).zip((1..=20).rev()).collect();
    let mut month = most_read_of(&[&titles]);
    for kind in ["most_read", "stories"] {
        month["kind"] = json!(kind);
        import(&app, &month, "--publish").await;
        app.get("/en/2026-11").await.assert_inertia().has_count("stories.0.titles", 8);
        app.get("/en/2026-11/Cat_1").await.assert_inertia().has_count("titles", 16);
    }
}

/// A stored month can have an `opens` beside every story, which is wrong for one that opens Wikipedia.
#[laravel::test]
async fn what_an_older_month_stored_about_the_way_of_its_titles_is_not_read(app: Application) {
    let overview = r#"[
        {"group": null, "opens": "story", "titles": [
            {"title": "Cat", "views": 100, "peak": 75, "daily": [25, 75]},
            {"title": "Café", "views": 80, "peak": 60, "daily": [20, 60]}
        ]},
        {"group": null, "opens": "story", "titles": [
            {"title": "Dog", "views": 60, "peak": 40, "daily": [20, 40]}
        ]}
    ]"#;
    db::query!(
        "INSERT INTO months (month, lang, published, kind, proposal, titles, overview, created_at, updated_at)
         VALUES ('2026-11', 'en', true, 'most_read', '{{}}', '[[\"Cat\", \"Café\"], [\"Dog\"]]',
            {overview}::text::jsonb, now(), now())"
    )
    .insert()
    .await
    .unwrap();
    app.get("/en/2026-11")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("stories.0.titles.0", json!({"title": "Cat", "views": 100, "peak": 75, "daily": [25, 75]}))
        .equals("stories.0.opens", "story")
        .equals("stories.1.opens", "wikipedia");
}

#[laravel::test]
async fn a_month_is_stored_without_what_its_titles_open(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    let stored = db::query!("SELECT overview -> 1 AS story FROM months").select_one().await.unwrap().unwrap();
    let db::Json(story): db::Json<Value> = stored.try_get("story").unwrap();
    let dog = json!({"title": "Dog", "views": 60, "peak": 45, "daily": [15, 45]});
    assert_eq!(story, json!({"group": null, "titles": [dog]}));
}

#[laravel::test]
async fn a_story_of_a_most_read_month_shows_its_titles_without_clicks(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/en/2026-11/Cat")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Story")
        .equals("titles.0", json!({"title": "Cat", "views": 100, "peak": 75, "daily": [25, 75]}))
        .equals("titles.1.title", "Café")
        .equals("clicks", json!([]))
        .equals("opens", "wikipedia");
}

#[laravel::test]
async fn a_most_read_month_has_no_pages_of_articles_and_of_stories_of_one_title(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    for address in
        ["/en/2026-11/Cat/Cat", "/en/2026-11/Cat/Caf%C3%A9", "/en/2026-11/Dog", "/en/2026-11/Dog/Dog"]
    {
        app.get(address).await.assert_not_found();
    }
}

#[laravel::test]
async fn a_month_knows_the_other_published_months_of_its_language(app: Application) {
    import(&app, &document(), "--publish").await;
    let mut october = document();
    october["month"] = json!("2026-10");
    import(&app, &october, "--publish").await;
    let mut december = document();
    december["month"] = json!("2026-12");
    import(&app, &december, "").await;
    // Another language, published in another month: neither is offered here.
    let mut september = document();
    (september["month"], september["lang"]) = (json!("2026-09"), json!("de"));
    import(&app, &september, "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_inertia()
        .equals("months", json!(["2026-10", "2026-11"]))
        .equals("languages", json!(["en"]));
}

#[laravel::test]
async fn an_article_of_a_story_shows_where_its_readers_came_from_and_went(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11/Cat/Caf%C3%A9")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Article")
        .equals("lead", "Cat")
        .equals("story", json!(["Cat", "Café"]))
        .equals("title", json!({"title": "Café", "views": 80, "peak": 60, "daily": [20, 60]}))
        .equals("sources", json!({"search": 9, "external": 5, "internal": 2, "unknown": 4}))
        .equals("incoming", json!([{"title": "Zoo", "clicks": 40}]))
        .equals("outgoing", json!([{"title": "Dog (film)", "clicks": 30}]));
}

#[laravel::test]
async fn an_article_outside_the_story_is_not_found(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11/Cat/Dog").await.assert_status(404);
    app.get("/en/2026-11/Dog/Cat").await.assert_status(404);
}

/// The database refuses a zero byte in a text, and that must not become an error of the server.
#[laravel::test]
async fn an_address_with_a_zero_byte_is_not_found(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11/Cat%00").await.assert_status(404);
}

#[laravel::test]
async fn a_story_has_its_own_address(app: Application) {
    let mut document = document();
    document["stories"][0]["members"][0]["title"] = json!("Cat/Dog_(film)");
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11/Cat%2FDog_(film)")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Story")
        .equals("titles.0.title", "Cat/Dog (film)")
        .equals("titles.1.title", "Café")
        .equals("clicks", json!([{"from": "Cat/Dog (film)", "to": "Café", "clicks": 30}]))
        .equals("opens", "article");
}

#[laravel::test]
async fn an_unknown_or_private_story_is_not_found(app: Application) {
    import(&app, &document(), "").await;
    app.get("/en/2026-11/Cat").await.assert_status(404);
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11/Cat").await.assert_ok();
    // Only the most read article names a story.
    app.get("/en/2026-11/Caf%C3%A9").await.assert_status(404);
}

#[laravel::test]
async fn importing_again_replaces_the_month(app: Application) {
    import(&app, &document(), "--publish").await;
    let mut newer = document();
    newer["stories"][0]["members"][0]["total"] = json!(200);
    newer["stories"][0]["members"][0]["title"] = json!("Dog");
    import(&app, &newer, "--publish").await;
    app.get("/en/2026-11").await.assert_inertia().equals("stories.0.titles.0.views", 200);
    app.get("/en/2026-11/Dog").await.assert_inertia().equals("titles.0.views", 200);
    app.get("/en/2026-11/Cat").await.assert_not_found();
    app.assert_database_count("months", 1).await;
}

#[laravel::test]
async fn the_home_address_leads_to_the_newest_published_month(app: Application) {
    app.get("/").await.assert_not_found();

    let mut october = document();
    october["month"] = json!("2026-10");
    import(&app, &october, "--publish").await;
    import(&app, &document(), "").await;
    app.get("/").await.assert_redirect_to("/en/2026-10");

    import(&app, &document(), "--publish").await;
    app.get("/").await.assert_redirect_to("/en/2026-11");
}

#[laravel::test]
async fn every_page_describes_itself_for_search_engines_and_link_previews(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_head()
        .title("Most read on English Wikipedia, November 2026 · WikiRecap")
        .meta("description", "The stories of November 2026 on the English Wikipedia: Cat.")
        .meta("og:title", "Most read on English Wikipedia, November 2026 · WikiRecap")
        .meta("twitter:card", "summary_large_image")
        .has("canonical");
    app.get("/en/2026-11/Cat")
        .await
        .assert_head()
        .title("Cat and what its readers also read, November 2026 · WikiRecap")
        .meta(
            "description",
            "Articles read together with Cat on the English Wikipedia in November 2026: Café.",
        );
    app.get("/en/2026-11/Cat/Café")
        .await
        .assert_head()
        .title("Café: where its readers came from, November 2026 · WikiRecap")
        .meta("description", "In November 2026 readers came to Café from Zoo, and went on to Dog (film).");
    app.get("/about").await.assert_head().title("About · WikiRecap");
}

#[laravel::test]
async fn a_most_read_month_describes_itself_without_stories(app: Application) {
    import(&app, &most_read(), "--publish").await;
    app.get("/en/2026-11")
        .await
        .assert_head()
        .meta("description", "The most read articles of November 2026 on the English Wikipedia: Cat, Café.");
}

/// Nobody knows what the readers of one of its articles also read.
#[laravel::test]
async fn a_story_of_a_most_read_month_describes_itself_without_its_readers(app: Application) {
    import(&app, &most_read_with_a_story(), "--publish").await;
    app.get("/en/2026-11/Cat")
        .await
        .assert_head()
        .title("Cat and related articles, November 2026 · WikiRecap")
        .meta(
            "description",
            "Most read articles related to Cat on the English Wikipedia in November 2026: Café.",
        )
        .has("canonical");
}

#[laravel::test]
async fn importing_without_publishing_hides_a_published_month(app: Application) {
    import(&app, &document(), "--publish").await;
    app.get("/en/2026-11").await.assert_ok();
    import(&app, &document(), "").await;
    app.get("/en/2026-11").await.assert_not_found();
}

#[laravel::test]
async fn titles_with_signs_of_addresses_have_pages(app: Application) {
    for (title, address) in [("Cat?", "Cat%3F"), ("Cat/Dog", "Cat%2FDog"), ("100%_Cat", "100%25_Cat")] {
        let mut document = document();
        document["stories"][0]["members"][0]["title"] = json!(title);
        import(&app, &document, "--publish").await;
        app.get(format!("/en/2026-11/{address}")).await.assert_ok().assert_inertia().component("Story");
        app.get(format!("/en/2026-11/{address}/{address}"))
            .await
            .assert_ok()
            .assert_inertia()
            .component("Article");
    }
}

#[laravel::test]
async fn an_article_the_review_took_out_is_not_in_the_text_behind_the_page(app: Application) {
    let mut document = document();
    let mut owl = document["stories"][0]["members"][1].clone();
    owl["title"] = json!("Owl");
    document["stories"][0]["members"].as_array_mut().unwrap().push(owl);
    document["review"] =
        json!({"splits": [{"story": 1, "articles": ["Owl"], "reason": "why"}], "groups": []});
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11").await.assert_inertia().equals("background", json!(["Cat", "Café"]));
}

/// The document as it was stored in December 2026, when nothing was stored beside it. Never change the file: a
/// migration must be able to read the documents of then, so a new field of a proposal needs `#[serde(default)]`, or
/// a new `VERSION` and every month imported again.
#[laravel::test]
async fn a_month_stored_long_ago_is_still_shown(app: Application) {
    let stored = include_str!("fixtures/stored-month-v1.json");
    db::query!(
        "INSERT INTO months (month, lang, published, proposal, titles, overview, created_at, updated_at)
         VALUES ('2026-11', 'en', true, {stored}::text::jsonb, '[]', '[]', now(), now())"
    )
    .insert()
    .await
    .unwrap();
    app::imports::cut_stored_months().await.unwrap();
    app.get("/en/2026-11").await.assert_inertia().equals("stories.0.titles.0.title", "Cat");
    app.get("/en/2026-11/Cat/Caf%C3%A9").await.assert_ok();
}

/// A migration cuts them again when the rules for that have changed. Here the document changes instead.
#[laravel::test]
async fn the_kept_year_and_map_follow_months_that_are_cut_again(app: Application) {
    import(&app, &document(), "--publish").await;
    views(&app, "2026-11", "en", &[Views("Café", &[30], 5)]).await;
    db::query!("UPDATE months SET updated_at = '2026-12-03 04:05:06+00'").update().await.unwrap();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.lead", "Cat");
    app.get("/sitemaps/en.xml").await.assert_see("/en/2026-11/Cat</loc>");
    db::query!(
        "UPDATE months SET proposal = jsonb_set(proposal, '{{stories,0,members,0,title}}', '\"Dog\"')"
    )
    .update()
    .await
    .unwrap();
    app::imports::cut_stored_months().await.unwrap();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.lead", "Dog");
    app.get("/sitemaps/en.xml").await.assert_see("/en/2026-11/Dog</loc>").assert_dont_see("Cat");
}

/// A story can have hundreds of articles, and a page shows 16.
#[laravel::test]
async fn a_story_sends_only_the_clicks_between_the_articles_it_shows(app: Application) {
    let mut document = document();
    let member = document["stories"][0]["members"][1].clone();
    for number in 2..18 {
        let mut other = member.clone();
        other["title"] = json!(format!("Dog_{number}"));
        document["stories"][0]["members"].as_array_mut().unwrap().push(other);
    }
    document["stories"][0]["clicks"] = json!([
        {"from": 0, "to": 16, "clicks": 50},
        {"from": 16, "to": 0, "clicks": 40},
        {"from": 0, "to": 15, "clicks": 20},
    ]);
    import(&app, &document, "--publish").await;
    app.get("/en/2026-11/Cat")
        .await
        .assert_inertia()
        .equals("clicks", json!([{"from": "Cat", "to": "Dog 15", "clicks": 20}]));
}

#[laravel::test]
async fn the_picture_a_story_names_exists(app: Application) {
    let mut wrong = Vec::new();
    for title in ["Cat", "Café", "Cat_(film)", "Cat?", "Cat/Dog", "100%_Cat", "Cat%2FDog", "Cat#1"] {
        let mut document = document();
        document["stories"][0]["members"][0]["title"] = json!(title);
        document["stories"][0]["members"][1]["title"] = json!("Zoo");
        import(&app, &document, "--publish").await;
        let page = app.get(format!("/en/2026-11/{}", percent(title))).await;
        page.assert_ok();
        let text = page.text();
        let (_, after) = text.split_once(r#"property="og:image" content=""#).expect("a picture");
        let address = after.split_once('"').unwrap().0;
        let path = &address[address.find("/pictures/").expect("an address of a picture")..];
        if path.contains(' ') {
            wrong.push(format!("{title}: {path} is not a valid address"));
            continue;
        }
        let picture = app.get(path).await;
        if !picture.status().is_success() {
            wrong.push(format!("{title}: {path} answers {}", picture.status()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every byte that is not a letter or a digit is written as `%XX`.
fn percent(title: &str) -> String {
    percent_encoding::utf8_percent_encode(title, percent_encoding::NON_ALPHANUMERIC).to_string()
}
