//! Months and years as the addresses and the data write them: `2026-11` and `2026`.

use jiff::civil::Date;
use laravel::time::ToSpan;

/// Every day of a month such as `2026-02`, in order.
pub fn days(month: &str) -> laravel::Result<impl Iterator<Item = Date>> {
    let first = first_day(month)?;
    Ok(first.series(1.day()).take_while(move |day| day.month() == first.month()))
}

/// How many days a month such as `2026-02` has.
pub fn days_in(month: &str) -> laravel::Result<usize> {
    Ok(days(month)?.count())
}

/// The first day of a month such as `2026-11`: four digits, a dash and a month from 01 to 12.
pub fn first_day(month: &str) -> laravel::Result<Date> {
    let day: Date = format!("{month}-01").parse()?;
    // The parser also reads other ways to write a date.
    if day.strftime("%Y-%m").to_string() != month {
        return Err(laravel::Error::msg("not a month such as 2026-11"));
    }
    Ok(day)
}

#[must_use]
pub fn is_month(text: &str) -> bool {
    first_day(text).is_ok()
}

/// Four digits, as in `/en/2026`.
#[must_use]
pub fn is_year(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit())
}
