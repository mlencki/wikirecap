use std::{cmp::Reverse, collections::BTreeMap};

use anyhow::Result;

use crate::{
    communities::{self, Edge},
    timing,
    top::{Article, Top},
};

/// Weaker connections are ignored. Without this, the first stories had hundreds of articles.
const MIN_WEIGHT: f64 = 0.03;

/// Articles that readers moved between.
#[derive(Debug, Clone)]
pub struct Story<'a> {
    /// The most read article comes first and gives the story its name.
    pub members: Vec<&'a Article>,
    pub daily: Vec<u64>,
    /// How far the best day stands out from a usual one.
    pub strength: u64,
}

/// Returns the stories that stand out most first.
pub fn find(top: &Top) -> Result<Vec<Story<'_>>> {
    let communities = communities::find(&edges(top))?;
    let mut stories: Vec<_> = communities
        .iter()
        .filter(|articles| articles.len() > 1)
        .map(|articles| Story::new(articles.iter().map(|&index| &top.articles[index]).collect()))
        .collect();
    stories.sort_by_key(Story::place);
    Ok(stories)
}

impl<'a> Story<'a> {
    /// `members` must not be empty.
    pub(crate) fn new(mut members: Vec<&'a Article>) -> Self {
        members.sort_by_key(|article| (Reverse(article.total), article.title.as_str()));
        let mut daily = vec![0; members[0].daily.len()];
        for article in &members {
            for (sum, views) in daily.iter_mut().zip(&article.daily) {
                *sum += views;
            }
        }
        let highest = daily.iter().copied().max().unwrap_or(0);
        let strength = highest - median(&daily);
        Self { members, daily, strength }
    }

    #[must_use]
    pub fn lead(&self) -> &'a Article {
        self.members[0]
    }

    /// Stories that stand out most come first.
    pub(crate) fn place(&self) -> (Reverse<u64>, &'a str) {
        (Reverse(self.strength), self.lead().title.as_str())
    }

    #[must_use]
    pub fn views(&self) -> u64 {
        self.daily.iter().sum()
    }
}

/// Clicks in both directions per view of the less read article. Articles read on different days count
/// for down to half as much, so that a few clicks do not chain unrelated topics into one story.
pub(crate) fn edges(top: &Top) -> Vec<Edge> {
    let mut clicks: BTreeMap<(usize, usize), u64> = BTreeMap::new();
    for row in &top.clicks {
        if row.from != row.to {
            *clicks.entry((row.from.min(row.to), row.from.max(row.to))).or_default() += row.count;
        }
    }
    let mut edges = Vec::new();
    for ((a, b), count) in clicks {
        let views = top.articles[a].total.min(top.articles[b].total).max(1);
        #[expect(clippy::cast_precision_loss, reason = "monthly counts are far below 2^52")]
        let weight = count as f64 / views as f64;
        if weight >= MIN_WEIGHT {
            let same_days = timing::correlation(&top.articles[a].daily, &top.articles[b].daily).max(0.0);
            edges.push(Edge { a, b, weight: weight * f64::midpoint(1.0, same_days) });
        }
    }
    edges
}

/// For an even number of days, the mean of the middle two, rounded down.
fn median(daily: &[u64]) -> u64 {
    let mut sorted = daily.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 { sorted[middle] } else { u64::midpoint(sorted[middle - 1], sorted[middle]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::top::Clicks;

    fn article(title: &str, daily: &[u64]) -> Article {
        Article { title: title.into(), daily: daily.to_vec(), total: daily.iter().sum() }
    }

    fn clicks(from: usize, to: usize, count: u64) -> Clicks {
        Clicks { from, to, count }
    }

    /// Adds unrelated stories without any peak. Alone in the network, a story would not be found.
    fn among_others(mut top: Top) -> Top {
        let days = top.articles[0].daily.len();
        for _ in 0..10 {
            let first = top.articles.len();
            top.articles.extend([article("Other", &vec![10; days]), article("Other", &vec![10; days])]);
            top.clicks.push(clicks(first, first + 1, 5));
        }
        top
    }

    fn titles(stories: &[Story]) -> Vec<Vec<String>> {
        stories
            .iter()
            .map(|story| story.members.iter().map(|article| article.title.clone()).collect())
            .collect()
    }

    #[test]
    fn a_story_adds_up_its_articles() {
        let top = among_others(Top {
            articles: vec![article("Cat", &[10, 90, 20, 20]), article("Dog", &[5, 50, 5, 10])],
            clicks: vec![clicks(0, 1, 30)],
        });
        let stories = find(&top).unwrap();
        assert_eq!(titles(&stories)[0], ["Cat", "Dog"]);
        assert_eq!(stories[0].daily, [15, 140, 25, 30]);
        assert_eq!(stories[0].strength, 140 - 27, "the median of 25 and 30 is rounded down");
    }

    #[test]
    fn the_most_read_article_leads_and_ties_go_by_title() {
        let top = among_others(Top {
            articles: vec![article("Dog", &[9, 50]), article("Cat", &[9, 50]), article("Emu", &[9, 70])],
            clicks: vec![clicks(0, 1, 30), clicks(1, 2, 30), clicks(0, 2, 30)],
        });
        assert_eq!(titles(&find(&top).unwrap())[0], ["Emu", "Cat", "Dog"]);
    }

    #[test]
    fn stories_that_stand_out_most_come_first() {
        let top = Top {
            articles: vec![
                article("Steady", &[900, 900, 900]),
                article("Steady_too", &[800, 800, 800]),
                article("Peak", &[10, 500, 10]),
                article("Peak_too", &[10, 100, 10]),
            ],
            clicks: vec![clicks(0, 1, 500), clicks(2, 3, 50)],
        };
        assert_eq!(titles(&find(&top).unwrap()), [["Peak", "Peak_too"], ["Steady", "Steady_too"]]);
    }

    #[test]
    fn a_weight_is_the_clicks_both_ways_per_view_of_the_smaller_article() {
        let top = Top {
            articles: vec![article("Cat", &[10_000]), article("Dog", &[1_000])],
            clicks: vec![clicks(0, 1, 20), clicks(1, 0, 10), clicks(1, 1, 500)],
        };
        assert_eq!(edges(&top), [Edge { a: 0, b: 1, weight: 0.015 }], "one day says nothing about timing");
    }

    #[test]
    fn articles_read_on_different_days_are_connected_half_as_strongly() {
        let top = Top {
            articles: vec![
                article("Cat", &[10, 80, 10]),
                article("Dog", &[20, 160, 20]),
                article("Emu", &[10, 10, 80]),
                article("Steady", &[100, 100, 100]),
            ],
            clicks: vec![clicks(0, 1, 50), clicks(0, 2, 50), clicks(0, 3, 50)],
        };
        let weights: Vec<_> = edges(&top).iter().map(|edge| edge.weight).collect();
        assert!((weights[0] - 0.5).abs() < 1e-9, "{weights:?}");
        assert_eq!(weights[1..], [0.25, 0.25]);
    }

    #[test]
    fn weak_connections_do_not_make_a_story() {
        let top = Top {
            articles: vec![article("Cat", &[10_000]), article("Dog", &[1_000])],
            clicks: vec![clicks(0, 1, 29)],
        };
        assert!(find(&top).unwrap().is_empty());
    }
}
