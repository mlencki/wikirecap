use std::{fs, io::ErrorKind, path::Path};

use anyhow::{Context, Result, anyhow};
use serde::{Serialize, de::DeserializeOwned};

/// Reads an answer saved by [`write`], if there is one.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let text = match fs::read(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        text => text.with_context(|| format!("cannot read {}", path.display()))?,
    };
    parse(&text).map(Some).with_context(|| format!("cannot understand {}", path.display()))
}

/// The library's own message would quote the text, and titles of an unpublished month are private.
pub fn parse<T: DeserializeOwned>(json: &[u8]) -> Result<T> {
    serde_json::from_slice(json)
        .map_err(|error| anyhow!("unexpected JSON in line {}, column {}", error.line(), error.column()))
}

pub fn write<T: Serialize>(path: &Path, answer: &T) -> Result<()> {
    let write = || -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        // An interrupted run must not leave half a file behind.
        let unfinished = path.with_extension("part");
        fs::write(&unfinished, serde_json::to_vec(answer)?)?;
        fs::rename(unfinished, path)?;
        Ok(())
    };
    write().with_context(|| format!("cannot write {}", path.display()))
}
