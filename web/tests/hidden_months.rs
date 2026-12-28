//! A month that is not published shows nowhere.

mod common;

use common::{Views, document, import, views};
use laravel::testing::prelude::*;
use serde_json::Value;

/// As on the live site, where an error does not explain itself.
fn live_app() -> Application {
    app::testing::configure().with_envs([("APP_DEBUG", "false")]).create()
}

/// A month whose every title is known only from it.
fn hidden(month: &str, lang: &str) -> Value {
    let text = document().to_string();
    let text = text.replace("Cat", "Hidden_Owl").replace("Café", "Hidden_Hen");
    let text = text.replace("Zoo", "Hidden_Emu").replace("Dog", "Hidden_Fox");
    let mut document: Value = serde_json::from_str(&text).unwrap();
    document["month"] = json!(month);
    document["lang"] = json!(lang);
    document
}

/// October 2026 is published in English.
async fn october(app: &Application) {
    let mut document = document();
    document["month"] = json!("2026-10");
    import(app, &document, "--publish").await;
    views(app, "2026-10", "en", &[Views("Cat", &[60, 40], 5), Views("Café", &[30], 5)]).await;
}

/// Two months that nobody may see, on both sides of October: September was never published, November was and is
/// held. January of the next year and the Polish month are alone in their year and language.
async fn hidden_months(app: &Application) {
    for (month, lang) in [("2026-09", "en"), ("2027-01", "en"), ("2026-09", "pl")] {
        import(app, &hidden(month, lang), "").await;
        views(app, month, lang, &[Views("Hidden_Owl", &[900], 5)]).await;
    }
    import(app, &hidden("2026-11", "en"), "--publish").await;
    views(app, "2026-11", "en", &[Views("Hidden_Owl", &[900], 5)]).await;
    app.get("/en/2026-11/Hidden_Owl").await.assert_ok();
    app.get("/en/2026").await.assert_see("Hidden Owl");
    app.get("/sitemaps/en.xml").await.assert_see("Hidden_Owl");
    app.command("month:hold 2026-11").await.assert_successful();
}

/// What a visitor gets for a hidden month must not differ from what they get for a month that was never made.
#[laravel::test(app = live_app)]
async fn a_hidden_month_answers_as_one_that_does_not_exist(app: Application) {
    october(&app).await;
    hidden_months(&app).await;
    let mut wrong = Vec::new();
    // The language, the hidden month, and one that was never imported.
    for (lang, month, never) in [
        ("en", "2026-09", "2026-08"),
        ("en", "2026-11", "2026-12"),
        ("en", "2027-01", "2028-01"),
        ("en", "2027", "2028"),
        ("pl", "2026-09", "2026-08"),
        ("pl", "2026", "2028"),
    ] {
        for (before, after) in [
            ("", ""),
            ("", "/Hidden_Owl"),
            ("", "/Hidden_Owl/Hidden_Hen"),
            ("/pictures", ""),
            ("/pictures", "/Hidden_Owl"),
        ] {
            let address = format!("{before}/{lang}/{month}{after}");
            for inertia in [false, true] {
                let ask = |address: String| {
                    let request = app.get(address);
                    if inertia { request.header("x-inertia", "true") } else { request }
                };
                let answer = ask(address.clone()).await;
                let expected = ask(format!("{before}/{lang}/{never}{after}")).await;
                if answer.status() != expected.status() || !answer.status().is_client_error() {
                    wrong.push(format!("{address}: {}, not {}", answer.status(), expected.status()));
                }
                if answer.text() != expected.text().replace(never, month) {
                    wrong.push(format!("{address}: another body than for {never}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[laravel::test(app = live_app)]
async fn no_page_mentions_a_hidden_month(app: Application) {
    october(&app).await;
    hidden_months(&app).await;
    app.get("/").await.assert_redirect_to("/en/2026-10");
    for address in [
        "/",
        "/about",
        "/en/2026-10",
        "/en/2026-10/Cat",
        "/en/2026-10/Cat/Caf%C3%A9",
        "/en/2026",
        "/sitemap.xml",
        "/sitemaps/en.xml",
        "/robots.txt",
        "/en/2026-11",
    ] {
        let page = app.get(address).await;
        for hidden in ["Hidden", "2026-09", "2027", "September 2026", "November 2026", "/pl"] {
            page.assert_dont_see(hidden);
        }
        if address != "/en/2026-11" {
            page.assert_dont_see("2026-11");
        }
    }
    let month = app.get("/en/2026-10").await;
    month
        .assert_inertia()
        .equals("months", json!(["2026-10"]))
        .equals("years", json!(["2026"]))
        .equals("languages", json!(["en"]));
    let year = app.get("/en/2026").await;
    year.assert_inertia()
        .equals("covered", json!(["2026-10"]))
        .equals("months", json!(["2026-10"]))
        .equals("languages", json!(["en"]));
}

#[laravel::test(app = live_app)]
async fn pictures_do_not_change_with_hidden_months(app: Application) {
    october(&app).await;
    let addresses = ["/pictures/en/2026", "/pictures/en/2026-10", "/pictures/en/2026-10/Cat"];
    let mut before = Vec::new();
    for address in addresses {
        let picture = app.get(address).await;
        picture.assert_ok();
        before.push(picture.bytes().clone());
    }
    hidden_months(&app).await;
    for (address, before) in addresses.iter().zip(before) {
        assert!(*app.get(address).await.bytes() == before, "{address} changed");
    }
}
