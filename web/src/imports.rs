//! How a month gets into the database, for the console commands and for the address the monthly run sends to.

use std::fs::File;
use std::path::Path;

use csv::StringRecord;
use flate2::read::GzDecoder;
use laravel::db::{self, Json, Transaction};
use laravel::prelude::*;
use serde::Deserialize;
use wikirecap_shared_types::{Proposal, VERSION};

use crate::models::Month;
use crate::{calendar, languages, stories, years};

/// One line of `{lang}-articles.tsv.gz`: the columns that are used, found by their names in the header.
#[derive(Deserialize)]
pub struct ViewsLine {
    title: String,
    /// Stays text until the database splits it.
    daily: String,
    total: i64,
    from_search: i64,
    from_empty: i64,
    from_internal: i64,
    from_external: i64,
    from_other: i64,
}

/// Eight values per line, and the database takes at most 65,535 in one query.
const BATCH: usize = 1000;

/// Replaces the views of a month in each of these languages, and forgets the kept pages of its year.
pub async fn store_views(month: &str, files: &[(&str, Vec<ViewsLine>)]) -> laravel::Result<()> {
    // One transaction for all languages, so that a failure of the database changes nothing either.
    db::transaction(async |tx| {
        for (lang, lines) in files {
            replace_views(tx, lang, month, lines).await?;
        }
        Ok(())
    })
    .await?;
    years::forget(month).await
}

/// Replaces a month in one language, and forgets the kept pages of its year.
pub async fn store_proposal(proposal: &Proposal, publish: bool) -> laravel::Result<()> {
    db::transaction(async |tx| replace_month(tx, proposal, publish).await).await?;
    years::forget(&proposal.month).await
}

/// Replaces a month and its views in one language together, so that no reader sees one without the other,
/// and a failure leaves the month as it was. Then forgets the kept pages of its year.
pub async fn store_month(proposal: &Proposal, publish: bool, lines: &[ViewsLine]) -> laravel::Result<()> {
    db::transaction(async |tx| {
        replace_month(tx, proposal, publish).await?;
        replace_views(tx, &proposal.lang, &proposal.month, lines).await
    })
    .await?;
    years::forget(&proposal.month).await
}

/// Makes what the pages read again for every stored month, from its document. For migrations.
pub async fn cut_stored_months() -> laravel::Result<()> {
    let mut months =
        db::query!("SELECT id, month FROM months ORDER BY month").select_as::<(i64, String)>().await?;
    // One at a time: all documents together do not fit in the memory of the server.
    for (id, _) in &months {
        db::transaction(async |tx| {
            let row = db::query!(tx, "SELECT proposal FROM months WHERE id = {id}").select_one().await?;
            let Json(proposal): Json<Proposal> = row.or_abort(404)?.try_get("proposal")?;
            store_cut(tx, *id, &proposal).await
        })
        .await?;
    }
    // One month of each year is enough: its whole year is forgotten.
    months.dedup_by_key(|(_, month)| month[..4].to_owned());
    for (_, month) in &months {
        years::forget(month).await?;
    }
    Ok(())
}

/// Why a document must not be stored, if there is a reason.
#[must_use]
pub fn refusal(proposal: &Proposal) -> Option<String> {
    let Proposal { version, month, lang, .. } = proposal;
    if *version != VERSION {
        return Some(format!("version {version} of the document, but the website reads version {VERSION}"));
    }
    if !languages::is_known(lang) {
        return Some(format!("the language {lang} is not in web/src/languages.rs"));
    }
    if !calendar::is_month(month) {
        return Some(format!("{month} is not a month such as 2026-11"));
    }
    // The first member gives a story its name.
    if let Some(index) = proposal.stories.iter().position(|story| story.members.is_empty()) {
        return Some(format!("story {} has no members", index + 1));
    }
    None
}

/// The lines of an articles file, or what is wrong with it.
pub fn read_views(file: &Path, month: &str) -> Result<Vec<ViewsLine>, String> {
    let file = File::open(file).map_err(|error| error.to_string())?;
    // Titles hold quotes of their own, so a quote must not start a quoted field.
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .terminator(csv::Terminator::Any(b'\n')) // a title can hold `\r`
        .quoting(false)
        .from_reader(GzDecoder::new(file));
    let header = reader.headers().map_err(|error| error.to_string())?.clone();
    let expected = calendar::days_in(month).map_err(|error| error.to_string())?;
    let mut lines = Vec::new();
    for (index, line) in reader.byte_records().enumerate() {
        // The header is line 1.
        let number = index + 2;
        // The dumps do not promise valid UTF-8. One damaged title must not make the month unreadable.
        let line: ViewsLine = line
            .and_then(|line| StringRecord::from_byte_record_lossy(line).deserialize(Some(&header)))
            .map_err(|error| format!("line {number}: {error}"))?;
        let days = line.daily.split(';').count();
        if days != expected {
            return Err(format!("line {number}: {days} days, {expected} expected"));
        }
        lines.push(line);
    }
    if lines.is_empty() {
        return Err("no articles in the file".to_string());
    }
    Ok(lines)
}

async fn replace_month(tx: &mut Transaction<'_>, proposal: &Proposal, publish: bool) -> laravel::Result<()> {
    let Proposal { month, lang, .. } = proposal;
    let document = serde_json::to_string(proposal)?;
    let kind = Month::kind_in_column(proposal.kind);
    let now = laravel::now().timestamp();
    // What is cut from the document comes right after, for a new month in place of the empty lists.
    let id = db::query!(
        tx,
        "INSERT INTO months (month, lang, published, kind, proposal, titles, overview, created_at, updated_at)
         VALUES ({month}, {lang}, {publish}, {kind}, {document}::jsonb, '[]', '[]', {now}, {now})
         ON CONFLICT (month, lang) DO UPDATE
         SET published = excluded.published, kind = excluded.kind, proposal = excluded.proposal
         RETURNING id"
    )
    .insert_returning_as::<i64>()
    .await?
    .or_abort(500)?;
    store_cut(tx, id, proposal).await
}

/// Stores what the pages read of a document beside it, so that no page reads a whole document.
async fn store_cut(tx: &mut Transaction<'_>, month_id: i64, proposal: &Proposal) -> laravel::Result<()> {
    let stories = stories::reviewed(proposal);
    let titles: Vec<Vec<&str>> = stories
        .iter()
        .map(|story| story.members.iter().map(|member| member.title.as_str()).collect())
        .collect();
    let overview = Json(stories::overview(&stories));
    let now = laravel::now().timestamp();
    db::query!(
        tx,
        "UPDATE months SET titles = {titles}, overview = {overview}, updated_at = {now} WHERE id = {month_id}"
    )
    .update()
    .await?;
    db::query!(tx, "DELETE FROM stories WHERE month_id = {month_id}").delete().await?;
    for story in &stories {
        if !stories::has_page(proposal.kind, story.members.len()) {
            continue;
        }
        let lead = &story.members[0].title;
        let (members, clicks) = (Json(&story.members), Json(stories::clicks(proposal, story)));
        db::query!(
            tx,
            "INSERT INTO stories (month_id, lead, members, clicks) VALUES ({month_id}, {lead}, {members}, {clicks})"
        )
        .insert()
        .await?;
    }
    Ok(())
}

async fn replace_views(
    tx: &mut Transaction<'_>,
    lang: &str,
    month: &str,
    lines: &[ViewsLine],
) -> laravel::Result<()> {
    db::query!(tx, "DELETE FROM article_views WHERE lang = {lang} AND month = {month}").delete().await?;
    for batch in lines.chunks(BATCH) {
        db::query!(
            tx,
            "INSERT INTO article_views
                (lang, month, title, daily, total, from_search, from_empty, from_internal, from_external, from_other)
             SELECT {lang}, {month}, title, string_to_array(daily, ';')::integer[], total, from_search, from_empty,
                from_internal, from_external, from_other
             FROM (VALUES {...batch(title, daily, total, from_search, from_empty, from_internal, from_external, from_other)})
                AS line (title, daily, total, from_search, from_empty, from_internal, from_external, from_other)"
        )
        .insert()
        .await?;
    }
    Ok(())
}
