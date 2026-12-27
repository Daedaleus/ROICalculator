//! Texts the user enters again and again, to choose them instead. The same
//! spelling matters: statistics take "HC" and "hc" for two groups.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Field the texts belong to. The names are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PresetField {
    /// Name of an application, e.g. the substance.
    Application,
    Treatment,
    Group,
    Sex,
    ExperimentType,
    ExclusionReason,
}

/// Remembered texts of every field, in alphabetical order.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Presets(BTreeMap<PresetField, Vec<String>>);

impl Presets {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn of(&self, field: PresetField) -> &[String] {
        self.0.get(&field).map_or(&[], Vec::as_slice)
    }

    /// Whether the text is new and not empty.
    pub fn can_add(&self, field: PresetField, text: &str) -> bool {
        let text = text.trim();
        !text.is_empty() && !self.of(field).iter().any(|known| known == text)
    }

    pub fn add(&mut self, field: PresetField, text: &str) {
        if self.can_add(field, text) {
            let texts = self.0.entry(field).or_default();
            texts.push(text.trim().to_owned());
            texts.sort_by_key(|text| text.to_lowercase());
        }
    }

    pub fn remove(&mut self, field: PresetField, text: &str) {
        if let Some(texts) = self.0.get_mut(&field) {
            texts.retain(|known| known != text);
            if texts.is_empty() {
                self.0.remove(&field);
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/presets.rs"]
mod tests;
