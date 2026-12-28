use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use laravel::prelude::*;
use laravel::view::View;
use laravel::{cache, db};
use serde::{Deserialize, Serialize};

use crate::http::handlers::shared::story_address;
use crate::languages;
use crate::models::Month;
use crate::stories::has_page;
use crate::years;

/// One map per language, so that more languages never make one file too big (50,000 addresses at most).
pub async fn index() -> laravel::Result<View> {
    let published = Month::query().filter(Month::published.eq(true)).pluck(Month::lang).await?;
    let maps: Vec<_> = languages::codes()
        .filter(|lang| published.iter().any(|published| published == lang))
        .map(|lang| format!("/sitemaps/{lang}.xml"))
        .collect();
    Ok(view("sitemap", data! { maps }).with_header("content-type", "application/xml"))
}

#[derive(Serialize, Deserialize)]
struct Page {
    address: String,
    /// When its month was last imported, or cut again by a migration.
    changed: Option<String>,
}

/// Months, years and stories of one language. Articles are left out: tens of thousands of pages, most of them about
/// the same articles month after month, are better found through their stories.
pub async fn show(file: String) -> laravel::Result<View> {
    let lang = file.strip_suffix(".xml").or_abort(404)?;
    if !languages::is_known(lang) {
        return Err(laravel::abort(404));
    }
    let months = dated_months(lang).await?;
    if months.is_empty() {
        return Err(laravel::abort(404));
    }
    let counted = years::counted(lang).await?;
    // The titles of every month are read for it, so the map is kept until a month is imported, published,
    // held or cut again by a migration, or gets its first views, which can give its year a page.
    let mut mark = DefaultHasher::new();
    (&months, &counted).hash(&mut mark);
    let name = format!("sitemap:3:{lang}:{:x}", mark.finish());
    let pages: Vec<Page> =
        cache::remember(&name, 30.days(), async || pages(lang, &months, &counted).await).await?;
    Ok(view("sitemap_language", data! { pages }).with_header("content-type", "application/xml"))
}

pub async fn robots() -> View {
    view("robots", data! {}).with_header("content-type", "text/plain; charset=utf-8")
}

/// The published months of a language, oldest first, with the time each was last changed.
async fn dated_months(lang: &str) -> laravel::Result<Vec<(String, String)>> {
    db::query!(
        "SELECT month, to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS changed
         FROM months WHERE lang = {lang} AND published ORDER BY month"
    )
    .select_as::<(String, String)>()
    .await
}

async fn pages(lang: &str, months: &[(String, String)], counted: &[String]) -> laravel::Result<Vec<Page>> {
    let changed: HashMap<&str, &str> =
        months.iter().map(|(month, at)| (month.as_str(), at.as_str())).collect();
    let mut pages = Vec::new();
    for year in years::years_of(counted) {
        let newest = years::months_of(counted, &year)
            .iter()
            .filter_map(|month| changed.get(month.as_str()))
            .max()
            .map(ToString::to_string);
        pages.push(Page { address: format!("/{lang}/{year}"), changed: newest });
    }
    let names: Vec<&str> = months.iter().map(|(month, _)| month.as_str()).collect();
    for stored in Month::public_among(lang, names).await? {
        let month = &stored.month;
        let at = changed.get(month.as_str()).map(ToString::to_string);
        pages.push(Page { address: format!("/{lang}/{month}"), changed: at.clone() });
        let kind = stored.kind()?;
        for story in stored.titles.iter().filter(|story| has_page(kind, story.len())) {
            pages.push(Page { address: story_address(lang, month, &story[0]), changed: at.clone() });
        }
    }
    if lang == languages::HOME {
        // The interface is English, so the page about the site goes with the English pages.
        pages.push(Page { address: "/about".into(), changed: None });
    }
    Ok(pages)
}
