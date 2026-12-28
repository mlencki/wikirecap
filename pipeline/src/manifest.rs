use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::Path,
};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::{download::RemoteFile, month::Month};

/// Describes a finished extract and where it came from.
#[derive(Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub month: String,
    pub days: usize,
    pub settings: Settings,
    pub pageviews_rows: u64,
    pub pageviews_malformed: u64,
    pub wikis: BTreeMap<String, WikiSummary>,
    pub sources: Vec<RemoteFile>,
}

/// Extracts are comparable only when these are the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// Version of the rules and the file layout.
    pub format: u32,
    pub top: usize,
    pub daily_top: usize,
    /// Missing in manifests of format 2.
    #[serde(default)]
    pub min_views: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WikiSummary {
    pub clickstream_rows: u64,
    pub clickstream_malformed: u64,
    pub articles: usize,
    pub transitions: usize,
    pub kept_articles: usize,
    pub suspects: usize,
    /// How many times views were moved from an old title to the current one.
    pub moved_views: usize,
    /// Popular titles found in only one of the dumps.
    pub unmatched: usize,
    pub kept_transitions: usize,
    /// Views of the last article in the monthly top: the most that any article left
    /// out of the extract can have.
    pub lowest_top_views: u64,
    pub empty_days: Vec<usize>,
}

impl Manifest {
    /// `dir` is the extract of `month`.
    pub fn load_month(dir: &Path, month: Month) -> Result<Self> {
        let manifest = Self::load(&dir.join("manifest.json"))?;
        ensure!(manifest.month == month.to_string(), "the extract is of {}, not of {month}", manifest.month);
        Ok(manifest)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        serde_json::from_slice(&text).with_context(|| format!("cannot understand {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let text = serde_json::to_string_pretty(self)? + "\n";
        // Synced, because this file marks the month as finished, also after a power cut.
        let write = || {
            let mut file = File::create(path)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()
        };
        write().with_context(|| format!("cannot write {}", path.display()))
    }
}

/// A few damaged rows are harmless. More than 0.1% of all rows means that the format is different.
pub(crate) fn too_many_malformed(rows: u64, malformed: u64) -> bool {
    malformed * 1000 > rows + malformed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_row_in_a_thousand_may_be_malformed() {
        assert!(!too_many_malformed(1000, 0));
        assert!(!too_many_malformed(999, 1));
        assert!(too_many_malformed(998, 1));
    }
}
