use laravel::config::Section;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page};
use serde::Serialize;
use ts_rs::TS;

use crate::config::version::Version;
use crate::languages::HOME;
use crate::models::Month;

/// What the about page takes from the configuration of the server.
#[derive(Debug, Clone, Section)]
pub struct Site {
    /// How long the server keeps its logs.
    #[env("SITE_LOG_DAYS", default = 14)]
    pub log_days: u32,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AboutPage {
    /// The newest published month, where the name of the site leads.
    home: Option<String>,
    log_days: u32,
    /// Such as `1.2.3`; none when this is not a release.
    version: Option<String>,
}

pub async fn show() -> laravel::Result<Page> {
    let config = laravel::config();
    let site = config.section::<Site>();
    let home = Month::public_months(HOME).await?.pop().map(|month| format!("/{HOME}/{month}"));
    let version = config.section::<Version>().number().map(str::to_owned);
    head::merge(Head::new().title("About"));
    Ok(inertia::render("About", AboutPage { home, log_days: site.log_days, version }))
}
