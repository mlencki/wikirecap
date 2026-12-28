//! Errors of the live site, sent to Sentry. Without `SENTRY_DSN` no client is started and nothing leaves the server.
//!
//! Only what helps to find the fault is sent: the kind of error, its shortened message, the stack, and the page
//! without its query. Never the visitor's address, headers, cookies or a request body.

use laravel::config::Config;
use laravel::http::{Next, Request, Response, middleware};
use sentry::protocol::{Event, Exception, Frame, Level, Stacktrace};
use sentry::types::Dsn;
use sentry::{ClientInitGuard, ClientOptions};

use crate::config::error_reports::ErrorReports;
use crate::config::version::Version;

/// Keeps the client while the application runs: dropping it sends what is still waiting, which matters for a
/// command that fails and exits at once.
pub struct Reporting {
    _guard: Option<ClientInitGuard>,
}

/// The name and version of this release, as Sentry shows it. None for a build that is not a release.
#[must_use]
pub fn release(config: &Config) -> Option<String> {
    let version = config.section::<Version>();
    version.number().map(|number| format!("{}@{number}", env!("CARGO_PKG_NAME")))
}

pub fn start(config: &Config) -> Reporting {
    let dsn = config.section::<ErrorReports>().server();
    let options = dsn.and_then(|dsn| options(dsn, config.app.env.as_str(), release(config)));
    Reporting { _guard: options.map(sentry::init) }
}

/// None for an invalid address, so that no client is made.
#[must_use]
pub fn options(dsn: &str, environment: &str, release: Option<String>) -> Option<ClientOptions> {
    let dsn: Dsn = dsn.parse().ok()?;
    let mut options = ClientOptions::new()
        .maybe_release(release)
        .environment(environment.to_owned())
        .send_default_pii(false)
        .max_breadcrumbs(0)
        .before_send(|event| Some(private(event)));
    options.dsn = Some(dsn);
    Some(options)
}

/// Called by the framework for every failure (5xx) and every caught panic, in requests and in commands. Expected
/// answers such as a 404 never come here.
pub fn report(error: &laravel::Error) {
    if sentry::Hub::current().client().is_none() {
        return;
    }
    // Each on its own: cut together, everything after the first line of the first message would be lost.
    let messages: Vec<_> = error.chain().map(|cause| shorten(&cause.to_string())).collect();
    // The framework gives the newest call first, Sentry wants it last.
    let frames: Vec<_> = error
        .frames()
        .into_iter()
        .rev()
        .map(|frame| Frame {
            function: frame.function,
            filename: frame.file,
            lineno: frame.line.map(u64::from),
            colno: frame.column.map(u64::from),
            in_app: Some(frame.in_app),
            ..Frame::default()
        })
        .collect();
    let page: Option<Page> = laravel::context::get_hidden(PAGE);
    let event = Event {
        level: Level::Error,
        exception: vec![Exception {
            ty: error.type_name().to_owned(),
            value: Some(messages.join(": ")),
            stacktrace: (!frames.is_empty()).then(|| Stacktrace { frames, ..Stacktrace::default() }),
            ..Exception::default()
        }]
        .into(),
        transaction: page.as_ref().map(|page| page.path.clone()),
        request: page.map(|page| sentry::protocol::Request {
            url: format!("{}{}", laravel::config().app.url, page.path).parse().ok(),
            method: Some(page.method),
            ..sentry::protocol::Request::default()
        }),
        ..Event::default()
    };
    sentry::capture_event(event);
}

const PAGE: &str = "error_reports.page";

#[derive(serde::Serialize, serde::Deserialize)]
struct Page {
    method: String,
    /// Without the query.
    path: String,
}

/// Remembers which page is being made, for the report of a failure. Hidden, so it stays out of the logs.
#[middleware]
pub async fn remember_page(request: Request, next: Next) -> Response {
    let page = Page { method: request.method().to_string(), path: request.path().to_owned() };
    laravel::context::add_hidden(PAGE, page);
    next.run(request).await
}

/// The last word on every event. It is made anew from what may go out, so whatever a library or a later change adds
/// about the visitor or the request stays here.
fn private(event: Event<'static>) -> Event<'static> {
    let request = event.request.map(|request| sentry::protocol::Request {
        url: request.url.map(|mut url| {
            url.set_query(None);
            url.set_fragment(None);
            url
        }),
        method: request.method,
        ..sentry::protocol::Request::default()
    });
    let mut exceptions = Vec::new();
    for exception in event.exception {
        exceptions.push(Exception {
            ty: exception.ty,
            value: exception.value.as_deref().map(shorten),
            stacktrace: exception.stacktrace.map(|calls| stack(calls.frames)),
            ..Exception::default()
        });
    }
    Event {
        event_id: event.event_id,
        level: event.level,
        timestamp: event.timestamp,
        platform: event.platform,
        sdk: event.sdk,
        release: event.release,
        environment: event.environment,
        transaction: event.transaction,
        message: event.message.as_deref().map(shorten),
        request,
        exception: exceptions.into(),
        ..Event::default()
    }
}

/// Where every call is in the code, without the values it worked on.
fn stack(calls: Vec<Frame>) -> Stacktrace {
    let mut frames = Vec::new();
    for call in calls {
        frames.push(Frame {
            function: call.function,
            filename: call.filename,
            lineno: call.lineno,
            colno: call.colno,
            in_app: call.in_app,
            ..Frame::default()
        });
    }
    Stacktrace { frames, ..Stacktrace::default() }
}

/// A message may quote what it failed on: a title from a proposal, a value from the database. Quoted text is
/// dropped, and so are further lines, where the database puts the values of a row.
#[must_use]
pub fn shorten(message: &str) -> String {
    let first_line = message.lines().next().unwrap_or_default();
    let mut shortened = String::new();
    let mut quote = None;
    let mut letters = first_line.chars();
    while let Some(letter) = letters.next() {
        match quote {
            // Such as `\"`, a quote inside the quoted text. Between backticks a backslash is only a letter.
            Some('"') if letter == '\\' => drop(letters.next()),
            Some(end) if letter == end => quote = None,
            Some(_) => {}
            None if letter == '"' || letter == '`' => {
                quote = Some(letter);
                shortened.push('…');
            }
            None => shortened.push(letter),
        }
    }
    shortened.chars().take(300).collect()
}
