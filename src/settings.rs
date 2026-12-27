//! User settings, stored by the interface in its data directory.

use serde::{Deserialize, Serialize};

use crate::figure::{ScaleBar, Style};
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
    #[serde(default)]
    pub figure: FigureSettings,
}

/// Look of saved images.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FigureSettings {
    pub axes: bool,
    pub scale_bar: bool,
    /// Also kept while the scale bar is off.
    pub scale: ScaleBar,
}

impl FigureSettings {
    pub fn style(&self) -> Style {
        Style {
            axes: self.axes,
            scale_bar: self.scale_bar.then_some(self.scale),
        }
    }
}

impl Default for FigureSettings {
    fn default() -> Self {
        Self {
            axes: true,
            scale_bar: false,
            scale: ScaleBar {
                minutes: 5.0,
                percent: 20.0,
            },
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: Language::default(),
            response_limit: DEFAULT_RESPONSE_LIMIT,
            figure: FigureSettings::default(),
        }
    }
}

fn default_response_limit() -> f64 {
    DEFAULT_RESPONSE_LIMIT
}

#[cfg(test)]
#[path = "tests/settings.rs"]
mod tests;
