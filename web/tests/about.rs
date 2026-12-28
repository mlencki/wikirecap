use laravel::testing::prelude::*;
use serde_json::Value;

fn app_with_log_days() -> Application {
    app::testing::configure().with_envs([("SITE_LOG_DAYS", "7")]).create()
}

#[laravel::test]
async fn pages_set_no_cookies(app: Application) {
    app.get("/about").await.assert_ok().assert_header_missing("set-cookie");
    app.get("/en/2026-11").await.assert_not_found().assert_header_missing("set-cookie");
}

/// The previews of articles bring pictures from Wikimedia, whose servers would set cookies of their own.
#[laravel::test]
async fn browsers_take_no_cookies_from_other_servers(app: Application) {
    app.get("/about").await.assert_header("cross-origin-embedder-policy", "credentialless");
}

#[laravel::test(app = app_with_log_days)]
async fn the_about_page_says_how_long_logs_are_kept(app: Application) {
    app.get("/about")
        .await
        .assert_ok()
        .assert_inertia()
        .component("About")
        .equals("logDays", json!(7))
        // Nothing is published, so there is no month to go back to.
        .equals("home", Value::Null);
}

/// Seen in the page without scripts; a browser test compares its words with those of the other.
#[laravel::test]
async fn the_about_page_shows_the_contact_address_and_the_source_code(app: Application) {
    app.get("/about")
        .await
        .assert_see(r#"<a href="mailto:mateusz@wikirecap.com">mateusz@wikirecap.com</a>"#)
        .assert_see(r#"<a href="https://github.com/mlencki/wikirecap">Source code</a>"#);
}

/// Older months are counted in other ways, and a reader who compares months has to know it.
#[laravel::test]
async fn the_about_page_says_where_each_month_comes_from(app: Application) {
    app.get("/about")
        .await
        .assert_see("For older months there are only page views, so you see the most read articles.")
        .assert_see("Before May 2015 only visits to the desktop site were counted, bots included")
        .assert_see(
            r#"“<a href="https://cricca.disi.unitn.it/datasets/">Cristian Consonni, Alberto Montresor. Wikipedia pagecounts-raw sorted by article.</a>”"#,
        );
}

#[laravel::test]
async fn the_site_has_its_own_icons(app: Application) {
    let page = app.get("/about").await;
    for (link, address) in [
        (r#"<link rel="icon" href="/favicon.ico""#, "/favicon.ico"),
        (r#"<link rel="icon" href="/favicon-32.png""#, "/favicon-32.png"),
        (r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png""#, "/apple-touch-icon.png"),
    ] {
        page.assert_see(link);
        app.get(address).await.assert_ok().assert_header_contains("content-type", "image/");
    }
}
