//! Corrections by hand, where the user judges a peak differently.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ApplicationNumber, RoiNumber};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Correction {
    /// Table row of the right peak.
    Peak(usize),
    /// The ROI does not react: the peak equals the baseline.
    NoResponse,
}

type Entry = (ApplicationNumber, RoiNumber, Correction);

/// At most one correction per application and ROI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Entry>", into = "Vec<Entry>")]
pub struct Corrections(BTreeMap<(ApplicationNumber, RoiNumber), Correction>);

impl Corrections {
    pub fn get(&self, application: ApplicationNumber, roi: RoiNumber) -> Option<Correction> {
        self.0.get(&(application, roi)).copied()
    }

    /// `None` returns to the automatic result.
    pub fn set(
        &mut self,
        application: ApplicationNumber,
        roi: RoiNumber,
        correction: Option<Correction>,
    ) {
        match correction {
            Some(correction) => self.0.insert((application, roi), correction),
            None => self.0.remove(&(application, roi)),
        };
    }

    /// Drops corrections of applications after `last`.
    pub fn truncate(&mut self, last: ApplicationNumber) {
        self.0.retain(|(application, _), _| *application <= last);
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<Vec<Entry>> for Corrections {
    fn from(entries: Vec<Entry>) -> Self {
        let entries = entries.into_iter();
        Self(entries.map(|(a, roi, c)| ((a, roi), c)).collect())
    }
}

impl From<Corrections> for Vec<Entry> {
    fn from(corrections: Corrections) -> Self {
        let entries = corrections.0.into_iter();
        entries.map(|((a, roi), c)| (a, roi, c)).collect()
    }
}

#[cfg(test)]
#[path = "../tests/correction.rs"]
mod tests;
