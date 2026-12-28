use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ureq::Agent;

use crate::{
    download::{check, with_retries},
    saved,
};

/// The most titles Wikipedia accepts in one request.
const BATCH: usize = 50;

/// The most parts of one answer. One of 50 times 50 links has five; more mean that it never ends.
const MAX_PARTS: usize = 50;

/// Which of the given articles link to each other.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links {
    titles: BTreeSet<String>,
    links: BTreeSet<(String, String)>,
}

/// Wikipedia's API for one language.
pub struct Wikipedia {
    pub agent: Agent,
    pub url: String,
    /// Wait after every request. Our limit is one request per second.
    pub pause: Duration,
}

#[derive(Deserialize)]
struct Response {
    error: Option<Value>,
    query: Option<Query>,
    /// What to send along to get the rest of a long answer.
    #[serde(rename = "continue", default)]
    next: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Query {
    pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Page {
    title: String,
    #[serde(default)]
    links: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    title: String,
}

impl Links {
    #[must_use]
    pub fn new(titles: BTreeSet<String>, links: BTreeSet<(String, String)>) -> Self {
        Self { titles, links }
    }

    /// Uses the saved file if it covers all the titles. Otherwise fetches and saves them.
    pub fn load_or_fetch(
        path: &Path,
        titles: BTreeSet<String>,
        fetch: impl FnOnce(&BTreeSet<String>) -> Result<BTreeSet<(String, String)>>,
    ) -> Result<Self> {
        if let Some(saved) = saved::read::<Self>(path)?
            && titles.is_subset(&saved.titles)
        {
            return Ok(saved);
        }
        let links = fetch(&titles)?;
        let links = Self { titles, links };
        saved::write(path, &links)?;
        Ok(links)
    }

    /// Whether either article links to the other.
    #[must_use]
    pub fn connect(&self, a: &str, b: &str) -> bool {
        self.links.contains(&(a.to_owned(), b.to_owned()))
            || self.links.contains(&(b.to_owned(), a.to_owned()))
    }
}

impl Wikipedia {
    /// The links as they are today, also those that come from templates.
    pub fn links_between(&self, titles: &BTreeSet<String>) -> Result<BTreeSet<(String, String)>> {
        let titles: Vec<_> = titles.iter().map(|title| title.replace('_', " ")).collect();
        let batches: Vec<_> = titles.chunks(BATCH).map(|batch| batch.join("|")).collect();
        let mut links = BTreeSet::new();
        for from in &batches {
            for to in &batches {
                self.add_links(from, to, &mut links)?;
            }
        }
        Ok(links)
    }

    fn add_links(&self, from: &str, to: &str, links: &mut BTreeSet<(String, String)>) -> Result<()> {
        let mut next = BTreeMap::new();
        for _ in 0..MAX_PARTS {
            let answer = self.request(from, to, &next).and_then(|body| read_answer(&body, links));
            next = answer.with_context(|| format!("cannot use {}", self.url))?;
            if next.is_empty() {
                return Ok(());
            }
        }
        bail!("{} always has one more part of its answer", self.url)
    }

    fn request(&self, from: &str, to: &str, next: &BTreeMap<String, String>) -> Result<Vec<u8>> {
        let mut form = vec![
            ("action", "query"),
            ("format", "json"),
            ("formatversion", "2"),
            ("prop", "links"),
            ("pllimit", "max"),
            ("titles", from),
            ("pltitles", to),
        ];
        form.extend(next.iter().map(|(name, value)| (name.as_str(), value.as_str())));
        // POST, because a hundred titles do not fit in an address.
        let body = with_retries(|| {
            let mut response = check(self.agent.post(&self.url).send_form(form.iter().copied()))?;
            Ok(response.body_mut().read_to_vec()?)
        })?;
        thread::sleep(self.pause);
        Ok(body)
    }
}

/// Adds the links of one part of an answer. Returns what to send along to get the next part, nothing
/// after the last one.
fn read_answer(body: &[u8], links: &mut BTreeSet<(String, String)>) -> Result<BTreeMap<String, String>> {
    let response: Response = saved::parse(body)?;
    if let Some(error) = response.error {
        // Only the code: the rest of the answer can quote titles.
        bail!("the answer is the error {}", error["code"]);
    }
    let query = response.query.context("the answer has no pages")?;
    for page in query.pages {
        let title = page.title.replace(' ', "_");
        links.extend(page.links.iter().map(|link| (title.clone(), link.title.replace(' ', "_"))));
    }
    Ok(response.next)
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn titles(titles: &[&str]) -> BTreeSet<String> {
        titles.iter().map(|&title| title.to_owned()).collect()
    }

    fn cat_to_dog() -> BTreeSet<(String, String)> {
        BTreeSet::from([("Cat".to_owned(), "Dog".to_owned())])
    }

    #[test]
    fn direction_does_not_matter() {
        let links = Links::new(titles(&["Cat", "Dog", "Emu"]), cat_to_dog());
        assert!(links.connect("Cat", "Dog") && links.connect("Dog", "Cat"));
        assert!(!links.connect("Cat", "Emu"));
    }

    #[test]
    fn saved_links_are_not_asked_for_again() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("2026-11/en.json");
        let first = Links::load_or_fetch(&path, titles(&["Cat", "Dog"]), |_| Ok(cat_to_dog())).unwrap();
        let again = Links::load_or_fetch(&path, titles(&["Dog"]), |_| bail!("no requests expected")).unwrap();
        assert_eq!(first, again);
        assert!(again.connect("Cat", "Dog"));
    }

    #[test]
    fn a_new_title_is_asked_for() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("en.json");
        Links::load_or_fetch(&path, titles(&["Cat"]), |_| Ok(BTreeSet::new())).unwrap();
        let links = Links::load_or_fetch(&path, titles(&["Cat", "Dog"]), |_| Ok(cat_to_dog())).unwrap();
        assert!(links.connect("Cat", "Dog"));
    }
}
