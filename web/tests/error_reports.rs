mod common;

use app::error_reports::release;
use common::{RELEASE, collect};
use laravel::testing::prelude::*;
use sentry::protocol::{Breadcrumb, Context, Event, Exception, Frame, Request, Stacktrace, User};

fn app_with_failures() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/failing/panic", async || -> laravel::Result<String> {
                    panic!("the \"Café\" ran away");
                });
                route.get("/failing/error", async || -> laravel::Result<String> {
                    Err(laravel::Error::msg("the story \"Café\" cannot be read"))
                });
            });
        })
        .create()
}

#[laravel::test(app = app_with_failures)]
async fn a_panic_in_a_handler_sends_one_event(app: Application) {
    let transport = collect();
    app.get("/failing/panic?token=secret").await.assert_server_error();
    let events = transport.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    assert_private(&events[0]);
    let panic = &events[0].exception[0];
    assert_eq!(panic.ty, "laravel::errors::panic::Panic");
    let message = panic.value.as_deref().expect("a message");
    assert!(message.ends_with(": the … ran away"), "{message}");
    // Sentry wants the newest call last. The tests run in debug mode, which captures the calls.
    let calls = &panic.stacktrace.as_ref().expect("the calls").frames;
    let at = |name: &str| {
        let named = |call: &Frame| call.function.as_ref().is_some_and(|function| function.contains(name));
        calls.iter().position(named).expect(name)
    };
    assert!(at("remember_page") < at("app_with_failures"));
}

#[laravel::test(app = app_with_failures)]
async fn an_error_returned_by_a_handler_sends_one_event(app: Application) {
    let transport = collect();
    app.get("/failing/error?token=secret")
        .header("authorization", "Bearer secret")
        .await
        .assert_server_error();
    let events = transport.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    assert_private(&events[0]);
    assert_eq!(events[0].exception[0].value.as_deref(), Some("the story … cannot be read"));
    assert_eq!(events[0].transaction.as_deref(), Some("/failing/error"));
    let request = events[0].request.as_ref().expect("the page");
    assert_eq!(request.method.as_deref(), Some("GET"));
    assert_eq!(request.url.as_ref().map(sentry::protocol::Url::path), Some("/failing/error"));
    assert_eq!(request.url.as_ref().and_then(|url| url.query()), None);
    assert_eq!(events[0].release.as_deref(), Some(RELEASE));
    assert_eq!(events[0].environment.as_deref(), Some("testing"));
}

#[laravel::test]
async fn reports_name_the_release_and_no_version_for_another_build(app: Application) {
    assert_eq!(release(app.config()), None);
    let app = app::testing::configure().with_env("SITE_VERSION", "v1.2.3").create();
    assert_eq!(release(app.config()).as_deref(), Some(RELEASE));
}

/// Nothing adds these today. The day a library does, they must not go out.
#[test]
fn whatever_is_added_to_an_event_only_the_fault_and_the_page_go_out() {
    let transport = collect();
    let secret = || "secret".to_owned();
    sentry::capture_event(Event {
        message: Some("no story \"Café\"".into()),
        server_name: Some("secret".into()),
        user: Some(User { ip_address: Some("127.0.0.1".parse().unwrap()), ..User::default() }),
        request: Some(Request {
            url: Some("https://example.com/about?token=secret#Café".parse().unwrap()),
            method: Some("GET".into()),
            data: Some(secret()),
            cookies: Some(secret()),
            query_string: Some(secret()),
            headers: [(secret(), secret())].into(),
            env: [(secret(), secret())].into(),
        }),
        exception: vec![Exception {
            ty: "Cat".into(),
            value: Some("no \"Café\"".into()),
            stacktrace: Some(Stacktrace {
                frames: vec![Frame {
                    function: Some("find".into()),
                    vars: [(secret(), json!("Café"))].into(),
                    ..Frame::default()
                }],
                ..Stacktrace::default()
            }),
            ..Exception::default()
        }]
        .into(),
        breadcrumbs: vec![Breadcrumb { message: Some(secret()), ..Breadcrumb::default() }].into(),
        tags: [(secret(), secret())].into(),
        contexts: [(secret(), Context::Other([(secret(), json!("Café"))].into()))].into(),
        extra: [(secret(), json!("Café"))].into(),
        ..Event::default()
    });
    let events = transport.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    assert_private(&events[0]);
    assert_eq!(events[0].message.as_deref(), Some("no story …"));
    let request = events[0].request.as_ref().expect("the page");
    assert_eq!(request.url.as_ref().map(ToString::to_string).as_deref(), Some("https://example.com/about"));
    assert_eq!(request.method.as_deref(), Some("GET"));
    let exception = &events[0].exception[0];
    assert_eq!((exception.ty.as_str(), exception.value.as_deref()), ("Cat", Some("no …")));
    let calls = &exception.stacktrace.as_ref().expect("the calls").frames;
    assert_eq!(calls[0].function.as_deref(), Some("find"));
}

#[laravel::test(app = app_with_failures)]
async fn a_page_that_is_not_there_sends_nothing(app: Application) {
    let transport = collect();
    app.get("/en/2026-11").await.assert_not_found();
    app.get("/nowhere").await.assert_not_found();
    assert!(transport.fetch_and_clear_events().is_empty());
}

#[laravel::test]
async fn a_broken_document_is_reported_without_its_contents(app: Application) {
    let transport = collect();
    let mut document = common::document();
    document["stories"][0]["members"][0]["total"] = json!("Café");
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), document.to_string()).unwrap();
    app.command(&format!("month:import {}", file.path().display())).await.assert_failed();
    let events = transport.fetch_and_clear_events();
    assert_eq!(events.len(), 1);
    assert_private(&events[0]);
}

#[laravel::test]
async fn the_page_gets_the_browser_address_only_when_it_is_set_and_valid(app: Application) {
    app.get("/about").await.assert_ok().assert_dont_see("sentry-dsn");
    let app = app::testing::configure().with_env("SENTRY_BROWSER_DSN", "sentry.invalid/2").create();
    app.get("/about").await.assert_ok().assert_dont_see("sentry-dsn");
    let settings = [("SENTRY_BROWSER_DSN", "https://public@sentry.invalid/2"), ("SITE_VERSION", "v1.2.3")];
    let app = app::testing::configure().with_envs(settings).create();
    app.get("/about")
        .await
        .assert_ok()
        .assert_see(r#"<meta name="sentry-dsn" content="https://public@sentry.invalid/2">"#)
        .assert_see(&format!(r#"<meta name="sentry-release" content="{RELEASE}">"#))
        .assert_header_contains("content-security-policy", "https://*.wikipedia.org https://sentry.invalid;");
}

/// Nothing that names a reader or a request, and nothing from a document.
fn assert_private(event: &Event) {
    let text = serde_json::to_string(event).unwrap();
    for word in ["Café", "secret", "token", "authorization", "127.0.0.1", "ip_address"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
    assert!(event.user.is_none());
    assert!(event.server_name.is_none());
    assert!(event.breadcrumbs.is_empty());
    if let Some(request) = &event.request {
        assert!(request.headers.is_empty() && request.cookies.is_none() && request.data.is_none());
        assert!(request.query_string.is_none() && request.env.is_empty());
    }
}

#[test]
fn quoted_text_further_lines_and_long_messages_are_cut() {
    use app::error_reports::shorten;
    for (message, expected) in [
        (r#"no story "Cat" here"#, "no story … here"),
        ("unknown field `Cat`, expected `Dog`", "unknown field …, expected …"),
        (r"unknown field `Cat\`, expected `Dog`", "unknown field …, expected …"),
        (r#"invalid type: string "The \"Big\" Cat", expected u64"#, "invalid type: string …, expected u64"),
        (r#"string "Cat\\" at line 1"#, "string … at line 1"),
        (r#"cut inside "Cat"#, "cut inside …"),
        ("a row was refused\nDETAIL: Cat", "a row was refused"),
    ] {
        assert_eq!(shorten(message), expected);
    }
    assert_eq!(shorten(&"é".repeat(400)).chars().count(), 300);
}
