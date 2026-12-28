use std::cmp::Reverse;

use anyhow::Result;
use rustc_hash::FxHashMap;

use crate::{
    clickstream::TitleId,
    pageviews::{PageId, Parts, Views},
    ranking::Article,
};

/// Matches views to the articles of the clickstream.
///
/// The clickstream uses one title for the whole month, the pageviews the title at the time
/// of the view. The page id stays the same when an article is renamed.
#[derive(Debug)]
pub struct Join {
    min_views: u64,
    parts: Vec<Part>,
    /// Titles of the parts that are not in the clickstream, by index in `parts`.
    other_titles: Vec<(usize, Box<[u8]>)>,
}

/// What [`Join::finish`] found besides the articles.
#[derive(Debug)]
pub struct Leftovers {
    /// How many times views were moved to another title.
    pub moved: usize,
    pub unmatched: Vec<Unmatched>,
}

/// A page whose title is not in the clickstream.
#[derive(Debug)]
pub struct Unmatched {
    pub title: Box<[u8]>,
    pub page: PageId,
    pub views: Views,
}

/// Views of one page under one title.
#[derive(Debug)]
struct Part {
    /// `None` when the title is not in the clickstream.
    title: Option<TitleId>,
    page: Option<PageId>,
    views: Views,
}

impl Join {
    /// Titles with fewer views are ignored. There are millions of them, and they cannot
    /// get into a ranking.
    #[must_use]
    pub fn new(min_views: u64) -> Self {
        Self { min_views, parts: Vec::new(), other_titles: Vec::new() }
    }

    /// Takes all views of a title, by page id. `id` is `None` when the title is not in the clickstream.
    /// Views without a page id, such as those from the mobile app, are counted for the title's most read page.
    pub fn add(&mut self, title: &[u8], id: Option<TitleId>, parts: Parts) -> Result<()> {
        if parts.values().map(Views::total).sum::<u64>() < self.min_views {
            return Ok(());
        }
        let with_page = parts.iter().filter(|(page, _)| page.is_some());
        let most_read = with_page.max_by_key(|(_, views)| views.total()).and_then(|(page, _)| *page);
        if id.is_none() && most_read.is_none() {
            return Ok(());
        }
        let first = self.parts.len();
        let mut main = Part { title: id, page: most_read, views: Views::default() };
        for (page, views) in parts {
            if page.is_none() || page == most_read || views.total() < self.min_views {
                main.views.merge(&views)?;
            } else {
                self.parts.push(Part { title: id, page, views });
            }
        }
        self.parts.push(main);
        if id.is_none() {
            self.other_titles.extend((first..self.parts.len()).map(|index| (index, title.into())));
        }
        Ok(())
    }

    /// Calls `visit` for every article. `clicks` are the visits to each title of the clickstream.
    pub fn finish(mut self, clicks: &[u64], mut visit: impl FnMut(Article)) -> Result<Leftovers> {
        let moved = self.move_to_current_titles(clicks);
        let mut unmatched = Vec::new();
        for (index, title) in std::mem::take(&mut self.other_titles) {
            let part = &self.parts[index];
            // The others were moved to an article.
            if let (None, Some(page)) = (part.title, part.page) {
                unmatched.push(Unmatched { title, page, views: part.views.clone() });
            }
        }

        self.parts.retain(|part| part.title.is_some());
        self.parts.sort_unstable_by_key(|part| part.title);
        for parts in self.parts.chunk_by(|a, b| a.title == b.title) {
            let Some(id) = parts[0].title else { continue };
            let mut views = Views::default();
            for part in parts {
                views.merge(&part.views)?;
            }
            visit(Article { id, views });
        }
        Ok(Leftovers { moved, unmatched })
    }

    /// Redirects carry the page id of their target as well, but the clickstream leaves most of
    /// those views out. Views are therefore moved only to articles that clearly lack them.
    fn move_to_current_titles(&mut self, clicks: &[u64]) -> usize {
        let current = self.current_titles();
        let mut totals = vec![0; clicks.len()];
        let mut candidates = Vec::new();
        for (index, part) in self.parts.iter().enumerate() {
            if let Some(title) = part.title {
                totals[title as usize] += part.views.total();
            }
            let target = part.page.and_then(|page| current.get(&page)).copied();
            if let Some(target) = target
                && part.title != Some(target)
            {
                candidates.push((part.views.total(), index, target));
            }
        }

        candidates.sort_unstable_by_key(|&(views, index, _)| (Reverse(views), index));
        let mut moved = 0;
        for (views, index, target) in candidates {
            let (before, expected) = (totals[target as usize], clicks[target as usize]);
            let lacks_views = expected * 10 > before * 11;
            if !lacks_views || !is_closer(expected, before + views, before) {
                continue;
            }
            if let Some(old) = self.parts[index].title {
                let (before, expected) = (totals[old as usize], clicks[old as usize]);
                if !is_closer(expected, before - views, before) {
                    continue;
                }
                totals[old as usize] -= views;
            }
            totals[target as usize] += views;
            self.parts[index].title = Some(target);
            moved += 1;
        }
        moved
    }

    /// The title from the clickstream that each page had last. A page can have two of them
    /// when a new article took over the old title.
    fn current_titles(&self) -> FxHashMap<PageId, TitleId> {
        let mut latest: FxHashMap<PageId, &Part> = FxHashMap::default();
        for part in &self.parts {
            let (Some(page), Some(_)) = (part.page, part.title) else {
                continue;
            };
            let best = latest.entry(page).or_insert(part);
            if part.views.from_last_day().gt(best.views.from_last_day()) {
                *best = part;
            }
        }
        latest.into_iter().filter_map(|(page, part)| Some((page, part.title?))).collect()
    }
}

fn is_closer(expected: u64, after: u64, before: u64) -> bool {
    after.abs_diff(expected) < before.abs_diff(expected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pageviews::decode_days;

    const CAT: Option<TitleId> = Some(0);
    const DOG: Option<TitleId> = Some(1);

    fn add(join: &mut Join, title: Option<TitleId>, pages: &[(Option<PageId>, &str)]) {
        join.add(b"Any", title, pages.iter().map(|(page, list)| (*page, views(list))).collect()).unwrap();
    }

    fn views(list: &str) -> Views {
        let mut views = Views::default();
        views.add(&decode_days(list.as_bytes(), 3).unwrap(), false).unwrap();
        views
    }

    /// Clicks are those of the cat and the dog.
    fn totals(join: Join, clicks: [u64; 2]) -> (Vec<(TitleId, u64)>, usize) {
        let mut articles = Vec::new();
        let leftovers =
            join.finish(&clicks, |article| articles.push((article.id, article.views.total()))).unwrap();
        (articles, leftovers.moved)
    }

    #[test]
    fn small_parts_stay_with_their_title() {
        let mut join = Join::new(10);
        add(&mut join, CAT, &[(Some(4), "A50"), (Some(5), "A9")]);
        add(&mut join, DOG, &[(Some(5), "A60")]);
        assert_eq!(totals(join, [59, 60]), (vec![(0, 59), (1, 60)], 0));
    }

    #[test]
    fn ignores_titles_with_few_views() {
        let mut join = Join::new(10);
        add(&mut join, CAT, &[(Some(4), "A9")]);
        add(&mut join, DOG, &[(Some(5), "A5"), (None, "A5")]);
        assert_eq!(totals(join, [9, 10]), (vec![(1, 10)], 0));
    }

    #[test]
    fn drops_pages_that_have_no_title_in_the_clickstream() {
        let mut join = Join::new(1);
        add(&mut join, None, &[(Some(4), "A50")]);
        add(&mut join, None, &[(None, "A50")]);
        assert_eq!(totals(join, [50, 50]), (vec![], 0));
    }

    #[test]
    fn an_article_without_a_page_id_is_matched_by_title() {
        let mut join = Join::new(1);
        add(&mut join, CAT, &[(None, "A50")]);
        assert_eq!(totals(join, [50, 0]), (vec![(0, 50)], 0));
    }

    #[test]
    fn the_title_used_last_wins_in_any_order() {
        let old = || (CAT, vec![(Some(4), "A90C1"), (Some(5), "C20")]);
        let new = || (DOG, vec![(Some(4), "C30")]);
        for titles in [[old(), new()], [new(), old()]] {
            let mut join = Join::new(1);
            for (title, pages) in titles {
                add(&mut join, title, &pages);
            }
            assert_eq!(totals(join, [20, 120]), (vec![(0, 20), (1, 121)], 1));
        }
    }

    #[test]
    fn views_of_redirects_are_not_added() {
        let mut join = Join::new(1);
        add(&mut join, CAT, &[(Some(4), "A50B50")]);
        add(&mut join, None, &[(Some(4), "A20B20")]);
        assert_eq!(totals(join, [101, 0]), (vec![(0, 100)], 0));
    }

    #[test]
    fn adds_only_what_brings_the_views_closer_to_the_clicks() {
        let mut join = Join::new(1);
        add(&mut join, CAT, &[(Some(4), "C10"), (Some(9), "C2")]);
        add(&mut join, None, &[(Some(4), "A90")]);
        add(&mut join, None, &[(Some(9), "A100000")]);
        assert_eq!(totals(join, [100, 0]), (vec![(0, 102)], 1));
    }

    #[test]
    fn views_that_were_moved_are_not_left_over() {
        let mut join = Join::new(1);
        add(&mut join, CAT, &[(Some(4), "C10")]);
        join.add(b"Kitten", None, [(Some(4), views("A90"))].into_iter().collect()).unwrap();
        join.add(b"Dog", None, [(Some(5), views("A50"))].into_iter().collect()).unwrap();
        let leftovers = join.finish(&[100, 0], |_| ()).unwrap();
        let unmatched: Vec<_> = leftovers.unmatched.iter().map(|part| (&*part.title, part.page)).collect();
        assert_eq!(unmatched, [(&b"Dog"[..], 5)]);
    }

    #[test]
    fn an_article_keeps_views_that_match_its_clicks() {
        let mut join = Join::new(1);
        add(&mut join, CAT, &[(Some(4), "A80"), (Some(5), "A20")]);
        add(&mut join, DOG, &[(Some(5), "C50")]);
        assert_eq!(totals(join, [100, 70]), (vec![(0, 100), (1, 50)], 0));
    }
}
