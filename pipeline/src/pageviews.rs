use std::{
    borrow::Cow,
    io::{self, BufRead},
};

use anyhow::{Context, Result, anyhow};
use bstr::io::BufReadExt;
use btoi::btou;
use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

use crate::{titles::unescape, wiki::Wiki};

const MAX_DAYS: usize = 31;

/// Views on each day of the month. Days that the month does not have stay at 0.
type Daily = [u32; MAX_DAYS];

/// Stays the same when a page is renamed.
pub type PageId = u32;

/// Views by page id. A map, because real dumps list over a million pages under the title `-`.
pub type Parts = IndexMap<Option<PageId>, Views, FxBuildHasher>;

/// All views of a title.
#[derive(Debug)]
pub struct TitleViews {
    pub wiki: Wiki,
    pub title: Vec<u8>,
    /// By page id, with the access methods added up. The mobile app does not report an id.
    pub parts: Parts,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Views {
    daily: Daily,
    desktop: u64,
}

/// Counts the rows of one wiki.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub rows: u64,
    pub malformed: u64,
}

/// One title opened through one access method.
#[derive(Debug, PartialEq, Eq)]
struct Row<'a> {
    title: Cow<'a, [u8]>,
    page_id: Option<PageId>,
    is_desktop: bool,
    daily: Daily,
}

/// Calls `visit` for every title of `wikis`, and returns the counts of each wiki in the same order.
///
/// The rows of a title are expected next to each other. If they are not, the title is
/// visited more than once.
pub fn read(
    mut reader: impl BufRead,
    wikis: &[Wiki],
    days: usize,
    mut visit: impl FnMut(TitleViews) -> Result<()>,
) -> Result<Vec<Stats>> {
    let mut stats = vec![Stats::default(); wikis.len()];
    let mut current: Option<TitleViews> = None;
    let projects: Vec<_> = wikis.iter().map(|wiki| wiki.project()).collect();
    let mut order = ProjectOrder::new(projects.clone());
    reader
        .for_byte_line(|line| {
            let project = line.split(|&byte| byte == b' ').next().unwrap_or_default();
            if order.advance_to(project) {
                return Ok(false);
            }
            let Some(index) = projects.iter().position(|ours| ours == project) else {
                return Ok(true);
            };
            let wiki = wikis[index];
            let Some(row) = parse_row(line, days) else {
                stats[index].malformed += 1;
                return Ok(true);
            };
            stats[index].rows += 1;
            match &mut current {
                Some(views) if views.wiki == wiki && views.title == *row.title => {
                    views.add(&row).map_err(io::Error::other)?;
                }
                _ => {
                    let mut views = TitleViews { wiki, title: row.title.to_vec(), parts: Parts::default() };
                    views.add(&row).map_err(io::Error::other)?;
                    let finished = current.replace(views);
                    if let Some(views) = finished {
                        visit(views).map_err(io::Error::other)?;
                    }
                }
            }
            Ok(true)
        })
        .context("cannot read the pageviews")?;
    if let Some(views) = current {
        visit(views)?;
    }
    Ok(stats)
}

/// Finds the point after which a dump ordered by project has nothing more for us.
/// With en and pl that was 77% of the file of 2026-11, so 23% was skipped. A language after pl in
/// the alphabet, such as sv or vi, moves the point further.
#[derive(Debug)]
struct ProjectOrder {
    ours: Vec<Vec<u8>>,
    previous: Vec<u8>,
    is_broken: bool,
    seen: Vec<bool>,
}

impl ProjectOrder {
    fn new(ours: Vec<Vec<u8>>) -> Self {
        let seen = vec![false; ours.len()];
        Self { ours, previous: Vec::new(), is_broken: false, seen }
    }

    /// Has to be called for every row. Returns whether the rest of the dump has nothing for us.
    fn advance_to(&mut self, project: &[u8]) -> bool {
        if project == self.previous {
            return false;
        }
        self.is_broken |= project < self.previous.as_slice();
        self.previous = project.to_vec();
        for (seen, ours) in self.seen.iter_mut().zip(&self.ours) {
            *seen |= ours == project;
        }
        let is_after_all = self.ours.iter().all(|ours| project > ours.as_slice());
        is_after_all && !self.is_broken && self.seen.iter().all(|&seen| seen)
    }
}

impl TitleViews {
    fn add(&mut self, row: &Row) -> Result<()> {
        self.parts.entry(row.page_id).or_default().add(&row.daily, row.is_desktop)
    }
}

impl Views {
    /// Fails when the views of a day do not fit into 32 bits, which no real page comes near.
    pub fn add(&mut self, daily: &Daily, is_desktop: bool) -> Result<()> {
        for (total, &views) in self.daily.iter_mut().zip(daily) {
            *total = total.checked_add(views).ok_or_else(|| anyhow!("more views in a day than possible"))?;
        }
        if is_desktop {
            self.desktop += daily.iter().copied().map(u64::from).sum::<u64>();
        }
        Ok(())
    }

    pub fn merge(&mut self, other: &Self) -> Result<()> {
        self.add(&other.daily, false)?;
        self.desktop += other.desktop;
        Ok(())
    }

    /// Daily views from the last day to the first.
    pub fn from_last_day(&self) -> impl Iterator<Item = u32> {
        self.daily.iter().rev().copied()
    }

    #[must_use]
    pub fn daily(&self, days: usize) -> &[u32] {
        &self.daily[..days]
    }

    #[must_use]
    pub fn total(&self) -> u64 {
        self.daily.iter().copied().map(u64::from).sum()
    }

    #[must_use]
    pub fn desktop(&self) -> u64 {
        self.desktop
    }
}

/// The columns are project, title, page id, access method, total and days. In rows without a page id
/// it is `null` or left out.
fn parse_row(line: &[u8], days: usize) -> Option<Row<'_>> {
    let columns: Vec<_> = line.split(|&byte| byte == b' ').collect();
    let (title, page_id, access, total, list) = match columns[..] {
        [_, title, b"null", access, total, list] | [_, title, access, total, list] => {
            (title, None, access, total, list)
        }
        [_, title, page_id, access, total, list] => (title, Some(btou(page_id).ok()?), access, total, list),
        _ => return None,
    };
    if title.is_empty() {
        return None;
    }
    let is_desktop = match access {
        b"desktop" => true,
        b"mobile-web" | b"mobile-app" => false,
        _ => return None,
    };
    let daily = decode_days(list, days)?;
    let total: u64 = btou(total).ok()?;
    if daily.iter().copied().map(u64::from).sum::<u64>() != total {
        return None;
    }
    Some(Row { title: unescape(title), page_id, is_desktop, daily })
}

/// Decodes a list such as `A21B16`: 21 views on day 1 and 16 on day 2.
/// Days 27 to 31 are `[ \ ] ^ _`, the characters after `Z`.
pub(crate) fn decode_days(list: &[u8], days: usize) -> Option<Daily> {
    let mut daily: Daily = [0; MAX_DAYS];
    let mut rest = list;
    while let [letter, tail @ ..] = rest {
        let length = tail.iter().take_while(|byte| byte.is_ascii_digit()).count();
        let (digits, next) = tail.split_at(length);
        let day = usize::from(letter.checked_sub(b'A')?);
        let views = daily[..days].get_mut(day)?;
        *views = views.checked_add(btou(digits).ok()?)?;
        rest = next;
    }
    (!list.is_empty()).then_some(daily)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// Wiki, title, daily views and desktop views of every visited page.
    type Pages = Vec<(Wiki, String, Vec<u32>, u64)>;

    fn read_all(text: &str, days: usize) -> (Pages, Vec<Stats>) {
        let mut pages = Vec::new();
        let stats = read(text.as_bytes(), &[wiki("en"), wiki("pl")], days, |page| {
            let title = String::from_utf8(page.title)?;
            let mut views = Views::default();
            for part in page.parts.values() {
                views.merge(part)?;
            }
            pages.push((page.wiki, title, views.daily(days).to_vec(), views.desktop()));
            Ok(())
        })
        .unwrap();
        (pages, stats)
    }

    fn wiki(code: &str) -> Wiki {
        code.parse().unwrap()
    }

    #[test]
    fn parses_rows_with_and_without_a_page_id() {
        for (line, page_id) in [
            ("pl.wikipedia A 123 desktop 3 A1B2", Some(123)),
            ("pl.wikipedia A null desktop 3 A1B2", None),
            ("pl.wikipedia A desktop 3 A1B2", None),
        ] {
            let row = parse_row(line.as_bytes(), 2).unwrap();
            assert_eq!((&*row.title, row.page_id, row.is_desktop), (&b"A"[..], page_id, true));
            assert_eq!(row.daily[..2], [1, 2]);
        }
    }

    #[test]
    fn rejects_malformed_rows() {
        for line in [
            "",
            "pl.wikipedia A 3 A3",
            "pl.wikipedia A 1 desktop x A1",
            "pl.wikipedia A 1 desktop 2 A1",
            "pl.wikipedia A 1 tablet 1 A1",
            "pl.wikipedia A 1 desktop 1 A1 extra",
            "pl.wikipedia  1 desktop 1 A1",
            "pl.wikipedia Big Cat desktop 1 A1",
        ] {
            assert_eq!(parse_row(line.as_bytes(), 31), None, "{line:?} was accepted");
        }
    }

    #[test]
    fn decodes_days_after_z() {
        let daily = decode_days(b"A21Z5[1\\2]3^4_6", 31).unwrap();
        assert_eq!((daily[0], daily[25]), (21, 5));
        assert_eq!(daily[26..], [1, 2, 3, 4, 6]);
    }

    #[test]
    fn rejects_malformed_day_lists() {
        for list in ["", "5", "A", "A1B", "a1", "A1-2", "A1 B2", "`1"] {
            assert_eq!(decode_days(list.as_bytes(), 31), None, "{list:?} was accepted");
        }
    }

    #[test]
    fn rejects_a_day_the_month_does_not_have() {
        assert!(decode_days(b"^1", 30).is_some(), "^ is day 30");
        assert!(decode_days(b"_1", 30).is_none(), "_ is day 31");
        assert!(decode_days(b"]1", 28).is_none());
    }

    #[test]
    fn adds_up_the_access_methods_of_a_title() {
        let (pages, stats) = read_all(
            "en.wikipedia Cat 7 desktop 3 A1B2\n\
             en.wikipedia Cat 7 mobile-web 10 B10\n\
             en.wikipedia Cat null mobile-app 1 C1\n\
             en.wikipedia Dog 8 desktop 4 A4\n",
            3,
        );
        assert_eq!(
            pages,
            [(wiki("en"), "Cat".into(), vec![1, 12, 1], 3), (wiki("en"), "Dog".into(), vec![4, 0, 0], 4)]
        );
        assert_eq!(stats, [Stats { rows: 4, malformed: 0 }, Stats::default()]);
    }

    #[test]
    fn keeps_the_same_title_of_two_wikis_apart() {
        let (pages, _) = read_all("en.wikipedia X 1 desktop 1 A1\npl.wikipedia X 2 desktop 2 A2\n", 1);
        assert_eq!(pages, [(wiki("en"), "X".into(), vec![1], 1), (wiki("pl"), "X".into(), vec![2], 2)]);
    }

    #[test]
    fn stops_after_our_wikis() {
        let (pages, _) = read_all(
            "de.wikipedia X 1 desktop 1 A1\n\
             en.wikipedia X 1 desktop 1 A1\n\
             en.wikipedia.m X 1 desktop 9 A9\n\
             pl.wikipedia X 1 desktop 1 A1\n\
             pt.wikipedia X 1 desktop 1 A1\n\
             pl.wikipedia AFTER 1 desktop 1 A1\n",
            1,
        );
        assert_eq!(pages.len(), 2, "{pages:?}");
    }

    #[test]
    fn reads_to_the_end_when_the_dump_is_not_ordered() {
        let (pages, _) = read_all(
            "zh.wikipedia X 1 desktop 1 A1\n\
             pl.wikipedia X 1 desktop 1 A1\n\
             en.wikipedia X 1 desktop 1 A1\n\
             zu.wikipedia X 1 desktop 1 A1\n\
             pl.wikipedia Y 1 desktop 1 A1\n",
            1,
        );
        assert_eq!(pages.len(), 3, "{pages:?}");
    }

    #[test]
    fn counts_the_rows_of_every_chosen_wiki() {
        let (pages, stats) = read_all(
            "de.wikipedia broken\n\
             en.wikipedia broken\n\
             en.wikipedia X 1 desktop 1 ?\n\
             en.wikipedia Y 1 desktop 1 A1\n\
             pl.wikipedia broken\n\
             pl.wikipedia Y 1 desktop 1 A1\n",
            1,
        );
        assert_eq!(pages.len(), 2);
        assert_eq!(stats, [Stats { rows: 1, malformed: 2 }, Stats { rows: 1, malformed: 1 }]);
    }

    /// Added up without a check, they would become a small wrong number in a release build.
    #[test]
    fn views_of_a_day_that_do_not_fit_are_an_error() {
        let mut views = Views::default();
        views.add(&[u32::MAX; MAX_DAYS], false).unwrap();
        assert!(views.add(&[1; MAX_DAYS], false).is_err());
        assert!(views.clone().merge(&views).is_err());
    }

    proptest! {
        #[test]
        fn day_lists_round_trip(daily in prop::collection::vec(0_u32..10_000_000, 1..=MAX_DAYS)) {
            prop_assume!(daily.iter().any(|&views| views > 0));
            let mut list = Vec::new();
            for (letter, views) in (b'A'..).zip(&daily).filter(|(_, views)| **views > 0) {
                list.push(letter);
                list.extend_from_slice(views.to_string().as_bytes());
            }
            let decoded = decode_days(&list, daily.len()).unwrap();
            prop_assert_eq!(&decoded[..daily.len()], &daily[..]);
        }
    }
}
