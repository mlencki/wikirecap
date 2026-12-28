use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
#[must_use]
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            // Never the development database. Every test gets its own copy of this one.
            ("DATABASE_URL", "postgres://wikirecap:wikirecap@database/wikirecap_test"),
            ("APP_DEBUG", "true"),
            // The tests name these in what they expect, whatever `.env` holds.
            ("APP_NAME", "WikiRecap"),
            ("APP_URL", "http://localhost:8300"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            // Off, whatever `.env` holds; the tests that need it set their own.
            ("IMPORT_TOKEN", ""),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            // No e-mail is sent, whatever `.env` holds.
            ("RESEND_API_KEY", ""),
            ("SEARCH_ENGINE", "database"),
            // Failures of tests are never sent, whatever `.env` holds.
            ("SENTRY_BROWSER_DSN", ""),
            ("SENTRY_DSN", ""),
            // Not a release, whatever `.env` holds.
            ("SITE_VERSION", ""),
            ("SMS_SENDER", "log"),
            // Nothing outside is asked, whatever `.env` holds.
            ("WATCH_GITHUB_TOKEN", ""),
            ("WATCH_MAIL_FROM", ""),
            ("WATCH_MAIL_TO", ""),
            ("WATCH_REPOSITORY", ""),
            ("WATCH_SIGN_OF_LIFE", ""),
            ("WIKIRECAP_CONTACT", ""),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
