//! Inputs of earlier evaluations, so that a measurement can be continued. They
//! are found by the measured values, not by the name of the file, and contain
//! no measured values themselves.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::evaluation::{Corrections, ExclusionReasons, Fingerprint, Labels, RoiNumber};

/// Increase when the stored format changes, and migrate older versions.
const VERSION: u32 = 1;
/// The oldest ones are dropped, so that the storage stays small.
const MAX_ENTRIES: usize = 500;

/// Name, treatment, start and end of an application as typed.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplicationInput {
    pub name: String,
    /// Missing in evaluations of earlier versions.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub treatment: String,
    pub start: String,
    pub end: String,
}

/// Everything the user entered for one measurement.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedEvaluation {
    pub applications: Vec<ApplicationInput>,
    pub excluded: BTreeSet<RoiNumber>,
    pub corrections: Corrections,
    /// Missing in evaluations of earlier versions.
    #[serde(default, skip_serializing_if = "Labels::is_empty")]
    pub labels: Labels,
    /// Missing in evaluations of earlier versions.
    #[serde(default, skip_serializing_if = "ExclusionReasons::is_empty")]
    pub exclusion_reasons: ExclusionReasons,
    /// Where the measurement was last opened. Missing in evaluations of earlier
    /// versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
}

/// What the list of earlier evaluations shows beside the inputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub file: PathBuf,
    /// Number of ROIs in the file.
    pub rois: usize,
    /// The results were exported and did not change since.
    pub exported: bool,
}

impl SavedEvaluation {
    fn is_empty(&self) -> bool {
        let untouched = ApplicationInput::default();
        self.applications.iter().all(|input| *input == untouched)
            && self.excluded.is_empty()
            && self.corrections.is_empty()
            && self.labels.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedEvaluations {
    version: u32,
    /// Last used at the end.
    entries: Vec<(Fingerprint, SavedEvaluation)>,
}

impl Default for SavedEvaluations {
    fn default() -> Self {
        Self {
            version: VERSION,
            entries: Vec::new(),
        }
    }
}

impl SavedEvaluations {
    pub fn get(&self, measurement: Fingerprint) -> Option<&SavedEvaluation> {
        let mut entries = self.entries.iter();
        let found = entries.find(|(fingerprint, _)| *fingerprint == measurement);
        found.map(|(_, evaluation)| evaluation)
    }

    /// Evaluations whose file is known, the last used first.
    pub fn recent(&self) -> impl Iterator<Item = (&SavedEvaluation, &Source)> {
        let entries = self.entries.iter().rev();
        entries.filter_map(|(_, evaluation)| Some((evaluation, evaluation.source.as_ref()?)))
    }

    /// Replaces the earlier evaluation; an empty one only removes it.
    pub fn store(&mut self, measurement: Fingerprint, evaluation: SavedEvaluation) {
        self.entries
            .retain(|(fingerprint, _)| *fingerprint != measurement);
        if !evaluation.is_empty() {
            self.entries.push((measurement, evaluation));
        }
        let surplus = self.entries.len().saturating_sub(MAX_ENTRIES);
        self.entries.drain(..surplus);
    }
}

#[cfg(test)]
#[path = "tests/saved.rs"]
mod tests;
