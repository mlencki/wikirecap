use laravel::config::Section;

use super::filled;

/// Fewer characters could be guessed, or are a word left in by mistake.
const SHORTEST: usize = 32;

/// How the monthly run may hand its months over. Without `Debug`, so that the token cannot be printed by mistake.
#[derive(Clone, Section)]
pub struct Import {
    #[env("IMPORT_TOKEN")]
    token: Option<String>,
}

impl Import {
    /// None also for a token that is too short.
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        filled(self.token.as_deref()).filter(|token| token.len() >= SHORTEST)
    }

    #[must_use]
    pub fn is_too_short(&self) -> bool {
        filled(self.token.as_deref()).is_some_and(|token| token.len() < SHORTEST)
    }
}
