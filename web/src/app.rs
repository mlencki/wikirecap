use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::head::schema::WebSite;
use laravel::head::{Head, OgType, Preload, Robots, TwitterCard};
use laravel::http::layer;
use laravel::http::middleware::{CacheHeaders, PreventRequestForgery};
use laravel::prelude::*;
use laravel::session::StartSession;
use laravel::{Application, inertia};
use tower_http::compression::CompressionLayer;

use crate::config::error_reports::ErrorReports;
use crate::config::import::Import;
use crate::config::watch::Watch;
use crate::error_reports::{self, Reporting};
use crate::http::middleware::{
    HandleInertiaRequests, cache_built_files, one_address, refuse_foreign_cookies, security_headers,
};
use crate::{routes, watch};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_head(|head, config| {
            let mut defaults = Head::new()
                .description(
                    "What people read on Wikipedia each month, and how one article led readers to the next.",
                )
                .canonical()
                .og_type(OgType::Website)
                .og_site_name(&config.app.name)
                .twitter_card(TwitterCard::SummaryLargeImage)
                // The name search engines show for the site. Every page, because the home address redirects.
                .schema(WebSite::new().name(&config.app.name).url(format!("{}/", config.app.url)));
            for font in crate::fonts::built(&config.app.public_path("build/manifest.json")) {
                defaults = defaults.preload(font, Preload::Font);
            }
            head.defaults(defaults);
            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
            head.error(404, Head::new().title("This page is not here"));
        })
        .with_services(|app| {
            app.singleton(async |app| Ok(error_reports::start(app.config())));
            app.instance(watch::Outside::default());
        })
        .with_ticks(|ticks, config| {
            // The first tick comes at once, perhaps before `months:watch` has seen that its settings are missing and
            // has ended. So it does nothing without them.
            let is_set = config.section::<Watch>().access().is_some();
            ticks
                .every(watch::TICK_MINUTES.minutes(), watch::check_if_due)
                .name(watch::COMMAND)
                .immediately()
                .when(move |host| is_set && watch::runs_in(host));
        })
        // Started before the first request, so that the first failure is already reported.
        .booted(|app| async move {
            app.resolve::<Reporting>().await?;
            for setting in app.config().section::<ErrorReports>().not_valid() {
                tracing::warn!("{setting} is not a valid address, so no errors are sent there");
            }
            if app.config().section::<Import>().is_too_short() {
                tracing::warn!("IMPORT_TOKEN has fewer than 32 characters, so months cannot be sent here");
            }
            Ok(())
        })
        .with_errors(|errors, config| {
            let reports = config.section::<ErrorReports>();
            errors.capture_backtraces(reports.server().is_some()).report_all(error_reports::report);
        })
        .with_views(|views, config| {
            if let Some(dsn) = config.section::<ErrorReports>().browser() {
                views.share("sentry_dsn", dsn);
                views.share("sentry_release", error_reports::release(config));
            }
        })
        .with_routing(|routing, config| {
            routing.web(routes::web::routes).health("/up");
            // Without a token the address does not exist, so it answers 404 like any other.
            if config.section::<Import>().token().is_some() {
                routing.api(routes::api::routes);
            }
        })
        .with_middleware(|middleware, _| {
            // The proxy in front of the site ends HTTPS and tells in headers what the request was. Without this the
            // addresses a page names for itself and for its picture would start with http://. Every caller is trusted,
            // because only the proxy can call: `compose.prod.yml` opens no port. Where others reach the site too, name
            // the networks of the proxy here instead.
            middleware.trust_proxies(["*"]);
            // Visitors only read: there are no forms to forge, no logins to remember and no cookies to encrypt. Without
            // these, no page sets a cookie, so no consent is needed.
            middleware.remove::<StartSession>().remove::<PreventRequestForgery>().remove::<EncryptCookies>();
            middleware
                .append(layer(CompressionLayer::new()))
                .append(one_address)
                .append(cache_built_files)
                .append(refuse_foreign_cookies)
                .append(security_headers)
                .append(error_reports::remember_page);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                // Every visitor sees the same page, so any cache may keep it, but must ask whether it changed:
                // a month can be withdrawn, and a new build renames the files a page loads.
                web.append(CacheHeaders::new().public().no_cache().etag());
            });
        })
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}
