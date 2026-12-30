//! User settings, stored by the interface in its data directory.

use serde::{Deserialize, Serialize};

use crate::evaluation::ResponseRule;
use crate::figure::{ScaleBar, Style};
use crate::i18n::Language;
use crate::presets::Presets;

/// Increase when the stored format changes, and migrate older versions.
const VERSION: u32 = 2;

/// Percent of the baseline; below, users see no peak.
const DEFAULT_RESPONSE_LIMIT: f64 = 5.0;
/// Default until version 1 of the settings, which stored it even if unchanged.
const FORMER_RESPONSE_LIMIT: f64 = 6.0;

/// Multiple of the noise, chosen with decisions by hand of users: up to 5, noise
/// still counts as a response, higher ones miss more weak responses.
const DEFAULT_NOISE_FACTOR: f64 = 5.5;

/// Fields added later need a default, so that older settings stay readable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    version: u32,
    pub language: Language,
    /// Rises below this many percent of the baseline count as no response.
    #[serde(default = "default_response_limit")]
    pub response_limit: f64,
    /// For new measurements, see [`ResponseRule::noise_factor`].
    #[serde(default = "default_noise_factor")]
    pub noise_factor: f64,
    #[serde(default)]
    pub figure: FigureSettings,
    #[serde(default)]
    pub appearance: Appearance,
    /// Own texts to choose from.
    #[serde(default, skip_serializing_if = "Presets::is_empty")]
    pub presets: Presets,
}

/// Light or dark interface.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Appearance {
    /// Like the operating system.
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

impl Settings {
    pub fn rule(&self) -> ResponseRule {
        ResponseRule {
            limit: self.response_limit,
            noise_factor: self.noise_factor,
        }
    }

    pub fn set_rule(&mut self, rule: ResponseRule) {
        self.response_limit = rule.limit;
        self.noise_factor = rule.noise_factor;
    }

    /// Brings settings of earlier versions up to date; call it after reading.
    pub fn migrated(mut self) -> Self {
        if self.version < 2 && self.response_limit == FORMER_RESPONSE_LIMIT {
            self.response_limit = DEFAULT_RESPONSE_LIMIT;
        }
        self.version = self.version.max(VERSION);
        self
    }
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
            noise_factor: DEFAULT_NOISE_FACTOR,
            figure: FigureSettings::default(),
            appearance: Appearance::default(),
            presets: Presets::default(),
        }
    }
}

fn default_response_limit() -> f64 {
    DEFAULT_RESPONSE_LIMIT
}

fn default_noise_factor() -> f64 {
    DEFAULT_NOISE_FACTOR
}

#[cfg(test)]
#[path = "tests/settings.rs"]
mod tests;
