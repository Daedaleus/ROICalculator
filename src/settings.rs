//! User settings, stored by the interface in its data directory.

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

/// Increase when the stored format changes, and migrate older versions.
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    version: u32,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: Language::default(),
        }
    }
}

#[cfg(test)]
#[path = "tests/settings.rs"]
mod tests;
