use laravel::config::Section;
use sentry::types::Dsn;

use super::filled;

/// The two addresses (DSN) of the Sentry projects. One that is not valid counts as not set. Kept out of the
/// repository, and without `Debug`, so that they cannot be printed by mistake.
#[derive(Clone, Section)]
pub struct ErrorReports {
    #[env("SENTRY_DSN")]
    server_dsn: Option<String>,

    /// Given to the pages, which load the browser's reporter only when it is set.
    #[env("SENTRY_BROWSER_DSN")]
    browser_dsn: Option<String>,
}

impl ErrorReports {
    #[must_use]
    pub fn server(&self) -> Option<&str> {
        valid(self.server_dsn.as_deref())
    }

    #[must_use]
    pub fn browser(&self) -> Option<&str> {
        valid(self.browser_dsn.as_deref())
    }

    /// The server that the browser's reporter sends to, such as `https://sentry.example`.
    #[must_use]
    pub fn browser_origin(&self) -> Option<String> {
        let dsn: Dsn = self.browser()?.parse().ok()?;
        Some(dsn.envelope_api_url().origin().ascii_serialization())
    }

    /// The names of the settings that hold something else than an address.
    #[must_use]
    pub fn not_valid(&self) -> Vec<&'static str> {
        let mut names = Vec::new();
        for (name, dsn) in [("SENTRY_DSN", &self.server_dsn), ("SENTRY_BROWSER_DSN", &self.browser_dsn)] {
            if filled(dsn.as_deref()).is_some() && valid(dsn.as_deref()).is_none() {
                names.push(name);
            }
        }
        names
    }
}

fn valid(dsn: Option<&str>) -> Option<&str> {
    filled(dsn).filter(|dsn| dsn.parse::<Dsn>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_that_is_not_valid_is_named_and_one_that_is_not_set_is_not() {
        let settings = |server: &str| ErrorReports { server_dsn: Some(server.to_owned()), browser_dsn: None };
        assert_eq!(settings("sentry.invalid/1").not_valid(), ["SENTRY_DSN"]);
        assert!(settings("sentry.invalid/1").server().is_none());
        for sound in [" ", "https://public@sentry.invalid/1"] {
            assert!(settings(sound).not_valid().is_empty(), "{sound}");
        }
    }
}
