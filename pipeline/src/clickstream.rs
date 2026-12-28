use std::io::BufRead;

use anyhow::{Context, Result};
use bstr::io::BufReadExt;
use btoi::btou;
use indexmap::IndexSet;
use rustc_hash::FxBuildHasher;

use crate::titles::unescape;

/// Index into [`Clickstream::titles`]. A month of transitions would not fit in memory as text.
pub type TitleId = u32;

/// The column `type` of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RowType {
    /// A click on a link in the previous article.
    Link,
    /// From the previous article, but not through a link, for example by searching.
    Other,
    /// From outside Wikipedia's articles.
    External,
}

#[derive(Debug, PartialEq, Eq)]
struct Row<'a> {
    prev: &'a [u8],
    curr: &'a [u8],
    kind: RowType,
    count: u32,
}

/// Visits to an article that did not come from another article, by source.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Entries {
    pub search: u64,
    pub empty: u64,
    pub internal: u64,
    pub external: u64,
    pub other: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub prev: TitleId,
    pub curr: TitleId,
    pub count: u32,
    pub kind: RowType,
}

#[derive(Debug, Default)]
pub struct Clickstream {
    pub titles: IndexSet<Box<[u8]>, FxBuildHasher>,
    /// By title id. `None` when the title only appears as a starting point.
    pub entries: Vec<Option<Entries>>,
    pub transitions: Vec<Transition>,
    pub rows: u64,
    pub malformed: u64,
}

/// Returns `None` for a malformed line.
fn parse_row(line: &[u8]) -> Option<Row<'_>> {
    let mut columns = line.split(|&byte| byte == b'\t');
    let (prev, curr, kind, count) = (columns.next()?, columns.next()?, columns.next()?, columns.next()?);
    if columns.next().is_some() || prev.is_empty() || curr.is_empty() {
        return None;
    }
    Some(Row { prev, curr, kind: RowType::parse(kind)?, count: btou(count).ok()? })
}

impl RowType {
    fn parse(text: &[u8]) -> Option<Self> {
        [Self::Link, Self::Other, Self::External].into_iter().find(|kind| kind.as_str().as_bytes() == text)
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Other => "other",
            Self::External => "external",
        }
    }
}

impl Entries {
    fn total(&self) -> u64 {
        self.search + self.empty + self.internal + self.external + self.other
    }
}

impl Clickstream {
    pub fn read(mut reader: impl BufRead, main_page: &[u8]) -> Result<Self> {
        let mut stream = Self::default();
        reader
            .for_byte_line(|line| {
                match parse_row(line) {
                    Some(row) => stream.add(&row, main_page),
                    None if line.is_empty() => {}
                    None => stream.malformed += 1,
                }
                Ok(true)
            })
            .context("cannot read the clickstream")?;
        Ok(stream)
    }

    fn add(&mut self, row: &Row, main_page: &[u8]) {
        self.rows += 1;
        if row.curr == main_page {
            return;
        }
        let curr = self.intern(&unescape(row.curr));
        let entries = self.entries[curr as usize].get_or_insert_default();
        match row.kind {
            RowType::External => {
                let count = u64::from(row.count);
                match row.prev {
                    b"other-search" => entries.search += count,
                    b"other-empty" => entries.empty += count,
                    b"other-internal" => entries.internal += count,
                    b"other-external" => entries.external += count,
                    _ => entries.other += count,
                }
            }
            RowType::Link | RowType::Other if row.prev != main_page => {
                let prev = self.intern(&unescape(row.prev));
                self.transitions.push(Transition { prev, curr, count: row.count, kind: row.kind });
            }
            RowType::Link | RowType::Other => {}
        }
    }

    fn intern(&mut self, title: &[u8]) -> TitleId {
        let index = self.titles.get_index_of(title).unwrap_or_else(|| {
            self.entries.push(None);
            self.titles.insert_full(title.into()).0
        });
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a Wikipedia has far fewer than 4 billion titles"
        )]
        let id = index as TitleId;
        id
    }

    /// The visits to each title, by title id. Those from the main page are not known.
    #[must_use]
    pub fn clicks(&self) -> Vec<u64> {
        let from_outside = |entries: &Option<Entries>| entries.as_ref().map_or(0, Entries::total);
        let mut clicks: Vec<u64> = self.entries.iter().map(from_outside).collect();
        for transition in &self.transitions {
            clicks[transition.curr as usize] += u64::from(transition.count);
        }
        clicks
    }

    /// Titles that only appear as a starting point may be deleted or special pages, so they do not count.
    #[must_use]
    pub fn article_count(&self) -> usize {
        self.entries.iter().flatten().count()
    }

    #[must_use]
    pub fn article_id(&self, title: &[u8]) -> Option<TitleId> {
        let index = self.titles.get_index_of(title)?;
        self.entries[index]?;
        TitleId::try_from(index).ok()
    }

    #[must_use]
    pub fn title(&self, id: TitleId) -> &[u8] {
        &self.titles[id as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Clickstream {
        Clickstream::read(text.as_bytes(), b"Main_Page").unwrap()
    }

    fn transitions(stream: &Clickstream) -> Vec<(String, String, u32)> {
        let name = |id| String::from_utf8(stream.title(id).to_vec()).unwrap();
        stream.transitions.iter().map(|t| (name(t.prev), name(t.curr), t.count)).collect()
    }

    #[test]
    fn takes_titles_as_they_are() {
        let row = parse_row(b"\"Quoted\"_Title,_Jr.\tCaf\xc3\xa9_5,56\tlink\t42").unwrap();
        assert_eq!(row.prev, b"\"Quoted\"_Title,_Jr.");
        assert_eq!(row.curr, "Café_5,56".as_bytes());
        assert_eq!((row.kind, row.count), (RowType::Link, 42));
    }

    #[test]
    fn rejects_malformed_rows() {
        for line in [
            "",
            "a\tb\tlink",
            "a\tb\tlink\t1\t2",
            "a\tb\tlink\tx",
            "\tb\tlink\t1",
            "a\t\tlink\t1",
            "a\tb\tnew\t1",
        ] {
            assert_eq!(parse_row(line.as_bytes()), None, "{line:?} was accepted");
        }
    }

    #[test]
    fn counts_malformed_rows_but_ignores_blank_lines() {
        let stream = read("A\tB\tlink\t10\nbroken\n\nA\tC\tlink\tmany\n");
        assert_eq!((stream.rows, stream.malformed), (1, 2));
    }

    #[test]
    fn keeps_links_and_other_moves_as_transitions() {
        let stream = read("A\tB\tlink\t10\nB\tA\tother\t20\nother-search\tA\texternal\t30\n");
        assert_eq!(transitions(&stream), [("A".into(), "B".into(), 10), ("B".into(), "A".into(), 20)]);
    }

    #[test]
    fn adds_up_visits_by_source() {
        let stream = read(
            "other-search\tA\texternal\t1\nother-empty\tA\texternal\t2\nother-internal\tA\texternal\t3\n\
             other-external\tA\texternal\t4\nother-other\tA\texternal\t5\nother-search\tA\texternal\t10\n",
        );
        let id = stream.article_id(b"A").unwrap();
        assert_eq!(
            stream.entries[id as usize],
            Some(Entries { search: 11, empty: 2, internal: 3, external: 4, other: 5 })
        );
    }

    #[test]
    fn adds_up_all_visits_to_a_title() {
        let stream = read("A\tB\tlink\t10\nA\tB\tother\t20\nother-search\tB\texternal\t30\nB\tB\tlink\t40\n");
        let id = stream.article_id(b"B").unwrap();
        assert_eq!(stream.clicks()[id as usize], 100);
        assert_eq!(stream.clicks().iter().sum::<u64>(), 100, "A was only a starting point");
    }

    #[test]
    fn leaves_out_the_main_page() {
        let stream =
            read("A\tMain_Page\tlink\t10\nMain_Page\tB\tlink\t20\nother-search\tMain_Page\texternal\t30\n");
        assert_eq!(stream.transitions, []);
        assert_eq!(stream.article_id(b"Main_Page"), None);
        assert!(stream.article_id(b"B").is_some(), "B was still visited");
        assert_eq!(stream.article_count(), 1);
    }

    #[test]
    fn a_title_that_is_only_a_starting_point_is_not_an_article() {
        let stream = read("A\tB\tlink\t10\n");
        assert_eq!(stream.article_id(b"A"), None);
        assert!(stream.article_id(b"B").is_some());
        assert_eq!(stream.article_id(b"missing"), None);
    }
}
