use std::{cmp::Reverse, collections::HashSet, fs::File, path::Path, rc::Rc};

use anyhow::{Context, Result};
use bstr::ByteSlice;
use flate2::{Compression, write::GzEncoder};
use rustc_hash::FxBuildHasher;

use crate::{
    clickstream::{Clickstream, TitleId},
    join::Unmatched,
    pageviews::Views,
    ranking::Article,
};

type Table = csv::Writer<GzEncoder<File>>;

pub fn write_articles(
    path: &Path,
    stream: &Clickstream,
    articles: &[Rc<Article>],
    days: usize,
) -> Result<()> {
    write(path, |table| {
        table.write_record([
            "title",
            "daily",
            "total",
            "desktop_share",
            "from_search",
            "from_empty",
            "from_internal",
            "from_external",
            "from_other",
        ])?;
        for article in articles {
            let entries = stream.entries[article.id as usize].unwrap_or_default();
            table.serialize((
                stream.title(article.id).as_bstr(),
                daily_list(&article.views, days),
                article.views.total(),
                f64::from(article.desktop_share()) / 10_000.0,
                entries.search,
                entries.empty,
                entries.internal,
                entries.external,
                entries.other,
            ))?;
        }
        Ok(())
    })
}

/// Writes the transitions that start or end at one of the `kept` titles.
/// Returns how many there are.
pub fn write_transitions(
    path: &Path,
    stream: &Clickstream,
    kept: &HashSet<TitleId, FxBuildHasher>,
) -> Result<usize> {
    let mut transitions: Vec<_> =
        stream.transitions.iter().filter(|t| kept.contains(&t.prev) || kept.contains(&t.curr)).collect();
    transitions.sort_unstable_by_key(|t| (stream.title(t.prev), stream.title(t.curr), t.kind));

    write(path, |table| {
        table.write_record(["prev", "curr", "type", "n"])?;
        for t in &transitions {
            table.serialize((
                stream.title(t.prev).as_bstr(),
                stream.title(t.curr).as_bstr(),
                t.kind.as_str(),
                t.count,
            ))?;
        }
        Ok(())
    })?;
    Ok(transitions.len())
}

/// Writes titles that were found in only one of the dumps and have at least `limit` views
/// or clicks. With them, a renamed article can be repaired later without a new download.
/// Returns how many there are.
pub fn write_unmatched<'a>(
    path: &Path,
    mut only_views: Vec<Unmatched>,
    only_clicks: impl Iterator<Item = (&'a [u8], u64)>,
    limit: u64,
    days: usize,
) -> Result<usize> {
    only_views.retain(|page| page.views.total() >= limit);
    only_views.sort_by(|a, b| {
        let (a_views, b_views) = (Reverse(a.views.total()), Reverse(b.views.total()));
        (a_views, &a.title, a.page).cmp(&(b_views, &b.title, b.page))
    });
    let mut only_clicks: Vec<_> = only_clicks.filter(|(_, clicks)| *clicks >= limit).collect();
    only_clicks.sort_by_key(|&(title, clicks)| (Reverse(clicks), title));

    write(path, |table| {
        table.write_record(["title", "page_id", "daily", "total", "desktop", "clicks"])?;
        for page in &only_views {
            let views = &page.views;
            let daily = daily_list(views, days);
            table.serialize((page.title.as_bstr(), page.page, daily, views.total(), views.desktop(), 0))?;
        }
        for (title, clicks) in &only_clicks {
            table.serialize((title.as_bstr(), "", "", 0, 0, clicks))?;
        }
        Ok(())
    })?;
    Ok(only_views.len() + only_clicks.len())
}

fn daily_list(views: &Views, days: usize) -> String {
    let daily: Vec<_> = views.daily(days).iter().map(u32::to_string).collect();
    daily.join(";")
}

fn write(path: &Path, add_rows: impl FnOnce(&mut Table) -> csv::Result<()>) -> Result<()> {
    let write = || -> Result<()> {
        let packed = GzEncoder::new(File::create(path)?, Compression::default());
        // Quotes are part of some titles; tabs never are.
        let mut table = csv::WriterBuilder::new()
            .delimiter(b'\t')
            .quote_style(csv::QuoteStyle::Never)
            .from_writer(packed);
        add_rows(&mut table)?;
        let packed = table.into_inner().context("cannot write the last rows")?;
        packed.finish()?.sync_all()?;
        Ok(())
    };
    write().with_context(|| format!("cannot write {}", path.display()))
}
