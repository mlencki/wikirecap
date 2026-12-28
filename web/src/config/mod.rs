mod database;
pub mod error_reports;
pub mod import;
pub mod version;
pub mod watch;

/// An empty line in `.env` counts as not set.
fn filled(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}
