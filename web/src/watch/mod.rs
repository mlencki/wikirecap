//! Finds out that Wikimedia has published a month and starts the monthly run for it (docs/architecture.md, "The
//! watcher"). `months:watch` does this all the time and `months:check` once.

mod github;
mod mail;
mod runs;
mod wikimedia;

use std::fmt;

use jiff::civil::Date;
use laravel::cache;
use laravel::foundation::Host;
use laravel::http::client;
use laravel::mail::Message;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;

use crate::config::version::Version;
use crate::config::watch::{Access, NOT_SET, Watch};
use wikimedia::{Files, Wikimedia};

/// The command that runs the tick.
pub const COMMAND: &str = "months:watch";

/// How often the watcher asks the database whether a check is due. Most ticks do nothing.
pub const TICK_MINUTES: i64 = 15;

/// A check is due this long after the last good one, so restarts neither delay the checks nor add any.
pub const HOURS_BETWEEN_CHECKS: i64 = 6;

/// How far back a lacking month is still asked about, counted from last month. Months were up to five months late.
pub const MONTHS_BACK: i64 = 12;

const TIMEOUT_SECONDS: i64 = 30;

/// A check that takes longer is given up, so that it never goes on after its lock has ended. Twelve lacking months
/// on a slow day could otherwise take most of an hour.
const CHECK_MINUTES: i64 = 8;

/// Longer than a check may take: it ends by itself when a killed check could not give it back.
const LOCK_MINUTES: i64 = 10;
const _: () = assert!(CHECK_MINUTES < LOCK_MINUTES);

/// Wikimedia is left alone for no longer than this, whatever it asks for: one odd answer could otherwise stop the
/// watcher for years.
const LONGEST_PAUSE_HOURS: i64 = 24;

/// The services the check talks to. Tests put their own in place.
pub struct Outside {
    pub dumps: String,
    pub github: String,
}

impl Default for Outside {
    fn default() -> Self {
        Self {
            dumps: "https://dumps.wikimedia.org/other".to_owned(),
            github: "https://api.github.com".to_owned(),
        }
    }
}

/// How a check ended, when nothing went wrong.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    NothingNew,
    /// The run of this month was started.
    Started(String),
    /// The run of this month has not ended, so no other was started.
    Running(String),
    /// Only in a dry run: this month would be started.
    WouldStart(String),
    /// Wikimedia asked for a pause, so the check stopped early.
    Paused,
    /// Another check is running.
    Taken,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingNew => write!(f, "No new month."),
            Self::Started(month) => write!(f, "{month}: run started."),
            Self::Running(month) => write!(f, "{month}: its run has not ended."),
            Self::WouldStart(month) => write!(f, "{month}: ready; its run would be started."),
            Self::Paused => write!(f, "Wikimedia asked for a pause; the check stopped."),
            Self::Taken => write!(f, "Another check is running."),
        }
    }
}

/// The server and the queue workers do not look for months, only the command made for it.
#[must_use]
pub fn runs_in(host: &Host) -> bool {
    matches!(host, Host::Command(name) if name == COMMAND)
}

/// What the tick calls: a check, unless the last good one is recent.
pub async fn check_if_due() -> laravel::Result<()> {
    if let Some(finished) = runs::last_check().await?
        && now() < finished.plus(HOURS_BETWEEN_CHECKS.hours())
    {
        return Ok(());
    }
    let config = laravel::config();
    let settings = config.section::<Watch>();
    let access = settings.access().ok_or_else(|| laravel::Error::msg(NOT_SET))?;
    let outcome = check(&access, settings.sign_of_life()).await?;
    tracing::info!("{outcome}");
    Ok(())
}

/// One check, now. A good one is followed by a request to the address of the sign of life, if there is one.
pub async fn check(access: &Access, sign_of_life: Option<&str>) -> laravel::Result<Outcome> {
    let lock = cache::lock("months:check", LOCK_MINUTES.minutes())?;
    let within_time = async || task::timeout(CHECK_MINUTES.minutes(), next_step(access)).await?;
    let Some(outcome) = lock.get(within_time).await? else {
        return Ok(Outcome::Taken);
    };
    // A check that was cut short is no sign that all is well, and the next tick may try again.
    if outcome != Outcome::Paused {
        runs::record_check(now()).await?;
        if let Some(address) = sign_of_life {
            send_sign_of_life(address).await;
        }
    }
    Ok(outcome)
}

/// What a check would do, as far as the database and Wikimedia tell. Starts nothing and writes nothing.
pub async fn dry_run() -> laravel::Result<Outcome> {
    if let Some((month, _)) = runs::open().await? {
        return Ok(Outcome::Running(month));
    }
    if let Some(month) = runs::not_started().await? {
        return Ok(Outcome::WouldStart(month));
    }
    if is_paused().await? {
        return Ok(Outcome::Paused);
    }
    Ok(match find_month().await? {
        Search::Found(month) => Outcome::WouldStart(month),
        Search::Nothing => Outcome::NothingNew,
        Search::Busy(_) => Outcome::Paused,
    })
}

/// The steps of a check, in the order that docs/architecture.md gives.
async fn next_step(access: &Access) -> laravel::Result<Outcome> {
    if let Some((month, run)) = runs::open().await?
        && !close_if_ended(access, &month, run).await?
    {
        return Ok(Outcome::Running(month));
    }
    // A month whose start failed comes first. Wikimedia need not be asked about it again.
    if let Some(month) = runs::not_started().await? {
        return start(access, month).await;
    }
    if is_paused().await? {
        return Ok(Outcome::Paused);
    }
    match find_month().await? {
        Search::Nothing => Ok(Outcome::NothingNew),
        Search::Busy(until) => {
            if let Some(until) = until {
                runs::pause_until(until.min(now().plus(LONGEST_PAUSE_HOURS.hours()))).await?;
            }
            Ok(Outcome::Paused)
        }
        Search::Found(month) => {
            if runs::record_found(&month, now()).await? {
                start(access, month).await
            } else {
                Ok(Outcome::NothingNew)
            }
        }
    }
}

/// Asks GitHub about a run. When it has ended, the end is stored and told about. False while it goes on.
async fn close_if_ended(access: &Access, month: &str, run: i64) -> laravel::Result<bool> {
    let Some(conclusion) = github::conclusion(access, month, run).await? else {
        return Ok(false);
    };
    tracing::info!("{month}: run ended, {conclusion}");
    // Asked before the end is stored: if this fails, the run stays open and the next check asks again.
    let (public, held) = runs::languages(month).await?;
    let has_arrived = !public.is_empty() || !held.is_empty();
    runs::record_end(month, &conclusion, now()).await?;
    if conclusion != "success" {
        laravel::report(laravel::Error::msg(format!(
            "the run {run} of {month} ended with: {conclusion}. It is not started again by itself"
        )));
    } else if !has_arrived {
        // The run succeeds also when it had no address or token of the site and sent nothing.
        laravel::report(laravel::Error::msg(format!(
            "the run {run} of {month} succeeded, but the month has not arrived at the site"
        )));
    }
    // After the end is stored, so that it is never sent twice. One that fails is not sent again.
    let page = github::page(access, run);
    send_mail(month, mail::run_ended(month, &conclusion, &public, &held, &page)).await;
    Ok(true)
}

async fn send_mail(month: &str, message: Message) {
    let Some(settings) = laravel::config().section::<Watch>().mail() else { return };
    if let Err(error) = mail::send(&settings, message).await {
        laravel::report(error.context(format!("the e-mail about the run of {month} could not be sent")));
    }
}

async fn start(access: &Access, month: String) -> laravel::Result<Outcome> {
    if let Some(run) = github::start(access, &month).await? {
        tracing::info!("{month}: run {run} started");
        runs::record_start(&month, run, now()).await?;
    } else {
        // It cannot be followed, and starting it again could go on for ever.
        runs::record_unnamed_start(&month, now()).await?;
        laravel::report(laravel::Error::msg(format!(
            "GitHub started the run of {month} without telling its number, so its end will not be noticed"
        )));
    }
    Ok(Outcome::Started(month))
}

async fn is_paused() -> laravel::Result<bool> {
    Ok(runs::paused_until().await?.is_some_and(|until| now() < until))
}

enum Search {
    Nothing,
    Found(String),
    /// Wikimedia asked for a pause, until this moment if it named one.
    Busy(Option<Timestamp>),
}

/// The oldest lacking month whose files are all there.
async fn find_month() -> laravel::Result<Search> {
    let known = runs::known_months().await?;
    let mut wikimedia = Wikimedia::new().await?;
    for month in last_months(laravel::now().date())? {
        if known.contains(&month) {
            continue;
        }
        match wikimedia.files_of(&month).await? {
            Files::Ready => {
                tracing::info!("{month}: ready");
                return Ok(Search::Found(month));
            }
            Files::Missing => tracing::info!("{month}: not published yet"),
            Files::TooNew => tracing::info!("{month}: files too new, perhaps still being written"),
            Files::Busy(until) => return Ok(Search::Busy(until)),
        }
    }
    Ok(Search::Nothing)
}

/// The months that are asked about, oldest first, the last of them the one before `today`.
pub fn last_months(today: Date) -> laravel::Result<Vec<String>> {
    let first = today.first_of_month();
    let mut months = Vec::new();
    for back in (1..=MONTHS_BACK).rev() {
        months.push(first.checked_sub(back.months())?.strftime("%Y-%m").to_string());
    }
    Ok(months)
}

/// Tells a service that raises an alarm when this stops coming. Why it failed is said without the address.
async fn send_sign_of_life(address: &str) {
    let answer =
        client::get(address).redact_url().user_agent(agent()).timeout(TIMEOUT_SECONDS.seconds()).await;
    match answer {
        Ok(answer) if answer.successful() => {}
        Ok(answer) => tracing::warn!("the sign of life was answered with {}", answer.status().as_u16()),
        Err(_) => tracing::warn!("the sign of life could not be sent"),
    }
}

/// How the watcher names itself to everyone it asks, such as `wikirecap-web/1.2.3`.
fn agent() -> String {
    let name = env!("CARGO_PKG_NAME");
    match laravel::config().section::<Version>().number() {
        Some(number) => format!("{name}/{number}"),
        None => name.to_owned(),
    }
}

fn now() -> Timestamp {
    laravel::now().timestamp()
}
