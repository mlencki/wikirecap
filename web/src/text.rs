//! Words the site builds from the data.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::calendar::first_day;
use crate::languages::LANGUAGES;

/// `2026-11` as `November 2026`. Any other text, such as a year, stays as it is.
#[must_use]
pub fn month_name(month: &str) -> String {
    match first_day(month) {
        Ok(day) => day.strftime("%B %Y").to_string(),
        Err(_) => month.to_string(),
    }
}

/// `de` as `German`. A code that is not on the list stays as it is.
#[must_use]
pub fn language_name(lang: &str) -> &str {
    LANGUAGES.iter().find(|language| language.code == lang).map_or(lang, |language| language.name)
}

#[must_use]
pub fn readable(title: &str) -> String {
    title.replace('_', " ")
}

/// What `encodeURIComponent` keeps, so that the server names a page as the links of the pages do.
const KEPT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// A title as a part of an address, written as on Wikipedia: `Cat (film)` as `Cat_(film)`.
#[must_use]
pub fn in_address(title: &str) -> String {
    utf8_percent_encode(&title.replace(' ', "_"), KEPT).to_string()
}

/// `12345` as `12,345`, as the pages write numbers.
#[must_use]
pub fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
