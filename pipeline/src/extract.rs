use std::{
    collections::BTreeMap,
    fs::{self, File},
    num::NonZero,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Context, Result, bail, ensure};
use bstr::ByteSlice;
use ureq::Agent;

use crate::{
    clickstream::Clickstream,
    decompress,
    download::{self, RemoteFile},
    join::Join,
    manifest::{Manifest, Settings, WikiSummary, too_many_malformed},
    month::Month,
    pageviews::{self, TitleViews},
    ranking::Ranking,
    tables,
    wiki::Wiki,
};

/// Increase after changing the rules or the files, so that old extracts are not mixed with new ones.
const FORMAT: u32 = 4;

const MAX_FAILURES_IN_A_ROW: usize = 3;

#[derive(Debug, Clone)]
pub struct Options {
    pub base_url: String,
    pub out: PathBuf,
    /// How many of the month's most read articles to keep, per language.
    pub top: NonZero<usize>,
    /// How many of each day's most read articles to keep as well, per language.
    pub daily_top: usize,
    /// Titles with fewer views in the month are ignored, to save memory.
    pub min_views: u64,
    pub connections: usize,
    pub chunk_size: usize,
    pub contact: Option<String>,
    pub languages: Vec<Wiki>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A new extract, or languages added to one.
    Created,
    AlreadyDone,
    /// None of the chosen languages has a clickstream for the month.
    Skipped,
}

struct Sources {
    clickstreams: Vec<(Wiki, RemoteFile)>,
    pageviews: RemoteFile,
}

struct WikiData {
    wiki: Wiki,
    stream: Clickstream,
    join: Join,
    /// By title id.
    seen: Vec<bool>,
}

/// Extracts the months one by one and returns those that failed. Gives up after a few
/// failures in a row, when the cause is probably the connection or the server.
pub fn extract_months(months: &[Month], options: &Options) -> Result<Vec<Month>> {
    fs::create_dir_all(&options.out).with_context(|| format!("cannot create {}", options.out.display()))?;
    let lock = options.out.join(".lock");
    let lock = File::create(&lock).with_context(|| format!("cannot create {}", lock.display()))?;
    lock.try_lock().context("another extraction is running")?;

    let mut failed = Vec::new();
    let mut failures_in_a_row = 0;
    for (index, &month) in months.iter().enumerate() {
        eprintln!("{month}: month {} of {}", index + 1, months.len());
        let outcome = extract_month(month, options);
        failures_in_a_row = if outcome.is_err() { failures_in_a_row + 1 } else { 0 };
        match outcome {
            Ok(Outcome::Created) => {}
            Ok(Outcome::AlreadyDone) => eprintln!("{month}: already done"),
            Ok(Outcome::Skipped) => eprintln!("{month}: skipped, no chosen language has a clickstream"),
            Err(error) => {
                eprintln!("{month}: ERROR {error:#}");
                failed.push(month);
            }
        }
        if failures_in_a_row == MAX_FAILURES_IN_A_ROW {
            eprintln!("ERROR {failures_in_a_row} months failed in a row, giving up");
            failed.extend(&months[index + 1..]);
            break;
        }
    }
    Ok(failed)
}

/// One month holds one directory for all its languages. A language is added to it by a later run
/// without touching the files of the others. The extract, or the added language, appears only when
/// it is complete.
pub fn extract_month(month: Month, options: &Options) -> Result<Outcome> {
    let target = options.out.join(month.to_string());
    let finished = if target.exists() {
        let manifest = Manifest::load(&target.join("manifest.json"))?;
        ensure!(
            manifest.settings == options.settings(),
            "{} was made with different settings; delete it to extract the month again",
            target.display()
        );
        Some(manifest)
    } else {
        None
    };
    let is_done =
        |wiki: &Wiki| finished.as_ref().is_some_and(|manifest| manifest.wikis.contains_key(wiki.code()));
    // A language given twice is fetched once.
    let mut missing: Vec<Wiki> = Vec::new();
    for wiki in &options.languages {
        if !is_done(wiki) && !missing.contains(wiki) {
            missing.push(*wiki);
        }
    }
    if missing.is_empty() {
        return Ok(Outcome::AlreadyDone);
    }

    let agent = download::agent(options.contact.as_deref());
    let Some(sources) = Sources::find(&agent, month, &options.base_url, &missing)? else {
        return Ok(Outcome::Skipped);
    };
    let unfinished = options.out.join(format!(".unfinished-{month}"));
    if unfinished.exists() {
        fs::remove_dir_all(&unfinished).with_context(|| format!("cannot delete {}", unfinished.display()))?;
    }
    fs::create_dir_all(&unfinished).with_context(|| format!("cannot create {}", unfinished.display()))?;
    let manifest = write_extract(month, options, &agent, sources, &unfinished)?;
    match finished {
        None => {
            manifest.save(&unfinished.join("manifest.json"))?;
            fs::rename(&unfinished, &target)
                .with_context(|| format!("cannot create {}", target.display()))?;
        }
        Some(finished) => add_languages(&unfinished, &target, finished, manifest)?,
    }
    Ok(Outcome::Created)
}

/// Moves the files of new languages into a finished month, then lists them in its manifest.
/// If this is interrupted, the moved files are not in the manifest yet, so the next run
/// extracts those languages again and replaces them.
fn add_languages(unfinished: &Path, target: &Path, mut finished: Manifest, added: Manifest) -> Result<()> {
    let cannot_read = || format!("cannot read {}", unfinished.display());
    for entry in fs::read_dir(unfinished).with_context(cannot_read)? {
        let entry = entry.with_context(cannot_read)?;
        let to = target.join(entry.file_name());
        fs::rename(entry.path(), &to).with_context(|| format!("cannot create {}", to.display()))?;
    }
    finished.wikis.extend(added.wikis);
    finished.pageviews_rows += added.pageviews_rows;
    finished.pageviews_malformed += added.pageviews_malformed;
    for file in added.sources {
        if !finished.sources.contains(&file) {
            finished.sources.push(file);
        }
    }
    // Replaced in one step, so that the manifest is always complete.
    let manifest = target.join("manifest.json");
    let next = target.join(".manifest.json.next");
    finished.save(&next)?;
    fs::rename(&next, &manifest).with_context(|| format!("cannot replace {}", manifest.display()))?;
    fs::remove_dir(unfinished).with_context(|| format!("cannot delete {}", unfinished.display()))
}

/// Writes the files of the languages in `sources` to `dir`, and returns their manifest without saving it.
fn write_extract(
    month: Month,
    options: &Options,
    agent: &Agent,
    sources: Sources,
    dir: &Path,
) -> Result<Manifest> {
    let open = |file: &RemoteFile| file.open(agent, options.connections, options.chunk_size);

    // Only destinations in the clickstream are known to be articles, so it has to come first.
    let mut wikis = Vec::new();
    for (wiki, file) in &sources.clickstreams {
        let started = Instant::now();
        let cannot_use = || format!("cannot use {}", file.url);
        let stream =
            Clickstream::read(decompress::gzip(open(file)), wiki.main_page()).with_context(cannot_use)?;
        ensure_valid(*wiki, stream.rows, stream.malformed).with_context(cannot_use)?;
        report(month, file, started);
        wikis.push(WikiData {
            wiki: *wiki,
            seen: vec![false; stream.titles.len()],
            join: Join::new(options.min_views),
            stream,
        });
    }

    let started = Instant::now();
    let file = &sources.pageviews;
    let languages: Vec<Wiki> = wikis.iter().map(|data| data.wiki).collect();
    let cannot_use = || format!("cannot use {}", file.url);
    let stats = pageviews::read(decompress::bzip2(open(file))?, &languages, month.days(), |views| {
        let data = wikis.iter_mut().find(|data| data.wiki == views.wiki);
        data.map_or(Ok(()), |data| data.add(views))
    })
    .with_context(cannot_use)?;
    for (wiki, stats) in languages.iter().zip(&stats) {
        ensure_valid(*wiki, stats.rows, stats.malformed).with_context(cannot_use)?;
    }
    report(month, file, started);

    let mut summaries = BTreeMap::new();
    for data in wikis {
        summaries.insert(data.wiki.code().to_owned(), data.write(dir, month, options)?);
    }
    let manifest = Manifest {
        month: month.to_string(),
        days: month.days(),
        settings: options.settings(),
        pageviews_rows: stats.iter().map(|stats| stats.rows).sum(),
        pageviews_malformed: stats.iter().map(|stats| stats.malformed).sum(),
        wikis: summaries,
        sources: sources.clickstreams.into_iter().map(|(_, file)| file).chain([sources.pageviews]).collect(),
    };
    Ok(manifest)
}

impl Options {
    fn settings(&self) -> Settings {
        Settings { format: FORMAT, top: self.top.get(), daily_top: self.daily_top, min_views: self.min_views }
    }
}

impl Sources {
    /// Leaves out languages without a clickstream in this month: 16 Wikipedias have one only
    /// since 2024-08. `None` if no language has one, but the month is published.
    fn find(agent: &Agent, month: Month, base_url: &str, wikis: &[Wiki]) -> Result<Option<Self>> {
        let mut clickstreams = Vec::new();
        let mut first_missing = None;
        for &wiki in wikis {
            let name = format!("clickstream-{}wiki-{month}.tsv.gz", wiki.code());
            if let Some(file) =
                RemoteFile::find_if_exists(agent, &format!("{base_url}/clickstream/{month}/{name}"))?
            {
                clickstreams.push((wiki, file));
            } else {
                eprintln!("{month}: {wiki} has no clickstream, skipped");
                first_missing.get_or_insert(name);
            }
        }
        let name = format!("pageviews-{}-user.bz2", month.compact());
        let directory = format!("{base_url}/pageview_complete/monthly/{}/{month}", month.year());
        let Some(pageviews) = RemoteFile::find_if_exists(agent, &format!("{directory}/{name}"))? else {
            let missing =
                first_missing.map_or(name.clone(), |clickstream| format!("{clickstream} and {name}"));
            bail!("{month} is not published yet: the server answered 404 for {missing}");
        };
        Ok(if clickstreams.is_empty() { None } else { Some(Self { clickstreams, pageviews }) })
    }
}

impl WikiData {
    fn add(&mut self, views: TitleViews) -> Result<()> {
        let id = self.stream.article_id(&views.title);
        if let Some(id) = id {
            let seen = &mut self.seen[id as usize];
            ensure!(!*seen, "{} is listed twice", views.title.as_bstr());
            *seen = true;
        }
        self.join.add(&views.title, id, views.parts)
    }

    fn write(self, dir: &Path, month: Month, options: &Options) -> Result<WikiSummary> {
        let Self { wiki, stream, join, .. } = self;
        let (code, days) = (wiki.code(), month.days());
        let mut ranking = Ranking::new(days, options.top.get(), options.daily_top);
        let clicks = stream.clicks();
        let mut without_views = vec![true; clicks.len()];
        let leftovers = join.finish(&clicks, |article| {
            without_views[article.id as usize] = false;
            ranking.offer(article);
        })?;
        let selection = ranking.finish();
        let (kept, suspects) = (&selection.kept, &selection.suspects);
        ensure!(!kept.is_empty(), "no views found for any {code} article");

        tables::write_articles(&dir.join(format!("{code}-articles.tsv.gz")), &stream, kept, days)?;
        tables::write_articles(&dir.join(format!("{code}-suspects.tsv.gz")), &stream, suspects, days)?;
        let ids = kept.iter().chain(suspects).map(|article| article.id).collect();
        let kept_transitions =
            tables::write_transitions(&dir.join(format!("{code}-transitions.tsv.gz")), &stream, &ids)?;

        let titles = stream.titles.iter().zip(clicks).zip(without_views);
        let only_clicks = titles
            .filter(|(_, without_views)| *without_views)
            .map(|((title, clicks), _)| (title.as_ref(), clicks));
        let lowest_top_views = kept.get(options.top.get() - 1).map_or(0, |article| article.views.total());
        let unmatched = tables::write_unmatched(
            &dir.join(format!("{code}-unmatched.tsv.gz")),
            leftovers.unmatched,
            only_clicks,
            (lowest_top_views / 10).max(1),
            days,
        )?;

        let is_empty = |day: &usize| kept.iter().all(|article| article.views.daily(days)[day - 1] == 0);
        let empty_days: Vec<_> = (1..=days).filter(is_empty).collect();
        if !empty_days.is_empty() {
            eprintln!("{month}: WARNING no {code} views on days {empty_days:?}");
        }
        Ok(WikiSummary {
            clickstream_rows: stream.rows,
            clickstream_malformed: stream.malformed,
            articles: stream.article_count(),
            transitions: stream.transitions.len(),
            kept_articles: kept.len(),
            suspects: suspects.len(),
            moved_views: leftovers.moved,
            unmatched,
            kept_transitions,
            lowest_top_views,
            empty_days,
        })
    }
}

/// Checked for each language, so that a small one is not hidden by a large one.
fn ensure_valid(wiki: Wiki, rows: u64, malformed: u64) -> Result<()> {
    ensure!(rows > 0, "the file has no valid rows of {wiki}");
    let is_valid = !too_many_malformed(rows, malformed);
    ensure!(is_valid, "{malformed} of {} rows of {wiki} are malformed", rows + malformed);
    Ok(())
}

fn report(month: Month, file: &RemoteFile, started: Instant) {
    let name = file.url.rsplit('/').next().unwrap_or_default();
    let seconds = started.elapsed().as_secs();
    eprintln!("{month}: read {name}, {} MB in {seconds} s", file.bytes / 1_000_000);
}
