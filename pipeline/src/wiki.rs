use std::{fmt, str::FromStr};

use anyhow::{Error, anyhow};

/// A Wikipedia that the pipeline can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wiki {
    code: &'static str,
    /// With underscores, as in the dumps. Checked against each Wikipedia's API (`meta=siteinfo`) on 2026-12-21.
    main_page: &'static str,
}

impl Wiki {
    /// Every Wikipedia in the Latin alphabet that has a clickstream.
    pub const ALL: [Self; 23] = [
        Self { code: "az", main_page: "Ana_səhifə" },
        Self { code: "ca", main_page: "Portada" },
        Self { code: "cs", main_page: "Hlavní_strana" },
        Self { code: "da", main_page: "Forside" },
        Self { code: "de", main_page: "Wikipedia:Hauptseite" },
        Self { code: "en", main_page: "Main_Page" },
        Self { code: "es", main_page: "Wikipedia:Portada" },
        Self { code: "fi", main_page: "Wikipedia:Etusivu" },
        Self { code: "fr", main_page: "Wikipédia:Accueil_principal" },
        Self { code: "hr", main_page: "Glavna_stranica" },
        Self { code: "hu", main_page: "Kezdőlap" },
        Self { code: "id", main_page: "Halaman_Utama" },
        Self { code: "it", main_page: "Pagina_principale" },
        Self { code: "ms", main_page: "Laman_Utama" },
        Self { code: "nl", main_page: "Hoofdpagina" },
        Self { code: "no", main_page: "Forside" },
        Self { code: "pl", main_page: "Wikipedia:Strona_główna" },
        Self { code: "pt", main_page: "Wikipédia:Página_principal" },
        Self { code: "ro", main_page: "Pagina_principală" },
        Self { code: "sk", main_page: "Hlavná_stránka" },
        Self { code: "sv", main_page: "Portal:Huvudsida" },
        Self { code: "tr", main_page: "Anasayfa" },
        Self { code: "vi", main_page: "Trang_Chính" },
    ];

    #[must_use]
    pub fn code(self) -> &'static str {
        self.code
    }

    /// The name used in the pageviews dump.
    #[must_use]
    pub fn project(self) -> Vec<u8> {
        format!("{}.wikipedia", self.code).into_bytes()
    }

    /// Not an article, so it is left out everywhere.
    #[must_use]
    pub fn main_page(self) -> &'static [u8] {
        self.main_page.as_bytes()
    }
}

impl FromStr for Wiki {
    type Err = Error;

    fn from_str(code: &str) -> Result<Self, Error> {
        let known = Self::ALL.iter().find(|wiki| wiki.code == code);
        known.copied().ok_or_else(|| {
            let codes: Vec<_> = Self::ALL.iter().map(|wiki| wiki.code).collect();
            anyhow!("unknown language {code}; known are {}", codes.join(", "))
        })
    }
}

impl fmt::Display for Wiki {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_language_by_its_code() {
        let wiki: Wiki = "es".parse().unwrap();
        assert_eq!((wiki.code(), wiki.project()), ("es", b"es.wikipedia".to_vec()));
        assert_eq!(wiki.main_page(), "Wikipedia:Portada".as_bytes());
    }

    #[test]
    fn refuses_an_unknown_code() {
        let error = "xx".parse::<Wiki>().unwrap_err().to_string();
        assert!(error.contains("unknown language xx") && error.contains("az, ca, cs"), "{error}");
    }

    #[test]
    fn every_code_is_listed_once() {
        for wiki in Wiki::ALL {
            assert_eq!(Wiki::ALL.iter().filter(|other| other.code == wiki.code).count(), 1, "{wiki}");
        }
    }

    #[test]
    fn main_pages_are_written_as_in_the_dumps() {
        for wiki in Wiki::ALL {
            assert!(!wiki.main_page.contains(' '), "{wiki}");
        }
    }
}
