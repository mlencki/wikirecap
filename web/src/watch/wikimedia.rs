//! Asks Wikimedia whether the files of a month are there, without downloading any.

use jiff::fmt::rfc2822::DateTimeParser;
use laravel::http::client;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;

use super::{AGENT, Outside, TIMEOUT_SECONDS, now};
use crate::config::watch::Watch;
use crate::languages;

/// A file that is still being written already has its name, so the files must have been left alone this long.
const SETTLED_MINUTES: i64 = 60;

pub enum Files {
    Ready,
    Missing,
    TooNew,
    /// Wikimedia asked for a pause, until this moment if it named one.
    Busy(Option<Timestamp>),
}

pub struct Wikimedia {
    outside: Inject<Outside>,
    agent: String,
    has_asked: bool,
}

impl Wikimedia {
    pub async fn new() -> laravel::Result<Self> {
        let config = laravel::config();
        let contact = config.section::<Watch>().contact();
        Ok(Self {
            outside: laravel::resolve::<Outside>().await?,
            agent: format!("{AGENT} ({contact})"),
            has_asked: false,
        })
    }

    /// Stops at the first file that is missing or too new: the month is not ready then, whatever the others are.
    pub async fn files_of(&mut self, month: &str) -> laravel::Result<Files> {
        for address in addresses(&self.outside.dumps, month) {
            // Wikimedia allows one request a second.
            if self.has_asked {
                task::sleep(self.outside.pause).await;
            }
            self.has_asked = true;
            let answer =
                client::head(&address).user_agent(&self.agent).timeout(TIMEOUT_SECONDS.seconds()).await?;
            match answer.status().as_u16() {
                200 => {}
                404 => return Ok(Files::Missing),
                429 | 503 => return Ok(Files::Busy(answer.header("retry-after").and_then(retry_at))),
                status => {
                    return Err(laravel::Error::msg(format!("Wikimedia answered {status} for {address}")));
                }
            }
            let changed = answer
                .header("last-modified")
                .and_then(|text| DateTimeParser::new().parse_timestamp(text).ok())
                .ok_or_else(|| {
                    laravel::Error::msg(format!("Wikimedia does not say when {address} was changed"))
                })?;
            if now() < changed.plus(SETTLED_MINUTES.minutes()) {
                return Ok(Files::TooNew);
            }
        }
        Ok(Files::Ready)
    }
}

/// Every file the run downloads, as `pipeline/src/extract.rs` names them. The clickstreams first: they come last.
fn addresses(dumps: &str, month: &str) -> Vec<String> {
    let mut addresses = Vec::new();
    for lang in languages::codes() {
        addresses.push(format!("{dumps}/clickstream/{month}/clickstream-{lang}wiki-{month}.tsv.gz"));
    }
    let (year, compact) = (&month[..4], month.replace('-', ""));
    addresses.push(format!("{dumps}/pageview_complete/monthly/{year}/{month}/pageviews-{compact}-user.bz2"));
    addresses
}

/// The header holds either seconds or a date.
fn retry_at(text: &str) -> Option<Timestamp> {
    if let Ok(seconds) = text.parse::<u32>() {
        return Some(now().plus(i64::from(seconds).seconds()));
    }
    DateTimeParser::new().parse_timestamp(text).ok()
}
