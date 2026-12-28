//! How the monthly run hands a month over: `POST /api/import/{month}/{lang}` with the views and the proposal.

mod common;

use common::{Views, articles_file, collect, document, line, most_read_with_a_story};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const TOKEN: &str = "a-token-of-the-tests-with-40-characters-";
const ADDRESS: &str = "/api/import/2026-11/en";

fn app_with_token() -> Application {
    app::testing::configure().with_env("IMPORT_TOKEN", TOKEN).create()
}

fn articles(month: &str, articles: &[Views]) -> Vec<u8> {
    articles_file(&articles.iter().map(|article| line(month, article)).collect::<Vec<_>>())
}

fn november() -> Vec<u8> {
    articles("2026-11", &[Views("Cat", &[60, 40], 5), Views("Café", &[80], 5)])
}

async fn send(
    app: &Application,
    address: &str,
    views: Vec<u8>,
    proposal: impl Into<Vec<u8>>,
) -> TestResponse {
    app.post(address)
        .token(TOKEN)
        .attach("views", Attachment::from_data(views, "views.tsv.gz"))
        .attach("proposal", Attachment::from_data(proposal.into(), "proposal.json"))
        .await
}

async fn assert_nothing_stored(app: &Application) {
    app.assert_database_count("months", 0).await;
    app.assert_database_count("article_views", 0).await;
}

#[laravel::test(app = app_with_token)]
async fn a_month_without_problems_is_stored_and_public(app: Application) {
    send(&app, ADDRESS, november(), document().to_string())
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_header_missing("set-cookie")
        .assert_json(
            json!({"month": "2026-11", "lang": "en", "published": true, "articles": 2, "problems": 0}),
        );
    app.get("/en/2026-11").await.assert_ok().assert_inertia().equals("stories.0.titles.0.title", "Cat");
    app.get("/en/2026").await.assert_ok().assert_inertia().equals("stories.0.titles.0.views", 100);
}

#[laravel::test(app = app_with_token)]
async fn a_month_with_problems_is_stored_but_not_public(app: Application) {
    let mut document = document();
    document["problems"] = json!(["Cat has no views"]);
    send(&app, ADDRESS, november(), document.to_string())
        .await
        .assert_ok()
        .assert_dont_see("Cat")
        .assert_json(
            json!({"month": "2026-11", "lang": "en", "published": false, "articles": 2, "problems": 1}),
        );
    app.get("/en/2026-11").await.assert_not_found();
    app.assert_database_count("article_views", 2).await;
    app.command("month:publish 2026-11").await.assert_successful();
    app.get("/en/2026-11").await.assert_ok();
}

#[laravel::test(app = app_with_token)]
async fn sending_a_month_again_replaces_it(app: Application) {
    send(&app, ADDRESS, november(), document().to_string()).await.assert_ok();
    let mut newer = document();
    newer["stories"][0]["members"][0]["total"] = json!(200);
    send(&app, ADDRESS, articles("2026-11", &[Views("Cat", &[200], 5)]), newer.to_string()).await.assert_ok();
    app.get("/en/2026-11").await.assert_inertia().equals("stories.0.titles.0.views", 200);
    app.assert_database_count("months", 1).await;
    app.assert_database_count("article_views", 1).await;
}

#[laravel::test(app = app_with_token)]
async fn sending_a_month_again_replaces_whether_it_is_public(app: Application) {
    let sound = document();
    let mut with_problems = document();
    with_problems["problems"] = json!(["Cat has no views"]);
    send(&app, ADDRESS, november(), sound.to_string()).await.assert_ok();
    app.get("/en/2026-11").await.assert_ok();

    let answer = send(&app, ADDRESS, november(), with_problems.to_string()).await;
    answer.assert_ok();
    assert_eq!(answer.json()["published"], false);
    app.get("/en/2026-11").await.assert_not_found();

    send(&app, ADDRESS, november(), sound.to_string()).await.assert_ok();
    app.get("/en/2026-11").await.assert_ok();

    app.command("month:hold 2026-11").await.assert_successful();
    app.get("/en/2026-11").await.assert_not_found();
    send(&app, ADDRESS, november(), sound.to_string()).await.assert_ok();
    app.get("/en/2026-11").await.assert_ok();
}

#[laravel::test(app = app_with_token)]
async fn a_kept_year_page_is_forgotten(app: Application) {
    send(&app, ADDRESS, november(), document().to_string()).await.assert_ok();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", 100);
    let newer = articles("2026-11", &[Views("Cat", &[300], 5)]);
    send(&app, ADDRESS, newer, document().to_string()).await.assert_ok();
    app.get("/en/2026").await.assert_inertia().equals("stories.0.titles.0.views", 300);
}

/// The answer must be the one of an address that never existed.
async fn assert_no_such_address(app: &Application) {
    let answer = send(app, ADDRESS, november(), document().to_string()).await;
    let unknown = send(app, "/nowhere/2026-11/en", november(), document().to_string()).await;
    answer.assert_not_found();
    assert_eq!(answer.text(), unknown.text());
    app.get(ADDRESS).await.assert_not_found();
    assert_nothing_stored(app).await;
}

#[laravel::test]
async fn without_a_token_in_the_settings_the_address_does_not_exist(app: Application) {
    assert_no_such_address(&app).await;
}

fn app_with_short_token() -> Application {
    app::testing::configure().with_env("IMPORT_TOKEN", &TOKEN[..31]).create()
}

#[laravel::test(app = app_with_short_token)]
async fn a_short_token_in_the_settings_counts_as_none(app: Application) {
    assert_no_such_address(&app).await;
}

#[laravel::test(app = app_with_token)]
async fn a_missing_or_wrong_token_is_refused_without_a_reason(app: Application) {
    let longer = format!("{TOKEN}x");
    let other = TOKEN.replace('a', "b");
    for token in [None, Some(""), Some(&TOKEN[..32]), Some(&longer), Some(&other)] {
        let mut request = app
            .post(ADDRESS)
            .attach("views", Attachment::from_data(november(), "views.tsv.gz"))
            .attach("proposal", Attachment::from_data(document().to_string(), "proposal.json"));
        if let Some(token) = token {
            request = request.token(token);
        }
        request
            .await
            .assert_status(401)
            .assert_header("www-authenticate", "Bearer")
            .assert_header("cache-control", "no-store")
            .assert_json(json!({"message": "Unauthorized"}));
    }
    assert_nothing_stored(&app).await;
}

/// The form breaks off, so whoever reads it answers something else than 401.
#[laravel::test(app = app_with_token)]
async fn the_token_is_checked_before_the_files_are_read(app: Application) {
    let broken = || {
        app.post(ADDRESS).header("content-type", "multipart/form-data; boundary=cat").body(
            "--cat\r\nContent-Disposition: form-data; name=\"views\"; filename=\"views.tsv.gz\"\r\n\r\nCat",
        )
    };
    broken().await.assert_status(401);
    broken().token(TOKEN).await.assert_status(400);
}

#[laravel::test(app = app_with_token)]
async fn a_document_that_does_not_fit_is_refused_with_the_reason(app: Application) {
    let mut newer = document();
    newer["version"] = json!(99);
    let mut empty = most_read_with_a_story();
    empty["stories"][1]["members"] = json!([]);
    for (address, proposal, reason) in [
        ("/api/import/2026-10/en", document(), "another month or language"),
        ("/api/import/2026-11/pl", document(), "another month or language"),
        (ADDRESS, newer, "version 99"),
        (ADDRESS, empty, "story 2 has no members"),
    ] {
        send(&app, address, november(), proposal.to_string()).await.assert_status(422).assert_see(reason);
    }
    assert_nothing_stored(&app).await;
}

/// The parser quotes the value it stumbled on, and titles of an unpublished month are private.
#[laravel::test(app = app_with_token)]
async fn a_document_that_cannot_be_read_is_refused_without_its_contents(app: Application) {
    let mut broken = document();
    broken["stories"] = json!("Hidden_Owl");
    send(&app, ADDRESS, november(), broken.to_string())
        .await
        .assert_status(422)
        .assert_see("the proposal cannot be read: line 1, column")
        .assert_dont_see("Hidden");
    assert_nothing_stored(&app).await;
}

#[laravel::test(app = app_with_token)]
async fn views_that_cannot_be_read_leave_everything_as_it_was(app: Application) {
    send(&app, ADDRESS, november(), document().to_string()).await.assert_ok();
    let of_another_month = articles("2026-10", &[Views("Cat", &[1], 5)]);
    // With problems the month would no longer be public.
    let mut with_problems = document();
    with_problems["problems"] = json!(["only 3 stories"]);
    send(&app, ADDRESS, of_another_month, with_problems.to_string())
        .await
        .assert_status(422)
        .assert_see("line 2: 31 days, 30 expected")
        .assert_dont_see("Cat");
    app.assert_database_count("article_views", 2).await;
    app.get("/en/2026-11").await.assert_ok().assert_inertia().equals("stories.0.titles.0.title", "Cat");
}

/// The largest proposals are at 2 MB, the limit for bodies that are not uploads.
#[laravel::test(app = app_with_token)]
async fn a_proposal_of_three_megabytes_fits(app: Application) {
    let padded = document().to_string() + &" ".repeat(3 << 20);
    send(&app, ADDRESS, november(), padded).await.assert_ok();
}

/// A public month is sent again with problems and with a title that the database is told to refuse, which names the
/// title in the details of its error. The only test of this file that fails in the server: the reports of
/// another one could arrive here.
#[laravel::test(app = app_with_token)]
async fn a_failure_is_reported_without_what_was_sent_and_changes_nothing(app: Application) {
    send(&app, ADDRESS, november(), document().to_string()).await.assert_ok();
    db::query!("ALTER TABLE article_views ADD CHECK (title <> 'Hidden_Owl')").statement().await.unwrap();
    let mut with_problems = document();
    with_problems["problems"] = json!(["only 3 stories"]);
    let transport = collect();

    let refused = articles("2026-11", &[Views("Dog", &[1], 5), Views("Hidden_Owl", &[2], 5)]);
    let answer = send(&app, ADDRESS, refused, with_problems.to_string()).await;
    answer.assert_server_error().assert_dont_see("Hidden");
    let error = format!("{:?}", answer.error());
    assert!(!error.contains("Hidden"), "{error}");
    let events = transport.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    let event = serde_json::to_string(&events[0]).unwrap();
    assert!(event.contains(ADDRESS), "{event}");
    assert!(!event.contains("Hidden") && !event.contains(TOKEN), "{event}");

    // The views and the month of before are still there, and still public.
    app.assert_database_count("article_views", 2).await;
    app.get("/en/2026-11").await.assert_ok().assert_inertia().equals("stories.0.titles.0.title", "Cat");
    app.get("/en/2026").await.assert_ok().assert_inertia().equals("stories.0.titles.0.views", 100);
}
