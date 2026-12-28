use laravel::console::{Console, command};

use crate::models::Month;

/// Make a month public, in every language unless one is named.
#[command("month:publish")]
pub async fn publish_month(
    console: &mut Console,
    /// For example 2026-11.
    month: String,
    /// Only this language, for example `de`.
    #[arg(long)]
    lang: Option<String>,
) -> laravel::Result<u8> {
    set_published(console, &month, lang.as_deref(), true).await
}

/// Hide a month again, also one that was published, in every language unless one is named.
#[command("month:hold")]
pub async fn hold_month(
    console: &mut Console,
    /// For example 2026-11.
    month: String,
    /// Only this language, for example `de`.
    #[arg(long)]
    lang: Option<String>,
) -> laravel::Result<u8> {
    set_published(console, &month, lang.as_deref(), false).await
}

async fn set_published(
    console: &mut Console,
    month: &str,
    lang: Option<&str>,
    published: bool,
) -> laravel::Result<u8> {
    let mut months = Month::query().filter(Month::month.eq(month));
    if let Some(lang) = lang {
        months = months.filter(Month::lang.eq(lang));
    }
    let changed = months.update().published(published).await?;
    if changed == 0 {
        console.error(format!(
            "No month {month} {}was imported.",
            lang.map_or_default(|lang| format!("in {lang} "))
        ));
        return Ok(1);
    }
    crate::years::forget(month).await?;
    let state = if published { "published" } else { "held" };
    console.info(format!("{month}: {changed} language(s) {state}."));
    Ok(0)
}
