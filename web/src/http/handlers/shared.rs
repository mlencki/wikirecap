//! What the pages of a month, its stories and its articles have in common, and the few words the year shares.

use laravel::head::OgImage;
use laravel::head::schema::Breadcrumbs;
use serde::Serialize;
use ts_rs::TS;

use crate::models::Month;
use crate::pictures;
use crate::plain::Link;
use crate::stories::Opens;
use crate::text::{in_address, month_name};

#[derive(Serialize, TS)]
pub struct Common {
    pub month: String,
    pub lang: String,
    /// The languages in which this month is published.
    pub languages: Vec<String>,
    /// The published months of this language, oldest first.
    pub months: Vec<String>,
    /// The years that can be shown as a whole in this language.
    pub years: Vec<String>,
    /// Titles of the month for the running text behind the page.
    pub background: Vec<String>,
}

/// A published month, and what every page of it holds.
pub async fn shown(lang: &str, month: &str) -> laravel::Result<(Common, Month)> {
    let stored = Month::public(lang, month).await?;
    let same_month = Month::query().filter(Month::month.eq(month) & Month::published.eq(true));
    let mut languages = same_month.pluck(Month::lang).await?;
    languages.sort();
    let common = Common {
        month: month.to_owned(),
        lang: lang.to_owned(),
        languages,
        months: Month::public_months(lang).await?,
        years: crate::years::years(lang).await?,
        background: stored.background(),
    };
    Ok((common, stored))
}

/// The sentence at the top of every page, with the title of a story or an article for screen readers.
pub fn heading(month_or_year: &str, name: Option<&str>) -> String {
    let when = month_name(month_or_year);
    match name {
        Some(name) => format!("What people read on Wikipedia, {when}: {name}"),
        None => format!("What people read on Wikipedia, {when}"),
    }
}

/// The arrows to the months before and after, and the whole year when it can be shown.
pub fn around(common: &Common) -> Vec<Link> {
    let lang = &common.lang;
    let mut links: Vec<Link> = neighbours(&common.months, &common.month)
        .map(|month| Link::new(month_name(month), format!("/{lang}/{month}")))
        .collect();
    let year = &common.month[..4];
    if common.years.iter().any(|one| one == year) {
        links.push(Link::new(format!("The whole year {year}"), format!("/{lang}/{year}")));
    }
    links
}

/// The one before and the one after, those that exist.
pub fn neighbours<'a>(all: &'a [String], one: &str) -> impl Iterator<Item = &'a String> {
    let at = all.iter().position(|other| other == one);
    let before = at.and_then(|at| at.checked_sub(1)).and_then(|at| all.get(at));
    let after = at.and_then(|at| all.get(at + 1));
    before.into_iter().chain(after)
}

/// Month › story › article, with whole addresses as search engines want them.
pub fn crumbs(lang: &str, month: &str, below: &[(&str, &str)]) -> Breadcrumbs {
    let site = &laravel::config().app.url;
    let mut crumbs = Breadcrumbs::new().item(month_name(month), format!("{site}/{lang}/{month}"));
    for (name, address) in below {
        crumbs = crumbs.item(*name, format!("{site}{address}"));
    }
    crumbs
}

pub fn story_address(lang: &str, month: &str, lead: &str) -> String {
    format!("/{lang}/{month}/{}", in_address(lead))
}

/// The view of an article in the story at this address.
pub fn article_address(story_address: &str, title: &str) -> String {
    format!("{story_address}/{}", in_address(title))
}

/// Where a title of the story with this lead leads, by what it opens. `linkTo` in `web/resources/js/links.ts` writes the
/// same addresses.
pub fn address_of(opens: Opens, lang: &str, month: &str, lead: &str, title: &str) -> String {
    match opens {
        Opens::Month => format!("/{lang}/{month}"),
        Opens::Story => story_address(lang, month, lead),
        Opens::Article => article_address(&story_address(lang, month, lead), title),
        Opens::Wikipedia => on_wikipedia(lang, title),
    }
}

pub fn on_wikipedia(lang: &str, title: &str) -> String {
    format!("https://{lang}.wikipedia.org/wiki/{}", in_address(title))
}

/// The first few names, joined for a sentence.
pub fn list(names: &[String], count: usize) -> String {
    names[..names.len().min(count)].join(", ")
}

/// The picture that link previews show for a page.
pub fn preview(address: String, titles: &[String]) -> OgImage {
    OgImage::new(address)
        .alt(format!("The most read: {}", list(titles, 4)))
        .size(pictures::WIDTH, pictures::HEIGHT)
}
