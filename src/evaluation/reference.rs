//! Which response of a cell its others are compared with.

use serde::{Deserialize, Serialize};

use super::{ApplicationNumber, ApplicationReport, Report, RoiResult};

const PERCENT: f64 = 100.0;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reference {
    #[default]
    First,
    Last,
    Application(ApplicationNumber),
    /// The strongest response of each cell, whichever application it is.
    Largest,
}

impl Reference {
    /// Index of the application; `None` if it depends on the cell. An
    /// application that was removed is replaced by the first one.
    pub fn index(self, applications: usize) -> Option<usize> {
        match self {
            Self::First => Some(0),
            Self::Last => Some(applications.saturating_sub(1)),
            Self::Application(number) => {
                let index = number.0.saturating_sub(1);
                Some(if index < applications { index } else { 0 })
            }
            Self::Largest => None,
        }
    }

    /// Word in exported files, which do not depend on the interface language.
    pub fn title(self) -> &'static str {
        match self {
            Self::First => "first application",
            Self::Last => "last application",
            Self::Application(_) => "chosen application",
            Self::Largest => "largest response",
        }
    }
}

impl Report {
    /// Application the results of a cell are compared with. `results` are those
    /// of the cell for all applications. `None` if the cell did not respond to
    /// it: there is nothing to compare with.
    pub fn reference_of<'a>(
        &'a self,
        results: &[Option<&'a RoiResult>],
    ) -> Option<(&'a ApplicationReport, f64)> {
        let index = match self.reference.index(self.applications.len()) {
            Some(index) => index,
            None => (0..results.len())
                .filter(|index| results[*index].is_some())
                // The first one, if several are the same.
                .reduce(|largest, next| {
                    let amplitude = |index: usize| results[index].map(|r| r.amplitude);
                    if amplitude(next) > amplitude(largest) {
                        next
                    } else {
                        largest
                    }
                })?,
        };
        let amplitude = (*results.get(index)?)?.amplitude;
        (amplitude > 0.0).then(|| (&self.applications[index], amplitude))
    }

    /// Reference of every ROI in the order of [`Report::rois`].
    pub fn references(&self) -> Vec<Option<(&ApplicationReport, f64)>> {
        let rois = 0..self.rois.len();
        rois.map(|roi| {
            let results = self.applications.iter().map(|a| a.results.get(roi));
            self.reference_of(&results.collect::<Vec<_>>())
        })
        .collect()
    }

    /// Amplitudes of all ROIs for an application in percent of their reference.
    pub fn percent_of_reference(&self, application: &ApplicationReport) -> Vec<Option<f64>> {
        let results = application.results.iter().zip(self.references());
        results
            .map(|(result, reference)| Some(PERCENT * result.amplitude / reference?.1))
            .collect()
    }
}

#[cfg(test)]
#[path = "../tests/reference.rs"]
mod tests;
