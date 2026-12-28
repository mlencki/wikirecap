use laravel::db::{self, Condition, Json};
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use wikirecap_shared_types::Kind;

use crate::calendar::is_month;
use crate::models::Story;
use crate::stories::StoredStory;
use crate::text::readable;

/// One month in one language. A query of a model reads every field, so two columns are left out here: `overview`,
/// which only the page of the month needs, and `proposal`, the whole document, which no page needs.
#[model]
pub struct Month {
    pub id: i64,
    pub month: String,
    pub lang: String,
    #[default]
    pub published: bool,
    // Text, because an enum of another crate cannot be a column. The method that reads it has the name `kind`.
    #[column("kind")]
    #[default]
    pub stored_kind: String,
    /// The titles of every story after the review, as in the data. The first of each is its lead.
    pub titles: Json<Vec<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Month {
    /// A published month; 404 for any other, and for an address that names no month.
    pub async fn public(lang: &str, month: &str) -> laravel::Result<Month> {
        if !is_month(month) {
            return Err(laravel::abort(404));
        }
        Month::query()
            .filter(Month::lang.eq(lang) & Month::month.eq(month) & Month::published.eq(true))
            .first_or_fail()
            .await
    }

    /// Those of the months that are published in this language, oldest first. One query for all of them.
    pub async fn public_among(lang: &str, months: Vec<&str>) -> laravel::Result<Vec<Month>> {
        Month::query()
            .filter(Month::lang.eq(lang) & Month::month.is_in(months) & Month::published.eq(true))
            .order_by(Month::month)
            .get()
            .await
    }

    /// Published, and with its views loaded, so that it can be part of a year.
    #[must_use]
    pub fn is_counted() -> Condition {
        Month::published.eq(true)
            & db::raw!(
                "EXISTS (SELECT 1 FROM article_views WHERE article_views.lang = months.lang AND article_views.month = months.month)"
            )
    }

    /// The published months of a language, oldest first.
    pub async fn public_months(lang: &str) -> laravel::Result<Vec<String>> {
        let published = Month::query().filter(Month::lang.eq(lang) & Month::published.eq(true));
        let mut months = published.pluck(Month::month).await?;
        months.sort();
        Ok(months)
    }

    /// What the page of the month needs of its stories.
    pub async fn overview(&self) -> laravel::Result<Vec<StoredStory>> {
        let id = self.id;
        let row = db::query!("SELECT overview FROM months WHERE id = {id}").select_one().await?;
        let Json(overview) = row.or_abort(404)?.try_get("overview")?;
        Ok(overview)
    }

    /// What the month is made from.
    pub fn kind(&self) -> laravel::Result<Kind> {
        match self.stored_kind.as_str() {
            "stories" => Ok(Kind::Stories),
            "most_read" => Ok(Kind::MostRead),
            other => Err(laravel::Error::msg(format!("{other} is not a kind of month"))),
        }
    }

    /// The word for a kind in the column that `kind` reads.
    #[must_use]
    pub fn kind_in_column(kind: Kind) -> &'static str {
        match kind {
            Kind::Stories => "stories",
            Kind::MostRead => "most_read",
        }
    }

    /// The story with this lead; 404 when there is none, or none with a page.
    pub async fn story(&self, lead: &str) -> laravel::Result<Story> {
        // Not left to the query: an address can hold a zero byte, which the database refuses with an error.
        if !self.titles.iter().any(|story| story[0] == lead) {
            return Err(laravel::abort(404));
        }
        Story::query().filter(Story::month_id.eq(self.id) & Story::lead.eq(lead)).first_or_fail().await
    }

    /// Every title that is in a story, for the text behind a page.
    #[must_use]
    pub fn background(&self) -> Vec<String> {
        self.titles.iter().flatten().map(|title| readable(title)).collect()
    }
}
