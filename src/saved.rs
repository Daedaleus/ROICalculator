//! Inputs of earlier evaluations, so that a measurement can be continued. They
//! are found by the measured values, not by the name of the file. They contain the
//! amplitudes, to compare measurements, but not the measured signal.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::evaluation::{
    Corrections, ExclusionReasons, Fingerprint, Labels, Reference, Report, RoiNumber,
};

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
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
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
    /// See [`crate::evaluation::ResponseRule`]. Missing in evaluations up to
    /// version 0.7.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_factor: Option<f64>,
    /// Missing in evaluations up to version 0.7.
    #[serde(default, skip_serializing_if = "is_default")]
    pub reference: Reference,
    /// Where the measurement was last opened. Missing in evaluations of earlier
    /// versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// Missing in evaluations up to version 0.5 and in incomplete ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<SavedResults>,
    /// Left out when all measurements are compared.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_compared: bool,
}

/// Results of all ROIs that were not left out.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedResults {
    pub response_limit: f64,
    /// Missing in results up to version 0.7: their noise did not count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise_factor: Option<f64>,
    /// In percent, for each application.
    pub amplitudes: Vec<Vec<f64>>,
}

impl SavedResults {
    pub fn new(report: &Report) -> Self {
        // More digits would only make the stored file larger.
        let round = |value: f64| (100.0 * value).round() / 100.0;
        let applications = report.applications.iter();
        Self {
            response_limit: report.rule.limit,
            noise_factor: Some(report.rule.noise_factor),
            amplitudes: applications
                .map(|a| a.results.iter().map(|r| round(r.amplitude)).collect())
                .collect(),
        }
    }
}

fn is_default(reference: &Reference) -> bool {
    *reference == Reference::default()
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

    /// Everything that can be compared once it has results, the last used first.
    pub fn all(&self) -> impl Iterator<Item = (Fingerprint, &SavedEvaluation)> {
        let entries = self.entries.iter().rev();
        entries.map(|(fingerprint, evaluation)| (*fingerprint, evaluation))
    }

    /// Whether the measurement takes part when all are compared.
    pub fn set_compared(&mut self, measurement: Fingerprint, compared: bool) {
        let mut entries = self.entries.iter_mut();
        if let Some((_, evaluation)) = entries.find(|(entry, _)| *entry == measurement) {
            evaluation.not_compared = !compared;
        }
    }

    /// Whether all measurements take part when they are compared.
    pub fn set_all_compared(&mut self, compared: bool) {
        for (_, evaluation) in &mut self.entries {
            evaluation.not_compared = !compared;
        }
    }

    /// Takes the measurement out of the list. Its results are lost, its
    /// measured values are not touched.
    pub fn forget(&mut self, measurement: Fingerprint) {
        self.entries
            .retain(|(fingerprint, _)| *fingerprint != measurement);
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
