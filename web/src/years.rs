//! The most read articles of a year, from the daily views of its published months. A month is counted when
//! it is published and its views are loaded.

use std::collections::HashMap;

use jiff::civil::Date;
use laravel::{cache, db};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::calendar::days;
use crate::models::Month;

/// How many titles a year shows.
pub const TITLES: i64 = 40;

/// Blocks in a year: 52 of seven days, the last with the one or two days left over.
const BLOCKS: u32 = 52;

/// Some days of a year, shown as one step of its film.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct Step {
    /// The first and the last day, as `2026-03-05`.
    pub from: String,
    pub to: String,
    pub days: u32,
}

pub struct Article {
    /// As in the extract, with `_` for spaces.
    pub title: String,
    pub views: u64,
    /// Views in every step of the year.
    pub steps: Vec<u64>,
    /// The month with the most views.
    pub best_month: String,
}

pub struct Year {
    pub steps: Vec<Step>,
    pub titles: Vec<Article>,
}

/// The months of a language that can be counted, in order.
pub async fn counted(lang: &str) -> laravel::Result<Vec<String>> {
    let mut months =
        Month::query().filter(Month::lang.eq(lang) & Month::is_counted()).pluck(Month::month).await?;
    months.sort();
    Ok(months)
}

/// Years that have a counted month in this language, in order.
pub async fn years(lang: &str) -> laravel::Result<Vec<String>> {
    Ok(years_of(&counted(lang).await?))
}

/// The years of these months, which are in order.
#[must_use]
pub fn years_of(months: &[String]) -> Vec<String> {
    let mut years: Vec<String> = months.iter().map(|month| month[..4].to_string()).collect();
    years.dedup();
    years
}

/// Those of the months that are in the year.
#[must_use]
pub fn months_of(months: &[String], year: &str) -> Vec<String> {
    months.iter().filter(|month| &month[..4] == year).cloned().collect()
}

/// The languages that have a counted month in this year, by code.
pub async fn languages_with(year: &str) -> laravel::Result<Vec<String>> {
    let in_year = db::raw!("left(month, 4) = {year}");
    let mut languages = Month::query().filter(in_year).filter(Month::is_counted()).pluck(Month::lang).await?;
    languages.sort();
    languages.dedup();
    Ok(languages)
}

/// The most read articles of these months of one year. There must be at least one, and all must be counted ones.
pub async fn year(lang: &str, months: &[String]) -> laravel::Result<Year> {
    // A page read almost only without a source is read by programs, not people. One with no visits in the
    // clickstream at all stays.
    let top = db::query!(
        "SELECT title, sum(total)::bigint AS views, (array_agg(month ORDER BY total DESC, month))[1] AS best_month
         FROM article_views
         WHERE lang = {lang} AND month IN ({...months})
         GROUP BY title
         HAVING sum(from_empty) * 10 < 9 * sum(from_search + from_empty + from_internal + from_external + from_other)
            OR sum(from_search + from_empty + from_internal + from_external + from_other) = 0
         ORDER BY views DESC, title COLLATE \"C\"
         LIMIT {TITLES}"
    )
    .select()
    .await?;
    let steps = blocks(months)?;
    // Blocks without a counted day have no step.
    let mut step_of_block: HashMap<u32, usize> = HashMap::new();
    for (position, step) in steps.iter().enumerate() {
        step_of_block.insert(block_of(step.from.parse()?), position);
    }
    let mut titles = Vec::new();
    for row in &top {
        titles.push(Article {
            title: row.try_get("title")?,
            views: row.try_get::<i64>("views")?.cast_unsigned(),
            steps: vec![0; steps.len()],
            best_month: row.try_get("best_month")?,
        });
    }
    if titles.is_empty() {
        return Ok(Year { steps, titles });
    }
    let names: Vec<&str> = titles.iter().map(|article| article.title.as_str()).collect();
    let rows = db::query!(
        "SELECT title, month, array_to_string(daily, ';') AS daily
         FROM article_views
         WHERE lang = {lang} AND month IN ({...months}) AND title IN ({...names})"
    )
    .select()
    .await?;
    let at: HashMap<String, usize> =
        titles.iter().enumerate().map(|(at, article)| (article.title.clone(), at)).collect();
    for row in &rows {
        let (title, month, daily): (String, String, String) =
            (row.try_get("title")?, row.try_get("month")?, row.try_get("daily")?);
        let article = &mut titles[at[&title]];
        // The import stores a number for every day of the month and no more.
        for (day, views) in days(&month)?.zip(daily.split(';')) {
            if let Some(step) = step_of_block.get(&block_of(day)) {
                article.steps[*step] += views.parse::<u64>()?;
            }
        }
    }
    Ok(Year { steps, titles })
}

/// The steps of a year of which only these months are counted: blocks of seven days counted from 1 January,
/// holding only days of these months. A block without one is left out.
pub fn blocks(months: &[String]) -> laravel::Result<Vec<Step>> {
    let mut blocks: Vec<(u32, Step)> = Vec::new();
    for month in months {
        for day in days(month)? {
            let (date, block) = (day.to_string(), block_of(day));
            match blocks.last_mut() {
                Some((last, step)) if *last == block => {
                    step.to = date;
                    step.days += 1;
                }
                _ => blocks.push((block, Step { from: date.clone(), to: date, days: 1 })),
            }
        }
    }
    Ok(blocks.into_iter().map(|(_, step)| step).collect())
}

/// The block of its year a day is in, from 0.
fn block_of(day: Date) -> u32 {
    ((u32::from(day.day_of_year().unsigned_abs()) - 1) / 7).min(BLOCKS - 1)
}

/// The name under which the slow part of a year page is kept. It holds the months counted, so a month that is
/// published or held gets another name by itself. The number in front changes when what is kept changes shape.
#[must_use]
pub fn kept_as(lang: &str, year: &str, months: &[String]) -> String {
    format!("year:5:{lang}:{year}:{}", months.join(","))
}

/// Forget the kept pages of the year of this month. Every command that changes a month calls it afterwards, also
/// publishing and holding: they make an older name valid again, and its page may be from before an import.
pub async fn forget(month: &str) -> laravel::Result<()> {
    let year = &month[..4];
    for lang in crate::languages::codes() {
        cache::forget(&kept_as(lang, year, &months_of(&counted(lang).await?, year))).await?;
    }
    Ok(())
}
