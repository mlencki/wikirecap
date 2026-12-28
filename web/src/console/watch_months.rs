use laravel::config::Section;
use laravel::console::{Console, command};

use crate::config::watch::{NO_MAIL, NOT_SET, Watch};
use crate::watch;

/// Look for new months until stopped, and start the monthly run for each.
// The looking is done by the tick that `src/app.rs` adds for this command.
#[command("months:watch", long_running, with_ticks)]
pub async fn watch_months(console: &mut Console, settings: Section<Watch>) -> laravel::Result<u8> {
    if settings.access().is_none() {
        console.error(NOT_SET);
        return Ok(1);
    }
    let shutdown = console.trap_shutdown()?;
    tracing::info!("looking for new months");
    if settings.mail().is_none() {
        tracing::info!("{NO_MAIL}");
    }
    shutdown.wait().await;
    Ok(0)
}

/// Look for a new month once, now, and start the monthly run for it.
#[command("months:check")]
pub async fn check_months(
    console: &mut Console,
    settings: Section<Watch>,
    /// Say what a check would do, but start nothing and write nothing.
    #[arg(long)]
    dry_run: bool,
) -> laravel::Result<u8> {
    if dry_run {
        console.info(watch::dry_run().await?.to_string());
        return Ok(0);
    }
    let Some(access) = settings.access() else {
        console.error(NOT_SET);
        return Ok(1);
    };
    console.info(watch::check(&access, settings.sign_of_life()).await?.to_string());
    Ok(0)
}
