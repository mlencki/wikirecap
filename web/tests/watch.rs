//! How the site finds a new month and starts the monthly run for it. Wikimedia and GitHub are fakes throughout.

mod common;

use std::sync::{Arc, Mutex};

use app::languages::LANGUAGES;
use app::watch::{COMMAND, MONTHS_BACK, Outside, last_months, runs_in};
use common::{collect, document, import};
use laravel::db;
use laravel::foundation::{ApplicationBuilder, Host};
use laravel::http::Method;
use laravel::http::client::{self, FakeHandler, HttpFake, Request};
use laravel::mail::{self, Message};
use laravel::task;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, civil};

const TOKEN: &str = "github-token-of-the-tests";
const SIGN: &str = "https://alarm.example/secret-path";
const SETTINGS: [(&str, &str); 4] = [
    ("WATCH_GITHUB_TOKEN", TOKEN),
    ("WATCH_REPOSITORY", "cat-owner/cat-site"),
    ("WATCH_SIGN_OF_LIFE", SIGN),
    ("WIKIRECAP_CONTACT", "cat@example.org"),
];
const NOW: &str = "2026-12-04T12:00:00Z";
const LONG_AGO: &str = "Thu, 03 Dec 2026 08:00:00 GMT";

fn app_without_settings() -> Application {
    with_fakes(app::testing::configure())
}

fn app_with_settings() -> Application {
    with_fakes(app::testing::configure().with_envs(SETTINGS))
}

fn app_of_a_release() -> Application {
    with_fakes(app::testing::configure().with_envs(SETTINGS).with_env("SITE_VERSION", "v1.2.3"))
}

fn app_with_mail() -> Application {
    with_fakes(app::testing::configure().with_envs([
        ("WATCH_GITHUB_TOKEN", TOKEN),
        ("WATCH_REPOSITORY", "cat-owner/cat-site"),
        ("WATCH_MAIL_TO", "contact@example.org"),
        ("WATCH_MAIL_FROM", "watcher@example.org"),
        ("RESEND_API_KEY", "mail-key-of-the-tests"),
    ]))
}

fn with_fakes(builder: ApplicationBuilder) -> Application {
    let app = builder.create();
    app.travel_to(NOW.parse::<Timestamp>().unwrap());
    app.swap(Outside {
        dumps: "https://dumps.example/other".to_owned(),
        github: "https://github.example".to_owned(),
    });
    app
}

fn there(changed: &str) -> client::FakeResponse {
    client::response().header("last-modified", changed)
}

/// Wikimedia has the files of these months, all changed long ago, and GitHub starts every run as number 7.
fn published(months: &'static [&'static str]) -> HttpFake {
    client::fake()
        .with("dumps.example/*", move |request: &Request| {
            if months.iter().any(|month| request.url().contains(&format!("/{month}/"))) {
                there(LONG_AGO)
            } else {
                client::response().status(404)
            }
        })
        .with("github.example/*/dispatches", json!({"workflow_run_id": 7}))
        .with("alarm.example/*", 200)
}

/// The answers of GitHub about run 7.
fn run(status: &str, conclusion: Option<&str>) -> serde_json::Value {
    json!({"id": 7, "status": status, "conclusion": conclusion})
}

fn count(http: &HttpFake, part: &str) -> usize {
    http.sent().iter().filter(|request| request.url().contains(part)).count()
}

fn starts(http: &HttpFake) -> Vec<String> {
    let sent = http.sent();
    let starts = sent.iter().filter(|request| request.url().ends_with("/dispatches"));
    starts.map(|request| request.data()["inputs"]["month"].as_str().unwrap().to_owned()).collect()
}

/// Without the real pauses between the questions to Wikimedia.
async fn tick(app: &Application) -> laravel::Result<()> {
    let _pauses = task::fake_sleep();
    app.tick(COMMAND).await
}

/// A run that an earlier check started.
async fn started(month: &str) {
    let at: Timestamp = "2026-12-04T00:00:00Z".parse().unwrap();
    db::query!(
        "INSERT INTO month_runs (month, found_at, started_at, run_id) VALUES ({month}, {at}, {at}, 7)"
    )
    .insert()
    .await
    .unwrap();
}

#[laravel::test(app = app_with_settings)]
async fn a_ready_month_is_started_once(app: Application) {
    let http = published(&["2026-11"]).with("github.example/*/runs/7", run("in_progress", None));
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2026-11"]);
    app.assert_database_has(
        "month_runs",
        json!({"month": "2026-11", "run_id": 7, "started_at": "2026-12-04 12:00:00", "ended_at": null}),
    )
    .await;
    app.travel(7.hours());
    tick(&app).await.unwrap();
    assert_eq!(starts(&http).len(), 1);
    assert_eq!(count(&http, "/runs/7"), 1);
}

#[laravel::test(app = app_with_settings)]
async fn two_checks_at_once_start_a_month_once(app: Application) {
    let http = published(&["2026-11"]);
    let (first, second) = task::join!(tick(&app), tick(&app));
    first.and(second).unwrap();
    assert_eq!(starts(&http), ["2026-11"]);
    // One question for each older month, and one for each file of the month that is there.
    let asked_by_one = usize::try_from(MONTHS_BACK).unwrap() - 1 + LANGUAGES.len() + 1;
    assert_eq!(count(&http, "dumps.example"), asked_by_one, "the check that came second asks nothing");
    assert_eq!(count(&http, SIGN), 1);
}

#[laravel::test(app = app_with_settings)]
async fn nothing_is_asked_while_the_last_check_is_recent(app: Application) {
    let http = published(&[]);
    tick(&app).await.unwrap();
    let asked = http.sent().len();
    assert!(asked > 0);
    app.travel(5.hours().minutes(59));
    tick(&app).await.unwrap();
    assert_eq!(http.sent().len(), asked);
    app.travel(1.minute());
    tick(&app).await.unwrap();
    assert_eq!(http.sent().len(), 2 * asked);
}

#[laravel::test(app = app_with_settings)]
async fn a_month_whose_newest_file_is_younger_than_an_hour_waits(app: Application) {
    let http = client::fake()
        .with("dumps.example/*2026-11/pageviews*", there("Fri, 04 Dec 2026 11:01:00 GMT"))
        .with("dumps.example/*2026-11/*", there(LONG_AGO))
        .with("dumps.example/*", 404)
        .with("github.example/*", json!({"workflow_run_id": 7}));
    tick(&app).await.unwrap();
    assert!(starts(&http).is_empty());
    app.assert_database_empty("month_runs").await;
    app.travel(6.hours());
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2026-11"]);
}

#[laravel::test(app = app_with_settings)]
async fn a_month_is_not_asked_about_further_after_the_first_missing_file(app: Application) {
    let http = client::fake()
        .with("dumps.example/*2026-11/clickstream-dewiki*", 404)
        .with("dumps.example/*2026-11/*", there(LONG_AGO))
        .with("dumps.example/*", 404);
    tick(&app).await.unwrap();
    // English and Polish are there, German is not.
    assert_eq!(count(&http, "2026-11"), 3);
    assert_eq!(count(&http, "2026-10"), 1);
    assert!(starts(&http).is_empty());
}

#[laravel::test(app = app_with_settings)]
async fn only_lacking_months_of_the_last_year_are_asked_about(app: Application) {
    import(&app, &document(), "").await;
    let http = published(&[]);
    tick(&app).await.unwrap();
    assert_eq!(count(&http, "2026-11"), 0, "the site has it, in one language and not public");
    assert_eq!(count(&http, "2025-12"), 1);
    assert_eq!(count(&http, "dumps.example"), usize::try_from(MONTHS_BACK).unwrap() - 1);
}

#[test]
fn the_months_end_with_the_last_calendar_month() {
    let months = last_months(civil::date(2027, 1, 31)).unwrap();
    assert_eq!(months.len(), usize::try_from(MONTHS_BACK).unwrap());
    assert_eq!((months[0].as_str(), months[11].as_str()), ("2026-01", "2026-12"));
}

#[laravel::test(app = app_with_settings)]
async fn the_second_month_waits_until_the_run_of_the_first_has_ended(app: Application) {
    let http = published(&["2026-09", "2026-11"]).with(
        "github.example/*/runs/7",
        client::sequence().push(run("queued", None)).push(run("completed", Some("success"))),
    );
    tick(&app).await.unwrap();
    app.travel(6.hours());
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2026-09"]);
    app.travel(6.hours());
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2026-09", "2026-11"]);
    app.assert_database_has(
        "month_runs",
        json!({"month": "2026-09", "ended_at": "2026-12-05 00:00:00", "conclusion": "success"}),
    )
    .await;
}

#[laravel::test(app = app_with_settings)]
async fn a_failed_run_is_reported_once_and_not_started_again(app: Application) {
    let reports = collect();
    started("2026-11").await;
    let http = published(&["2026-11"]).with("github.example/*/runs/7", run("completed", Some("failure")));
    for _ in 0..2 {
        tick(&app).await.unwrap();
        app.travel(6.hours());
    }
    let events = reports.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    let message = events[0].exception[0].value.as_deref().unwrap();
    assert!(message.contains("2026-11") && message.contains("failure"), "{message}");
    assert!(starts(&http).is_empty());
    assert_eq!(count(&http, "/runs/7"), 1);
    app.assert_database_has("month_runs", json!({"month": "2026-11", "conclusion": "failure"})).await;
}

/// The run sends nothing when its address or token of the site is missing, and still succeeds.
#[laravel::test(app = app_with_settings)]
async fn a_run_that_succeeded_without_its_month_arriving_is_reported(app: Application) {
    let reports = collect();
    started("2026-11").await;
    let _http = published(&["2026-11"]).with("github.example/*/runs/7", run("completed", Some("success")));
    tick(&app).await.unwrap();
    let events = reports.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    let message = events[0].exception[0].value.as_deref().unwrap();
    assert!(message.contains("2026-11") && message.contains("has not arrived"), "{message}");
}

#[laravel::test(app = app_with_settings)]
async fn a_run_that_succeeded_and_whose_month_arrived_is_not_reported(app: Application) {
    let reports = collect();
    started("2026-11").await;
    import(&app, &document(), "").await;
    let _http = published(&[]).with("github.example/*/runs/7", run("completed", Some("success")));
    tick(&app).await.unwrap();
    assert!(reports.fetch_and_clear_events().is_empty());
    app.assert_database_has("month_runs", json!({"month": "2026-11", "conclusion": "success"})).await;
}

/// Every tick reads what it knows from the database, so the second one is also what comes after a restart.
#[laravel::test(app = app_with_mail)]
async fn an_email_tells_once_that_a_run_succeeded(app: Application) {
    let mail = mail::fake();
    started("2026-11").await;
    import(&app, &document(), "--publish").await;
    let mut held = document();
    held["lang"] = json!("pl");
    import(&app, &held, "").await;
    let _http = published(&[]).with("github.example/*/runs/7", run("completed", Some("success")));
    for _ in 0..2 {
        tick(&app).await.unwrap();
        app.travel(6.hours());
    }
    let sent = mail.sent::<Message>();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].has_to("contact@example.org"));
    assert_eq!(sent[0].from().email(), "watcher@example.org");
    assert_eq!(sent[0].subject(), "2026-11: the monthly run succeeded");
    assert_eq!(
        sent[0].text().unwrap(),
        "The monthly run of 2026-11 succeeded.\n\n\
         Public: en\n\
         Stored, but not public: pl\n\n\
         https://github.com/cat-owner/cat-site/actions/runs/7\n"
    );
}

#[laravel::test(app = app_with_mail)]
async fn an_email_tells_once_that_a_run_failed(app: Application) {
    // The failure is reported too, and without a collector of its own it could reach that of another test.
    let _reports = collect();
    let mail = mail::fake();
    started("2026-11").await;
    let _http = published(&[]).with("github.example/*/runs/7", run("completed", Some("timed_out")));
    for _ in 0..2 {
        tick(&app).await.unwrap();
        app.travel(6.hours());
    }
    let sent = mail.sent::<Message>();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].subject(), "2026-11: the monthly run failed");
    assert_eq!(
        sent[0].text().unwrap(),
        "The monthly run of 2026-11 failed (timed_out). It is not started again by itself.\n\n\
         The site has no document of this month.\n\n\
         https://github.com/cat-owner/cat-site/actions/runs/7\n"
    );
}

#[laravel::test(app = app_with_mail)]
async fn an_email_about_a_run_that_succeeded_says_when_nothing_arrived(app: Application) {
    // It is reported too, and without a collector of its own it could reach that of another test.
    let _reports = collect();
    let mail = mail::fake();
    started("2026-11").await;
    let _http = published(&[]).with("github.example/*/runs/7", run("completed", Some("success")));
    tick(&app).await.unwrap();
    let sent = mail.sent::<Message>();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].subject(), "2026-11: nothing arrived at the site, though the monthly run succeeded");
    assert_eq!(
        sent[0].text().unwrap(),
        "The monthly run of 2026-11 succeeded, but nothing arrived at the site. It is not started again by itself.\n\n\
         https://github.com/cat-owner/cat-site/actions/runs/7\n"
    );
}

#[laravel::test(app = app_with_settings)]
async fn without_the_settings_of_the_mail_none_is_sent_and_nothing_is_reported(app: Application) {
    let reports = collect();
    let mail = mail::fake();
    started("2026-11").await;
    import(&app, &document(), "").await;
    let _http = published(&[]).with("github.example/*/runs/7", run("completed", Some("success")));
    tick(&app).await.unwrap();
    app.assert_database_has("month_runs", json!({"month": "2026-11", "conclusion": "success"})).await;
    mail.assert_nothing_sent();
    assert!(reports.fetch_and_clear_events().is_empty());
}

#[laravel::test(app = app_with_mail)]
async fn an_email_that_cannot_be_sent_is_reported_and_the_check_goes_on(app: Application) {
    let reports = collect();
    let mut october = document();
    october["month"] = json!("2026-10");
    import(&app, &october, "").await;
    let refusal = json!({"message": "mail-key-of-the-tests may not write to contact@example.org"});
    let answers: [(FakeHandler, &str); 2] = [
        (client::response().status(403).json(&refusal).into(), "the mail service answered 403"),
        (client::failed_connection(), "the mail service was not reached"),
    ];
    for (answer, reason) in answers {
        db::query!("DELETE FROM month_runs").delete().await.unwrap();
        started("2026-10").await;
        let http = published(&["2026-09"])
            .with("github.example/*/runs/7", run("completed", Some("success")))
            .with("api.resend.com/*", answer);
        tick(&app).await.unwrap();
        app.travel(6.hours());
        app.assert_database_has("month_runs", json!({"month": "2026-10", "conclusion": "success"})).await;
        assert_eq!(starts(&http), ["2026-09"]);
        let events = reports.fetch_and_clear_events();
        assert_eq!(events.len(), 1);
        let event = serde_json::to_string(&events).unwrap();
        assert!(event.contains("the e-mail about the run of 2026-10 could not be sent"), "{event}");
        assert!(event.contains(reason), "{event}");
        for secret in ["mail-key", "example.org"] {
            assert!(!event.contains(secret), "{secret} in {event}");
        }
    }
}

#[laravel::test(app = app_with_settings)]
async fn a_run_github_does_not_tell_about_stays_open_and_fails_the_check(app: Application) {
    started("2026-11").await;
    let answers: [FakeHandler; 2] = [client::response().status(500).into(), client::failed_connection()];
    for answer in answers {
        let http = published(&[]).with("github.example/*/runs/7", answer);
        let error = tick(&app).await.unwrap_err();
        assert!(error.status().is_server_error(), "only those are reported");
        assert_eq!(count(&http, SIGN), 0);
    }
    app.assert_database_empty("month_checks").await;
    app.assert_database_has("month_runs", json!({"month": "2026-11", "ended_at": null})).await;
}

/// Otherwise a run deleted on GitHub would hold back every later month.
#[laravel::test(app = app_with_settings)]
async fn a_run_that_is_gone_counts_as_ended(app: Application) {
    let reports = collect();
    started("2026-10").await;
    let http = published(&["2026-11"]).with("github.example/*/runs/7", 404);
    tick(&app).await.unwrap();
    let events = reports.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    let message = events[0].exception[0].value.as_deref().unwrap();
    assert!(message.contains("2026-10") && message.contains("not found"), "{message}");
    assert_eq!(starts(&http), ["2026-11"]);
    app.assert_database_has(
        "month_runs",
        json!({"month": "2026-10", "conclusion": "not found", "ended_at": "2026-12-04 12:00:00"}),
    )
    .await;
}

#[laravel::test(app = app_with_settings)]
async fn a_start_that_failed_is_tried_again_at_the_next_tick(app: Application) {
    for failure in [client::response().status(403), client::response().status(500)] {
        db::query!("DELETE FROM month_runs").delete().await.unwrap();
        let http = client::fake().with("*/dispatches", failure).with("dumps.example/*", there(LONG_AGO));
        assert!(tick(&app).await.is_err());
        assert_eq!(starts(&http), ["2025-12"]);
        app.assert_database_has(
            "month_runs",
            json!({"month": "2025-12", "found_at": "2026-12-04 12:00:00", "started_at": null, "run_id": null}),
        )
        .await;
    }
    let http = client::fake().with("*/dispatches", client::failed_connection());
    assert!(tick(&app).await.is_err());
    drop(http);

    let http = published(&[]);
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2025-12"]);
    assert_eq!(count(&http, "dumps.example"), 0, "it was found already");
    app.assert_database_has("month_runs", json!({"month": "2025-12", "run_id": 7})).await;
}

#[laravel::test(app = app_with_settings)]
async fn a_month_loaded_by_hand_after_its_start_failed_is_not_started(app: Application) {
    let http = client::fake()
        .with("*/dispatches", 500)
        .with("dumps.example/*2026-11/*", there(LONG_AGO))
        .with("dumps.example/*", 404);
    assert!(tick(&app).await.is_err());
    assert_eq!(starts(&http), ["2026-11"]);
    drop(http);
    import(&app, &document(), "").await;
    let http = published(&["2026-11"]);
    tick(&app).await.unwrap();
    assert!(starts(&http).is_empty());
}

/// It would be started again at every tick.
#[laravel::test(app = app_with_settings)]
async fn a_run_without_a_number_is_reported_and_not_started_again(app: Application) {
    let reports = collect();
    let http = client::fake()
        .with("dumps.example/*2026-11/*", there(LONG_AGO))
        .with("dumps.example/*", 404)
        .with("*/dispatches", 204);
    for _ in 0..2 {
        tick(&app).await.unwrap();
        app.travel(6.hours());
    }
    assert_eq!(starts(&http).len(), 1);
    assert_eq!(reports.fetch_and_clear_events().len(), 1);
}

#[laravel::test(app = app_with_settings)]
async fn a_busy_wikimedia_ends_the_check_and_is_left_alone_as_long_as_it_asks(app: Application) {
    let reports = collect();
    for (status, wait) in [(429, "7200"), (503, "Fri, 04 Dec 2026 16:00:00 GMT")] {
        let http = client::fake()
            .with("dumps.example/*", client::response().status(status).header("retry-after", wait));
        tick(&app).await.unwrap();
        assert_eq!(http.sent().len(), 1, "one question, no start and no sign of life");
        app.travel(119.minutes());
        tick(&app).await.unwrap();
        assert_eq!(http.sent().len(), 1);
        app.travel(1.minute());
    }
    // One that names no time is asked again at the next tick.
    let http = client::fake().with("dumps.example/*", 503);
    for asked in 1..=2 {
        tick(&app).await.unwrap();
        assert_eq!(http.sent().len(), asked);
    }
    let http = published(&["2026-11"]);
    tick(&app).await.unwrap();
    assert_eq!(starts(&http), ["2026-11"]);
    assert!(reports.fetch_and_clear_events().is_empty());
}

/// Otherwise one odd answer would stop the watcher for years, without a word.
#[laravel::test(app = app_with_settings)]
async fn wikimedia_is_left_alone_for_a_day_at_most(app: Application) {
    let busy = client::response().status(503).header("retry-after", "4294967295");
    let http = client::fake().with("dumps.example/*", busy);
    tick(&app).await.unwrap();
    app.travel(23.hours());
    tick(&app).await.unwrap();
    assert_eq!(http.sent().len(), 1);
    app.travel(1.hour());
    tick(&app).await.unwrap();
    assert_eq!(http.sent().len(), 2);
}

#[laravel::test(app = app_with_settings)]
async fn other_answers_of_wikimedia_fail_the_check(app: Application) {
    let answers: [FakeHandler; 3] =
        [client::response().status(500).into(), client::response().into(), client::failed_connection()];
    for answer in answers {
        let http = client::fake().with("dumps.example/*", answer);
        let error = tick(&app).await.unwrap_err();
        assert!(error.status().is_server_error(), "only those are reported");
        assert_eq!(count(&http, "alarm.example"), 0);
    }
    app.assert_database_empty("month_checks").await;
}

#[laravel::test(app = app_with_settings)]
async fn the_sign_of_life_follows_every_good_check_and_may_fail(app: Application) {
    for answer in [200, 500] {
        let http = client::fake().with("dumps.example/*", 404).with("alarm.example/*", answer);
        tick(&app).await.unwrap();
        let sent = http.sent();
        assert_eq!((sent.last().unwrap().method(), sent.last().unwrap().url()), (&Method::GET, SIGN));
        assert_eq!(count(&http, SIGN), 1);
        app.travel(6.hours());
    }
}

/// The pipeline downloads exactly these files. Its own lines are read, so that a change there is noticed here.
#[laravel::test(app = app_with_settings)]
async fn wikimedia_is_asked_for_the_files_the_pipeline_downloads(app: Application) {
    let http = published(&["2026-11"]);
    tick(&app).await.unwrap();
    let sent = http.sent();
    let asked: Vec<_> = sent.iter().filter(|request| request.url().contains("2026-11/")).collect();
    let mut expected: Vec<String> = LANGUAGES
        .iter()
        .map(|language| {
            format!(
                "https://dumps.example/other/clickstream/2026-11/clickstream-{}wiki-2026-11.tsv.gz",
                language.code
            )
        })
        .collect();
    expected.push(
        "https://dumps.example/other/pageview_complete/monthly/2026/2026-11/pageviews-202611-user.bz2".into(),
    );
    assert_eq!(asked.iter().map(|request| request.url()).collect::<Vec<_>>(), expected);
    for request in asked {
        assert_eq!(request.method(), &Method::HEAD);
        assert!(!request.headers().contains_key("authorization"));
    }

    let pipeline = |file: &str| {
        std::fs::read_to_string(format!("{}/../pipeline/src/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    };
    let extract = pipeline("extract.rs");
    for line in [
        r#"format!("clickstream-{}wiki-{month}.tsv.gz", wiki.code())"#,
        r#"format!("{base_url}/clickstream/{month}/{name}")"#,
        r#"format!("pageviews-{}-user.bz2", month.compact())"#,
        r#"format!("{base_url}/pageview_complete/monthly/{}/{month}", month.year())"#,
    ] {
        assert!(extract.contains(line), "the pipeline names its files in another way than: {line}");
    }
    assert!(pipeline("main.rs").contains(&format!("\"{}\"", Outside::default().dumps)));
}

#[laravel::test(app = app_with_settings)]
async fn github_gets_the_month_the_languages_and_the_token(app: Application) {
    let http = published(&["2026-11"]).with("github.example/*/runs/7", run("in_progress", None));
    tick(&app).await.unwrap();
    app.travel(6.hours());
    tick(&app).await.unwrap();
    let sent = http.sent();
    let asked: Vec<_> = sent.iter().filter(|request| request.url().contains("github.example")).collect();
    let [start, status] = asked[..] else { panic!("{} requests", asked.len()) };
    assert_eq!(start.method(), &Method::POST);
    let repository = "https://github.example/repos/cat-owner/cat-site/actions";
    assert_eq!(start.url(), format!("{repository}/workflows/month.yml/dispatches"));
    assert_eq!(
        start.data(),
        json!({"ref": "main", "inputs": {"month": "2026-11", "languages": "en,pl,de,fr,es,it,pt"}})
    );
    assert_eq!((status.method(), status.url()), (&Method::GET, format!("{repository}/runs/7").as_str()));
    for request in asked {
        assert!(request.has_header("authorization", &format!("Bearer {TOKEN}")));
        assert!(request.has_header("x-github-api-version", "2026-03-10"));
        assert!(request.has_header("accept", "application/vnd.github+json"));
    }
    let workflow = concat!(env!("CARGO_MANIFEST_DIR"), "/../.github/workflows/month.yml");
    let workflow = std::fs::read_to_string(workflow).unwrap();
    assert!(workflow.contains("\n      month:\n") && workflow.contains("\n      languages:\n"));
}

#[laravel::test(app = app_of_a_release)]
async fn a_release_names_its_version_to_everyone_it_asks(app: Application) {
    assert_agents(&app, "wikirecap-web/1.2.3").await;
}

#[laravel::test(app = app_with_settings)]
async fn another_build_names_no_version(app: Application) {
    assert_agents(&app, "wikirecap-web").await;
}

/// The contact is only for Wikimedia.
async fn assert_agents(app: &Application, name: &str) {
    let http = published(&["2026-11"]).with("github.example/*/runs/7", run("in_progress", None));
    tick(app).await.unwrap();
    app.travel(6.hours());
    tick(app).await.unwrap();
    let sent = http.sent();
    let with_contact = format!("{name} (cat@example.org)");
    for (address, agent) in
        [("dumps.example", with_contact.as_str()), ("github.example", name), ("alarm.example", name)]
    {
        let asked: Vec<_> = sent.iter().filter(|request| request.url().contains(address)).collect();
        assert!(!asked.is_empty(), "{address}");
        for request in asked {
            assert_eq!(request.header("user-agent"), Some(agent), "{}", request.url());
        }
    }
}

#[laravel::test(app = app_with_settings)]
async fn requests_to_wikimedia_are_a_second_apart(app: Application) {
    let _pauses = task::fake_sleep().and_travel();
    let times = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&times);
    let _http = client::fake().with("dumps.example/*", move |_: &Request| {
        seen.lock().unwrap().push(laravel::now().timestamp());
        404
    });
    app.command("months:check --dry-run").await.assert_successful();
    let times = times.lock().unwrap();
    assert_eq!(times.len(), usize::try_from(MONTHS_BACK).unwrap());
    for pair in times.windows(2) {
        assert!(pair[1] >= pair[0].plus(1.second()));
    }
}

#[laravel::test(app = app_without_settings)]
async fn a_dry_run_needs_no_settings_and_changes_nothing(app: Application) {
    let _pauses = task::fake_sleep();
    let http = published(&["2026-11"]);
    app.command("months:check --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-11: ready");
    assert_eq!(count(&http, "dumps.example"), http.sent().len());
    let default = "(personal open-data project)";
    assert!(http.sent()[0].header("user-agent").unwrap().ends_with(default));
    app.assert_database_empty("month_runs").await;
    app.assert_database_empty("month_checks").await;
}

/// As a check: it waits for the run that has not ended, and starts the month whose start failed before any other.
#[laravel::test(app = app_without_settings)]
async fn a_dry_run_names_the_month_that_comes_before_a_new_one(app: Application) {
    let http = published(&["2026-11"]);
    started("2026-09").await;
    app.command("months:check --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-09: its run has not ended");
    db::query!("UPDATE month_runs SET started_at = NULL, run_id = NULL").update().await.unwrap();
    app.command("months:check --dry-run")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-09: ready");
    http.assert_nothing_sent();
}

#[laravel::test(app = app_with_settings)]
async fn a_check_by_hand_does_not_wait_until_it_is_due(app: Application) {
    let _pauses = task::fake_sleep();
    let http = published(&["2026-11"]);
    tick(&app).await.unwrap();
    db::query!("DELETE FROM month_runs").delete().await.unwrap();
    app.command("months:check")
        .await
        .assert_successful()
        .assert_error_output_contains("2026-11: run started");
    assert_eq!(starts(&http).len(), 2);
}

#[laravel::test(app = app_without_settings)]
async fn without_settings_the_commands_refuse_to_start(app: Application) {
    let http = client::fake();
    for command in ["months:watch", "months:check"] {
        app.command(command)
            .await
            .assert_exit_code(1)
            .assert_error_output_contains("WATCH_GITHUB_TOKEN and WATCH_REPOSITORY");
    }
    http.assert_nothing_sent();
}

#[test]
fn only_the_watcher_looks_for_months() {
    assert!(runs_in(&Host::Command("months:watch".into())));
    assert!(!runs_in(&Host::Command("months:check".into())));
    assert!(!runs_in(&Host::Server));
    assert!(!runs_in(&Host::Worker { connection: "database".into(), queues: vec!["default".into()] }));
}

#[laravel::test(app = app_with_settings)]
async fn no_error_or_report_holds_a_secret(app: Application) {
    let reports = collect();
    let mut errors = String::new();
    let echo = json!({"message": "no access to cat-owner/cat-site"});
    for (path, open) in [("*/dispatches", false), ("*/runs/7", true)] {
        let answers: [FakeHandler; 3] = [
            client::response().status(403).json(&echo).into(),
            client::response().json(&echo).into(),
            client::failed_connection(),
        ];
        for answer in answers {
            db::query!("DELETE FROM month_runs").delete().await.unwrap();
            if open {
                started("2026-08").await;
            }
            let _http = client::fake()
                .with(path, answer)
                .with("dumps.example/*", there(LONG_AGO))
                .with("alarm.example/*", client::failed_connection());
            if let Err(error) = tick(&app).await {
                errors += &format!("{error:?} {error}\n");
                laravel::report(error);
            }
            app.travel(6.hours());
        }
    }
    assert!(errors.contains("403"), "{errors}");
    let events = serde_json::to_string(&reports.fetch_and_clear_events()).unwrap();
    assert!(events.contains("403"), "{events}");
    for secret in [TOKEN, "cat-owner", "cat-site"] {
        for text in [&errors, &events] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
    }
}
