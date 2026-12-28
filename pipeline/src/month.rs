use std::{fmt, str::FromStr};

use anyhow::{Context, Result, ensure};
use jiff::civil::Date;

/// Stored as the first day of the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month(Date);

impl Month {
    #[must_use]
    pub fn year(self) -> i16 {
        self.0.year()
    }

    #[must_use]
    pub fn days(self) -> usize {
        usize::from(self.0.days_in_month().unsigned_abs())
    }

    /// For example `202611`.
    #[must_use]
    pub fn compact(self) -> String {
        self.0.strftime("%Y%m").to_string()
    }
}

impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.strftime("%Y-%m"))
    }
}

impl FromStr for Month {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        let message = || format!("{text:?} is not a month like 2026-11");
        let month = Self(format!("{text}-01").parse().with_context(message)?);
        ensure!(month.to_string() == text, message());
        Ok(month)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_length_of_each_month() {
        let days = |text: &str| text.parse::<Month>().unwrap().days();
        assert_eq!(days("2026-11"), 30);
        assert_eq!(days("2026-10"), 31);
        assert_eq!(days("2026-02"), 28);
        assert_eq!(days("2024-02"), 29);
    }

    #[test]
    fn formats_like_the_dump_file_names() {
        let month: Month = "2026-01".parse().unwrap();
        assert_eq!(month.to_string(), "2026-01");
        assert_eq!(month.compact(), "202601");
    }

    #[test]
    fn rejects_text_that_is_not_a_month() {
        for text in ["2026", "2026-13", "2026-00", "2026-1", "26-01", "abcd-ef", ""] {
            assert!(text.parse::<Month>().is_err(), "{text:?} was accepted");
        }
    }
}
