use std::path::PathBuf;

use laravel::console::{Console, command};

use crate::imports::{read_views, store_views};
use crate::{calendar, languages};

/// Store the daily views of one extracted month, replacing what was stored for it.
#[command("views:import")]
pub async fn import_views(
    console: &mut Console,
    /// The directory of one month, for example data/extracts/2026-11.
    dir: PathBuf,
    /// Only this language, for example `de`; the others stay as they are.
    #[arg(long)]
    lang: Option<String>,
) -> laravel::Result<u8> {
    let month = dir.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_string();
    if !calendar::is_month(&month) {
        console.error(format!("{}: the name of the directory is not a month such as 2026-11", dir.display()));
        return Ok(1);
    }
    if let Some(lang) = lang.as_ref().filter(|lang| !languages::is_known(lang)) {
        console.error(format!("the language {lang} is not in web/src/languages.rs"));
        return Ok(1);
    }
    // Every file is read before anything is stored, so a damaged one changes nothing.
    let mut files = Vec::new();
    for code in languages::codes() {
        if lang.as_ref().is_some_and(|chosen| chosen != code) {
            continue;
        }
        let file = dir.join(format!("{code}-articles.tsv.gz"));
        if !file.exists() {
            continue;
        }
        match read_views(&file, &month) {
            Ok(lines) => files.push((code, lines)),
            Err(problem) => {
                console.error(format!("{}: {problem}", file.display()));
                return Ok(1);
            }
        }
    }
    if files.is_empty() {
        console.error(format!("{}: no articles file of a language", dir.display()));
        return Ok(1);
    }
    store_views(&month, &files).await?;
    for (lang, lines) in &files {
        console.info(format!("{month} {lang}: views of {} articles stored.", lines.len()));
    }
    Ok(0)
}
