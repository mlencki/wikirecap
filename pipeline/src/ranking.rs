use std::{cmp::Reverse, collections::BTreeMap, ops::RangeInclusive, rc::Rc};

use crate::{clickstream::TitleId, pageviews::Views};

const SUSPECT_VIEWS: u64 = 100_000;
/// In ten-thousandths, like [`Article::desktop_share`].
const USUAL_DESKTOP_SHARE: RangeInclusive<u32> = 501..=8_999;

#[derive(Debug, PartialEq, Eq)]
pub struct Article {
    pub id: TitleId,
    pub views: Views,
}

/// Collects the most read articles of the month and of each day.
///
/// Without the daily lists, an article that was popular for only one day would be missing
/// from that day's ranking.
#[derive(Debug)]
pub struct Ranking {
    days: usize,
    month: Top,
    daily: Vec<Top>,
    suspects: Vec<Rc<Article>>,
}

/// Both lists are ordered by views in the month, highest first.
#[derive(Debug)]
pub struct Selection {
    /// Starts with the monthly top. Articles kept only for one day follow.
    pub kept: Vec<Rc<Article>>,
    pub suspects: Vec<Rc<Article>>,
}

#[derive(Debug)]
struct Top {
    limit: usize,
    /// The first entry is the weakest one. Equal scores are ordered by title id.
    articles: BTreeMap<(u64, Reverse<TitleId>), Rc<Article>>,
}

impl Article {
    /// In ten-thousandths, rounded half up.
    #[must_use]
    pub fn desktop_share(&self) -> u32 {
        let total = self.views.total();
        if total == 0 {
            return 0;
        }
        let share = (self.views.desktop() * 20_000 + total) / (2 * total);
        u32::try_from(share).unwrap_or(10_000)
    }

    /// Popular pages that are opened almost only or almost never on desktop usually owe
    /// it to bots that Wikimedia did not recognize.
    #[must_use]
    pub fn is_suspect(&self) -> bool {
        self.views.total() >= SUSPECT_VIEWS && !USUAL_DESKTOP_SHARE.contains(&self.desktop_share())
    }
}

impl Ranking {
    #[must_use]
    pub fn new(days: usize, top: usize, daily_top: usize) -> Self {
        let daily = (0..days).map(|_| Top::new(daily_top)).collect();
        Self { days, month: Top::new(top), daily, suspects: Vec::new() }
    }

    pub fn offer(&mut self, article: Article) {
        let article = Rc::new(article);
        if article.is_suspect() {
            self.suspects.push(article);
            return;
        }
        self.month.offer(article.views.total(), &article);
        for (top, &views) in self.daily.iter_mut().zip(article.views.daily(self.days)) {
            top.offer(views.into(), &article);
        }
    }

    #[must_use]
    pub fn finish(self) -> Selection {
        let by_views = |article: &Rc<Article>| (Reverse(article.views.total()), article.id);
        let tops = self.daily.into_iter().chain([self.month]);
        let mut kept: Vec<_> = tops.flat_map(|top| top.articles.into_values()).collect();
        kept.sort_by_key(by_views);
        kept.dedup_by_key(|article| article.id);
        let mut suspects = self.suspects;
        suspects.sort_by_key(by_views);
        Selection { kept, suspects }
    }
}

impl Top {
    fn new(limit: usize) -> Self {
        Self { limit, articles: BTreeMap::new() }
    }

    fn offer(&mut self, score: u64, article: &Rc<Article>) {
        if score == 0 {
            return;
        }
        self.articles.insert((score, Reverse(article.id)), Rc::clone(article));
        if self.articles.len() > self.limit {
            self.articles.pop_first();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pageviews::decode_days;

    fn article(id: TitleId, desktop: &str, mobile: &str) -> Article {
        let mut views = Views::default();
        for (list, is_desktop) in [(desktop, true), (mobile, false)] {
            if !list.is_empty() {
                views.add(&decode_days(list.as_bytes(), 3).unwrap(), is_desktop).unwrap();
            }
        }
        Article { id, views }
    }

    fn ids(ranking: Ranking) -> Vec<TitleId> {
        ranking.finish().kept.iter().map(|article| article.id).collect()
    }

    #[test]
    fn rounds_the_desktop_share_half_up() {
        assert_eq!(article(0, "A1", "A2").desktop_share(), 3_333);
        assert_eq!(article(0, "A1", "A7").desktop_share(), 1_250);
        assert_eq!(article(0, "A1", "A19999").desktop_share(), 1, "0.5 rounds up");
        assert_eq!(article(0, "", "").desktop_share(), 0);
    }

    #[test]
    fn only_popular_pages_with_an_extreme_desktop_share_are_suspect() {
        assert!(article(0, "A5000", "A95000").is_suspect());
        assert!(!article(0, "A6000", "A94000").is_suspect());
        assert!(article(0, "A90000", "A10000").is_suspect());
        assert!(!article(0, "A89000", "A11000").is_suspect());
        assert!(!article(0, "A99999", "").is_suspect());
    }

    #[test]
    fn keeps_the_most_read_articles_of_the_month() {
        let mut ranking = Ranking::new(3, 2, 0);
        for (id, views) in [(0, "A5"), (1, "B9"), (2, "C7"), (3, "A1")] {
            ranking.offer(article(id, "", views));
        }
        assert_eq!(ids(ranking), [1, 2]);
    }

    #[test]
    fn also_keeps_the_best_of_each_day_once() {
        let mut ranking = Ranking::new(3, 1, 1);
        for (id, views) in [(0, "A50B50"), (1, "C40"), (2, "A49"), (3, "C39")] {
            ranking.offer(article(id, "", views));
        }
        assert_eq!(ids(ranking), [0, 1], "2 and 3 are second on their days");
    }

    #[test]
    fn ties_go_to_the_title_seen_first() {
        for order in [[0, 1, 2], [2, 1, 0]] {
            let mut ranking = Ranking::new(3, 2, 0);
            for id in order {
                ranking.offer(article(id, "", "A5"));
            }
            assert_eq!(ids(ranking), [0, 1]);
        }
    }

    #[test]
    fn articles_without_views_are_never_kept() {
        let mut ranking = Ranking::new(3, 5, 5);
        ranking.offer(article(0, "", ""));
        assert_eq!(ranking.finish().kept, []);
    }
}
