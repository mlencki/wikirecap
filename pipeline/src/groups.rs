use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(crate) use wikirecap_shared_types::corrections::STORIES;
use wikirecap_shared_types::corrections::merge;

use crate::{links::Links, stories::Story, timing, top::Top};

/// Stories are compared only by their most read articles.
const MEMBERS: usize = 6;

/// Related stories can peak a few days apart.
const MAX_SHIFT: usize = 2;

const MIN_TIMING: f64 = 0.8;
const MIN_CLICKS: f64 = 0.0009;
const MIN_TEXT_LINKS: f64 = 0.08;

/// How closely two stories are related. Each signal alone also finds unrelated stories.
#[derive(Debug, Clone, Copy)]
pub struct Signals {
    /// How similarly their views rise and fall.
    pub timing: f64,
    /// Clicks between them that involve a lead, per view of the less read story.
    pub clicks: f64,
    /// Share of article pairs where one links to the other.
    pub text_links: f64,
}

impl Signals {
    #[must_use]
    pub fn related(&self) -> bool {
        self.timing >= MIN_TIMING && self.clicks >= MIN_CLICKS && self.text_links >= MIN_TEXT_LINKS
    }
}

/// The articles whose links [`find`] needs.
#[must_use]
pub fn titles(stories: &[Story]) -> BTreeSet<String> {
    stories.iter().take(STORIES).flat_map(compared).map(str::to_owned).collect()
}

/// Groups of related stories, given by their positions. Stories without a group are left out.
#[must_use]
pub fn find(top: &Top, stories: &[Story], links: &Links) -> Vec<Vec<usize>> {
    // Every story starts in its own group, named after its position.
    let mut group_of: Vec<_> = (0..stories.len().min(STORIES)).collect();
    for (a, b, signals) in compare(top, stories, links) {
        if signals.related() {
            merge(&mut group_of, a, b);
        }
    }
    collect(&group_of)
}

/// Turns the name of every story's group into lists of stories. Stories alone in a group are left out.
pub(crate) fn collect(group_of: &[usize]) -> Vec<Vec<usize>> {
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (story, &group) in group_of.iter().enumerate() {
        groups.entry(group).or_default().push(story);
    }
    let mut groups: Vec<_> = groups.into_values().filter(|group| group.len() > 1).collect();
    groups.sort_unstable();
    groups
}

/// The signals of every pair of the strongest stories.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "monthly counts are far below 2^52")]
pub fn compare(top: &Top, stories: &[Story], links: &Links) -> Vec<(usize, usize, Signals)> {
    let stories = &stories[..stories.len().min(STORIES)];
    let clicks = clicks_between(top, stories);
    let mut pairs = Vec::new();
    for (a, first) in stories.iter().enumerate() {
        for (b, second) in stories.iter().enumerate().skip(a + 1) {
            let views = first.views().min(second.views()).max(1);
            let clicks = clicks.get(&(a, b)).copied().unwrap_or(0);
            let signals = Signals {
                timing: timing::shifted_correlation(&first.daily, &second.daily, MAX_SHIFT),
                clicks: clicks as f64 / views as f64,
                text_links: linked_share(first, second, links),
            };
            pairs.push((a, b, signals));
        }
    }
    pairs
}

fn compared<'a>(story: &Story<'a>) -> impl Iterator<Item = &'a str> {
    story.members.iter().take(MEMBERS).map(|article| article.title.as_str())
}

/// Clicks in both directions from or to the lead of either story. Clicks between other members are often
/// between general articles, such as countries, and say nothing about the stories.
/// The story with the lower position comes first in the key.
fn clicks_between(top: &Top, stories: &[Story]) -> HashMap<(usize, usize), u64> {
    let mut story_of = HashMap::new();
    for (index, story) in stories.iter().enumerate() {
        story_of.extend(compared(story).map(|title| (title, index)));
    }
    let story_at = |article: usize| story_of.get(top.articles[article].title.as_str()).copied();
    let is_lead = |story: usize, article: usize| stories[story].lead().title == top.articles[article].title;
    let mut clicks = HashMap::new();
    for row in &top.clicks {
        if let (Some(a), Some(b)) = (story_at(row.from), story_at(row.to))
            && a != b
            && (is_lead(a, row.from) || is_lead(b, row.to))
        {
            *clicks.entry((a.min(b), a.max(b))).or_default() += row.count;
        }
    }
    clicks
}

#[expect(clippy::cast_precision_loss, reason = "there are only a few pairs")]
fn linked_share(first: &Story, second: &Story, links: &Links) -> f64 {
    let (mut pairs, mut linked) = (0, 0);
    for a in compared(first) {
        for b in compared(second) {
            pairs += 1;
            linked += usize::from(links.connect(a, b));
        }
    }
    linked as f64 / f64::from(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::top::{Article, Clicks};

    /// Every story has two articles: `Cat` and `Cat_2`, `Dog` and `Dog_2`, and so on.
    fn top(stories: &[(&str, [u64; 4])], clicks: &[(usize, usize, u64)]) -> Top {
        let article = |title: String, daily: [u64; 4]| Article {
            title,
            daily: daily.to_vec(),
            total: daily.iter().sum(),
        };
        let articles = stories
            .iter()
            .flat_map(|&(name, daily)| [article(name.to_owned(), daily), article(format!("{name}_2"), daily)])
            .collect();
        let clicks =
            clicks.iter().map(|&(from, to, count)| Clicks { from: from * 2, to: to * 2, count }).collect();
        Top { articles, clicks }
    }

    fn stories(top: &Top) -> Vec<Story<'_>> {
        top.articles.chunks(2).map(|pair| Story::new(pair.iter().collect())).collect()
    }

    fn links(pairs: &[(&str, &str)]) -> Links {
        let pairs = pairs.iter().map(|&(a, b)| (a.to_owned(), b.to_owned()));
        Links::new(BTreeSet::new(), pairs.collect())
    }

    const PEAK: [u64; 4] = [100, 700, 100, 100];
    const OTHER_PEAK: [u64; 4] = [700, 500, 300, 100];

    #[test]
    fn joins_stories_when_all_three_signals_agree() {
        let top = top(&[("Cat", PEAK), ("Dog", PEAK)], &[(0, 1, 1), (1, 0, 1)]);
        let links = links(&[("Dog", "Cat_2")]);
        let stories = stories(&top);
        let signals = compare(&top, &stories, &links);
        assert_eq!(signals.len(), 1);
        let (a, b, signals) = signals[0];
        assert_eq!((a, b), (0, 1));
        assert!((signals.timing - 1.0).abs() < 1e-9);
        assert!((signals.clicks - 0.001).abs() < 1e-9, "2 clicks, 2000 views");
        assert!((signals.text_links - 0.25).abs() < 1e-9, "1 of 4 pairs");
        assert_eq!(find(&top, &stories, &links), [[0, 1]]);
    }

    #[test]
    fn one_missing_signal_keeps_stories_apart() {
        let linked = links(&[("Cat", "Dog")]);
        let same_days = top(&[("Cat", PEAK), ("Dog", PEAK)], &[(0, 1, 2)]);
        assert_eq!(find(&same_days, &stories(&same_days), &links(&[])), Vec::<Vec<usize>>::new());

        let no_clicks = top(&[("Cat", PEAK), ("Dog", PEAK)], &[(0, 1, 1)]);
        assert_eq!(find(&no_clicks, &stories(&no_clicks), &linked), Vec::<Vec<usize>>::new());

        let other_days = top(&[("Cat", [1, 1, 1, 9]), ("Dog", [9, 5, 5, 1])], &[(0, 1, 20)]);
        assert_eq!(find(&other_days, &stories(&other_days), &linked), Vec::<Vec<usize>>::new());
    }

    #[test]
    fn clicks_between_side_articles_do_not_count() {
        let mut top = top(&[("Cat", PEAK), ("Dog", PEAK)], &[]);
        // `Cat_2` and `Dog_2`, then `Cat` and `Dog_2`.
        top.clicks = vec![Clicks { from: 1, to: 3, count: 500 }, Clicks { from: 0, to: 3, count: 4 }];
        let signals = compare(&top, &stories(&top), &links(&[]));
        assert!((signals[0].2.clicks - 0.002).abs() < 1e-9, "{signals:?}");
    }

    #[test]
    fn only_the_six_most_read_articles_of_a_story_are_compared() {
        let names = ["Cat", "Dog", "Emu", "Fox", "Gnu"].map(|name| (name, PEAK));
        // From `Emu_2` and `Fox`, the sixth and the seventh article of the first story, to `Gnu`.
        let mut top = top(&names, &[]);
        top.clicks = vec![Clicks { from: 5, to: 8, count: 2 }, Clicks { from: 6, to: 8, count: 500 }];
        let stories = [&top.articles[..8], &top.articles[8..]].map(|part| Story::new(part.iter().collect()));
        let signals = compare(&top, &stories, &links(&[("Emu_2", "Gnu"), ("Fox", "Gnu")]));
        assert!((signals[0].2.clicks - 0.001).abs() < 1e-9, "2 clicks, 2000 views: {signals:?}");
        assert!((signals[0].2.text_links - 1.0 / 12.0).abs() < 1e-9, "1 of 6 times 2 pairs: {signals:?}");
    }

    #[test]
    fn a_group_can_be_a_chain() {
        let top =
            top(&[("Cat", PEAK), ("Emu", OTHER_PEAK), ("Dog", PEAK), ("Fox", PEAK)], &[(0, 2, 9), (3, 2, 9)]);
        let links = links(&[("Cat", "Dog"), ("Dog", "Fox")]);
        assert_eq!(find(&top, &stories(&top), &links), [[0, 2, 3]]);
    }

    #[test]
    fn only_the_most_read_articles_of_the_strongest_stories_need_links() {
        let names: Vec<_> = (0..40).map(|index| format!("S{index:02}")).collect();
        let list: Vec<_> = names.iter().map(|name| (name.as_str(), PEAK)).collect();
        let top = top(&list, &[]);
        let titles = titles(&stories(&top));
        assert_eq!(titles.len(), 60);
        assert!(titles.contains("S29_2") && !titles.contains("S30"));
    }
}
