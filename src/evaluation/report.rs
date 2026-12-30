//! Evaluation of ROIs for all applications.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    Corrections, Measurement, Reference, ResponseRule, Roi, RoiError, RoiNumber, RoiResult,
    RowRange, Statistics, TimeAxis,
};

/// Number of an application, counted from 1 in the order of the inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ApplicationNumber(pub usize);

/// Application of a substance during the measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Application {
    pub number: ApplicationNumber,
    /// Name given by the user, e.g. the substance; may be empty.
    pub name: String,
    /// What the cells were treated with, e.g. an antagonist; may be empty.
    pub treatment: String,
    pub rows: RowRange,
}

impl Application {
    /// Name in exported files, which do not depend on the interface language.
    pub fn title(&self) -> String {
        match self.name.trim() {
            "" => format!("Application {}", self.number.0),
            name => name.to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EvaluationError {
    #[error("there is no ROI to evaluate")]
    NoRois,
    #[error("application {}, ROI {}: {source}", application.0, roi.0)]
    Roi {
        application: ApplicationNumber,
        roi: RoiNumber,
        source: RoiError,
    },
}

/// Results of one application.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplicationReport {
    pub application: Application,
    pub mean_amplitude: f64,
    /// Mean of the existing areas, see [`RoiResult::auc`].
    pub mean_auc: Option<f64>,
    /// One result per ROI, in the order of [`Report::rois`].
    pub results: Vec<RoiResult>,
    /// Results of the ROIs left out, in the order of [`Report::excluded`]. They
    /// count nowhere; `None` if a ROI cannot be evaluated.
    pub excluded: Vec<Option<RoiResult>>,
}

impl ApplicationReport {
    /// Amplitudes of all ROIs; no response counts as 0.
    pub fn amplitudes(&self) -> Option<Statistics> {
        let amplitudes: Vec<f64> = self.results.iter().map(|r| r.amplitude).collect();
        Statistics::of(&amplitudes)
    }

    /// Seconds from the start row to the peak. Only of ROIs that respond: the
    /// others have no time, not even 0.
    pub fn times_to_peak(&self) -> Option<Statistics> {
        self.of_responding(RoiResult::time_to_peak)
    }

    /// Seconds the peaks last, see [`Self::times_to_peak`].
    pub fn durations(&self) -> Option<Statistics> {
        self.of_responding(RoiResult::duration)
    }

    fn of_responding(&self, value: impl Fn(&RoiResult) -> Option<f64>) -> Option<Statistics> {
        let values: Vec<f64> = self.results.iter().filter_map(value).collect();
        Statistics::of(&values)
    }

    pub fn responding(&self) -> usize {
        self.results.iter().filter(|r| r.responds()).count()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub rois: Vec<RoiNumber>,
    /// ROIs of the measurement that were left out on purpose.
    pub excluded: Vec<RoiNumber>,
    /// When a rise counts as a response.
    pub rule: ResponseRule,
    /// What the applications are compared with; does not change any other
    /// result.
    pub reference: Reference,
    pub applications: Vec<ApplicationReport>,
}

impl Report {
    /// Amplitudes of all ROIs for an application in percent of the first one,
    /// see [`RoiResult::percent_of`].
    pub fn percent_of_first(&self, application: &ApplicationReport) -> Vec<Option<f64>> {
        let first = self.applications.iter().flat_map(|first| &first.results);
        let results = application.results.iter().zip(first);
        results
            .map(|(result, first)| result.percent_of(first))
            .collect()
    }

    /// Results with a peak corrected by hand.
    pub fn corrected(&self) -> impl Iterator<Item = (&Application, RoiNumber, &RoiResult)> {
        self.applications.iter().flat_map(|report| {
            self.rois
                .iter()
                .zip(&report.results)
                .filter(|(_, result)| result.correction.is_some())
                .map(|(roi, result)| (&report.application, *roi, result))
        })
    }
}

/// Evaluates every ROI that is not excluded for every application.
pub fn evaluate(
    measurement: &Measurement,
    excluded: &BTreeSet<RoiNumber>,
    corrections: &Corrections,
    rule: ResponseRule,
    applications: &[Application],
) -> Result<Report, EvaluationError> {
    let rois: Vec<&Roi> = measurement.included(excluded).collect();
    let left_out: Vec<Option<&Roi>> = excluded
        .iter()
        .map(|number| measurement.rois.iter().find(|roi| roi.number == *number))
        .collect();
    if rois.is_empty() {
        return Err(EvaluationError::NoRois);
    }
    Ok(Report {
        rois: rois.iter().map(|roi| roi.number).collect(),
        excluded: excluded.iter().copied().collect(),
        rule,
        reference: Reference::default(),
        applications: applications
            .iter()
            .map(|application| {
                let times = &measurement.times;
                let mut report =
                    evaluate_application(&rois, times, corrections, rule, application)?;
                let results = left_out.iter().map(|roi| {
                    let roi = (*roi)?;
                    let correction = corrections.get(application.number, roi.number);
                    roi.evaluate_with(application.rows, times, rule, correction)
                        .ok()
                });
                report.excluded = results.collect();
                Ok(report)
            })
            .collect::<Result<_, EvaluationError>>()?,
    })
}

fn evaluate_application(
    rois: &[&Roi],
    times: &TimeAxis,
    corrections: &Corrections,
    rule: ResponseRule,
    application: &Application,
) -> Result<ApplicationReport, EvaluationError> {
    let results = rois
        .iter()
        .map(|roi| {
            let correction = corrections.get(application.number, roi.number);
            roi.evaluate_with(application.rows, times, rule, correction)
                .map_err(|source| EvaluationError::Roi {
                    application: application.number,
                    roi: roi.number,
                    source,
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let amplitudes: Vec<f64> = results.iter().map(|result| result.amplitude).collect();
    let areas: Vec<f64> = results.iter().filter_map(|result| result.auc()).collect();
    Ok(ApplicationReport {
        application: application.clone(),
        mean_amplitude: mean(&amplitudes),
        mean_auc: (!areas.is_empty()).then(|| mean(&areas)),
        results,
        excluded: Vec::new(),
    })
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

#[cfg(test)]
#[path = "../tests/report.rs"]
mod tests;
