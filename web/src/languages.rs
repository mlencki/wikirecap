//! The Wikipedias the site can show. A language is added here; addresses, maps, imports and names follow.
//! A language only appears to visitors once it has a published month.

pub struct Language {
    /// As in `de.wikipedia.org` and in the addresses of this site.
    pub code: &'static str,
    /// In English, the language of the interface: "Most read on German Wikipedia".
    pub name: &'static str,
}

pub const LANGUAGES: [Language; 7] = [
    Language { code: "en", name: "English" },
    Language { code: "pl", name: "Polish" },
    Language { code: "de", name: "German" },
    Language { code: "fr", name: "French" },
    Language { code: "es", name: "Spanish" },
    Language { code: "it", name: "Italian" },
    Language { code: "pt", name: "Portuguese" },
];

/// The language of the interface, whose newest month is the home page.
pub const HOME: &str = "en";

pub fn codes() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|language| language.code)
}

#[must_use]
pub fn is_known(code: &str) -> bool {
    codes().any(|known| known == code)
}
