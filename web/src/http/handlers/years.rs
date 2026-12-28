use std::collections::HashMap;

use laravel::cache;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::http::handlers::pictures::answer;
use crate::http::handlers::shared::{address_of, heading, list, neighbours, preview};
use crate::models::Month;
use crate::pictures::{TitleWithViews, Words};
use crate::plain::{Item, Link, List, Plain};
use crate::stories::{Opens, opens_in_year};
use crate::text::{language_name, month_name, readable};
use crate::years::{self, Step, Year};

#[derive(Serialize, TS)]
pub struct YearPage {
    year: String,
    lang: String,
    /// The languages that have this year.
    languages: Vec<String>,
    /// The published months of this language, oldest first.
    months: Vec<String>,
    /// The years that can be shown in this language.
    years: Vec<String>,
    #[serde(flatten)]
    kept: Kept,
}

/// The part of a page that is slow to make: the views of up to twelve months are added up.
/// It is kept until a month of the year is imported, published, held or cut again by a migration.
#[derive(Serialize, Deserialize, TS)]
struct Kept {
    /// The counted months of this year: published, and with their views loaded.
    covered: Vec<String>,
    steps: Vec<Step>,
    /// One title each: the page is drawn as a month of stories.
    stories: Vec<StoryInYear>,
    background: Vec<String>,
}

#[derive(Serialize, Deserialize, TS)]
struct StoryInYear {
    group: Option<usize>,
    titles: [TitleInYear; 1],
}

#[derive(Serialize, Deserialize, TS)]
struct TitleInYear {
    title: String,
    views: u64,
    /// Views a day in the strongest step.
    peak: u64,
    /// Views in every step.
    steps: Vec<u64>,
    /// The month in which the article was read most.
    month: String,
    /// The lead of its story there. A title in no story is its own.
    lead: String,
    opens: Opens,
}

/// Where an article is in its best month.
struct Place {
    /// The lead of its story.
    lead: String,
    opens: Opens,
}

const KEPT_DAYS: i64 = 30;

pub async fn show(lang: &'static str, year: String) -> laravel::Result<Page> {
    let counted = years::counted(lang).await?;
    let kept = kept(lang, &year, years::months_of(&counted, &year)).await?;
    let names = &kept.background;
    head::merge(
        Head::new()
            .title(format!("Most read on {} Wikipedia in {year}", language_name(lang)))
            .description(format!(
                "The most read articles of {year} on the {} Wikipedia: {}.",
                language_name(lang),
                list(names, 4)
            ))
            .og_image(preview(format!("/pictures/{lang}/{year}"), names)),
    );
    let languages = years::languages_with(&year).await?;
    let months = Month::public_months(lang).await?;
    let years = years::years_of(&counted);
    let plain = plain(lang, &year, &years, &kept);
    Ok(inertia::render("Year", YearPage { year, lang: lang.to_string(), languages, months, years, kept })
        .with_view_data("plain", plain))
}

pub async fn picture(lang: &'static str, year: String) -> laravel::Result<Response> {
    let covered = years::months_of(&years::counted(lang).await?, &year);
    let kept = kept(lang, &year, covered).await?;
    let titles = kept
        .stories
        .into_iter()
        .map(|StoryInYear { titles: [title], .. }| TitleWithViews { title: title.title, views: title.views })
        .collect();
    let caption = format!("The most read on the {} Wikipedia", language_name(lang));
    answer(Words { when: year, caption }, titles, kept.background).await
}

fn plain(lang: &str, year: &str, years: &[String], kept: &Kept) -> Plain {
    let mut links: Vec<Link> =
        neighbours(years, year).map(|one| Link::new(one, format!("/{lang}/{one}"))).collect();
    links.extend(kept.covered.iter().map(|month| Link::new(month_name(month), format!("/{lang}/{month}"))));
    let items = kept
        .stories
        .iter()
        .map(|StoryInYear { titles: [title], .. }| {
            let href = address_of(title.opens, lang, &title.month, &title.lead, &title.title);
            Item::new(&title.title, Some(href), title.views, "views")
        })
        .collect();
    Plain {
        home: format!("/{lang}/{year}"),
        heading: heading(year, None),
        lang: lang.to_string(),
        links,
        lists: vec![List { heading: None, items }],
    }
}

/// The slow part of the page of a year with these counted months; 404 when there are none.
async fn kept(lang: &str, year: &str, covered: Vec<String>) -> laravel::Result<Kept> {
    if covered.is_empty() {
        return Err(laravel::abort(404));
    }
    let name = years::kept_as(lang, year, &covered);
    cache::remember(&name, KEPT_DAYS.days(), async || make(lang, covered).await).await
}

async fn make(lang: &str, covered: Vec<String>) -> laravel::Result<Kept> {
    let found = years::year(lang, &covered).await?;
    let mut places = places(lang, &found).await?;
    let names: Vec<String> = found.titles.iter().map(|article| readable(&article.title)).collect();
    let stories = found
        .titles
        .iter()
        .map(|article| {
            let means =
                article.steps.iter().zip(&found.steps).map(|(views, step)| views / u64::from(step.days));
            let place = places
                .remove(&(article.best_month.clone(), article.title.clone()))
                .unwrap_or_else(|| Place { lead: readable(&article.title), opens: Opens::Month });
            let title = TitleInYear {
                title: readable(&article.title),
                views: article.views,
                peak: means.max().unwrap_or(0),
                steps: article.steps.clone(),
                month: article.best_month.clone(),
                lead: place.lead,
                opens: place.opens,
            };
            StoryInYear { group: None, titles: [title] }
        })
        .collect();
    Ok(Kept { covered, steps: found.steps, stories, background: names })
}

/// By month and title, for every title that is in a story of one of the best months.
async fn places(lang: &str, year: &Year) -> laravel::Result<HashMap<(String, String), Place>> {
    let best: Vec<&str> = year.titles.iter().map(|article| article.best_month.as_str()).collect();
    let mut places = HashMap::new();
    for stored in Month::public_among(lang, best).await? {
        let kind = stored.kind()?;
        for story in stored.titles.iter() {
            for (position, title) in story.iter().enumerate() {
                let opens = opens_in_year(kind, story.len(), position);
                let place = Place { lead: readable(&story[0]), opens };
                places.insert((stored.month.clone(), title.clone()), place);
            }
        }
    }
    Ok(places)
}
