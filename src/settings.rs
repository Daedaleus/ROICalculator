//! User settings, stored by the interface in its data directory.

use serde::{Deserialize, Serialize};

use crate::i18n::Language;

/// Increase when the stored format changes, and migrate older versions.
const VERSION: u32 = 1;

/// Percent of the baseline; below, users see no peak.
const DEFAULT_RESPONSE_LIMIT: f64 = 6.0;

/// Fields added later need a default, so that older settings stay readable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    version: u32,
    pub language: Language,
    /// Rises below this many percent of the baseline count as no response.
    #[serde(default = "default_response_limit")]
    pub response_limit: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: Language::default(),
            response_limit: DEFAULT_RESPONSE_LIMIT,
        }
    }
}

fn default_response_limit() -> f64 {
    DEFAULT_RESPONSE_LIMIT
}

#[cfg(test)]
#[path = "tests/settings.rs"]
mod tests;
