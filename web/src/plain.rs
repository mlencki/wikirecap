//! What a page shows, as plain HTML for programs that do not run its scripts, such as most search engines.
//! The scripts remove it when they start; until then it is hidden from those who run them (`app.html`).

use serde::Serialize;

use crate::text::grouped;

#[derive(Serialize)]
pub struct Plain {
    /// The month or the year, where the name of the site leads.
    pub home: String,
    pub heading: String,
    /// The language of the titles.
    pub lang: String,
    /// The months or years before and after, the year, and the way back.
    pub links: Vec<Link>,
    pub lists: Vec<List>,
}

#[derive(Serialize)]
pub struct Link {
    pub text: String,
    pub href: String,
}

#[derive(Serialize)]
pub struct List {
    pub heading: Option<String>,
    pub items: Vec<Item>,
}

#[derive(Serialize)]
pub struct Item {
    pub text: String,
    /// Words of the interface, not a title in the language of the Wikipedia.
    pub is_english: bool,
    /// None for what the page does not link either.
    pub href: Option<String>,
    /// Such as `1,234 views`.
    pub number: String,
    /// The other titles of a story in a month. Only their text and number are shown.
    pub more: Vec<Item>,
}

impl Link {
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Link { text: text.into(), href: href.into() }
    }
}

impl Item {
    pub fn new(text: impl Into<String>, href: Option<String>, count: u64, unit: &str) -> Self {
        let number = format!("{} {unit}", grouped(count));
        Item { text: text.into(), is_english: false, href, number, more: Vec::new() }
    }

    pub fn english(text: impl Into<String>, count: u64, unit: &str) -> Self {
        Item { is_english: true, ..Item::new(text, None, count, unit) }
    }
}
