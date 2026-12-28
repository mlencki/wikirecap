//! The fonts a page needs before it can draw its first title.

use std::collections::HashMap;

use serde::Deserialize;

/// The pages lay out nothing before these are here: both fonts, with a Polish letter (`useMeasure` in `screen.ts`).
/// Without a hint the browser finds them only after the scripts have run.
const FIRST: [&str; 4] = [
    "node_modules/@fontsource-variable/inter-tight/files/inter-tight-latin-wght-normal.woff2",
    "node_modules/@fontsource-variable/inter-tight/files/inter-tight-latin-ext-wght-normal.woff2",
    "node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2",
    "node_modules/@fontsource-variable/source-serif-4/files/source-serif-4-latin-ext-wght-normal.woff2",
];

#[derive(Deserialize)]
struct Built {
    file: String,
}

/// Addresses of those fonts in the build, whose names carry a hash. None when the build is not there.
#[must_use]
pub fn first(manifest: &str) -> Vec<String> {
    let Ok(built) = serde_json::from_str::<HashMap<String, Built>>(manifest) else { return Vec::new() };
    FIRST.iter().filter_map(|source| built.get(*source)).map(|font| format!("/build/{}", font.file)).collect()
}

/// Read once when the server starts: a font's name changes only when the font itself does.
#[must_use]
pub fn built(manifest: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(manifest).map_or_default(|manifest| first(&manifest))
}
