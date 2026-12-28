use laravel::http::Response;
use laravel::prelude::*;
use laravel::task;
use tokio::sync::Mutex;

use crate::models::Month;
use crate::pictures::{self, TitleWithViews, Words};
use crate::stories::bond;
use crate::text::{language_name, month_name, readable};

pub async fn month(lang: &'static str, month: String) -> laravel::Result<Response> {
    let stored = Month::public(lang, &month).await?;
    let leads = stored
        .overview()
        .await?
        .into_iter()
        .map(|mut story| story.titles.swap_remove(0))
        .map(|lead| TitleWithViews { title: lead.title, views: lead.views })
        .collect();
    let caption = format!("What people read on the {} Wikipedia", language_name(lang));
    answer(Words { when: month_name(&month), caption }, leads, stored.background()).await
}

pub async fn story(lang: &'static str, month: String, lead: String) -> laravel::Result<Response> {
    let stored = Month::public(lang, &month).await?;
    let titles = stored
        .story(&lead)
        .await?
        .members
        .iter()
        .map(|member| TitleWithViews { title: readable(&member.title), views: member.total })
        .collect();
    let caption = format!("{} on the {} Wikipedia", bond(stored.kind()?).caption, language_name(lang));
    answer(Words { when: month_name(&month), caption }, titles, stored.background()).await
}

struct Drawn {
    words: Words,
    titles: Vec<TitleWithViews>,
    background: Vec<String>,
    png: Vec<u8>,
}

/// The picture drawn last. A link that is shared is asked for by many programs at once, and one drawing answers them.
/// Whoever draws holds the lock: drawing takes a whole processor for about a tenth of a second, so many at once would
/// leave none for the pages.
static LAST: Mutex<Option<Drawn>> = Mutex::const_new(None);

/// The caller has checked that the month of the picture is published.
pub async fn answer(
    words: Words,
    titles: Vec<TitleWithViews>,
    background: Vec<String>,
) -> laravel::Result<Response> {
    let mut last = LAST.lock().await;
    // Compared with everything that is drawn, so a kept picture is never out of date.
    let kept = last
        .as_ref()
        .filter(|kept| kept.words == words && kept.titles == titles && kept.background == background)
        .map(|kept| kept.png.clone());
    let png = if let Some(png) = kept {
        png
    } else {
        // The lock goes along, so that it is held until the drawing ends, also when the visitor has gone.
        let drawing = task::spawn_blocking(move || -> laravel::Result<Vec<u8>> {
            let png = pictures::draw(&words, &titles, &background)?;
            *last = Some(Drawn { words, titles, background, png: png.clone() });
            Ok(png)
        });
        drawing.await??
    };
    // An hour, because a month can be withdrawn.
    Ok(png.with_header("content-type", "image/png").with_header("cache-control", "public, max-age=3600"))
}
