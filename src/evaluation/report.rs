//! Evaluation of all ROIs for all applications.

use thiserror::Error;

use super::{FrameRange, Roi, RoiError, RoiNumber, RoiResult};

/// Number of an application, counted from 1 in the order of the inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApplicationNumber(pub usize);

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
    pub number: ApplicationNumber,
    pub frames: FrameRange,
    pub mean_amplitude: f64,
    /// One result per ROI, in the order of the ROI numbers.
    pub results: Vec<RoiResult>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub roi_count: usize,
    pub applications: Vec<ApplicationReport>,
}

/// Evaluates every ROI for every application.
pub fn evaluate(rois: &[Roi], applications: &[FrameRange]) -> Result<Report, EvaluationError> {
    if rois.is_empty() {
        return Err(EvaluationError::NoRois);
    }
    let applications = applications
        .iter()
        .enumerate()
        .map(|(index, &frames)| evaluate_application(rois, ApplicationNumber(index + 1), frames))
        .collect::<Result<_, _>>()?;
    Ok(Report {
        roi_count: rois.len(),
        applications,
    })
}

fn evaluate_application(
    rois: &[Roi],
    number: ApplicationNumber,
    frames: FrameRange,
) -> Result<ApplicationReport, EvaluationError> {
    let results = rois
        .iter()
        .enumerate()
        .map(|(index, roi)| {
            roi.evaluate(frames).map_err(|source| EvaluationError::Roi {
                application: number,
                roi: RoiNumber(index + 1),
                source,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let sum: f64 = results.iter().map(|result| result.amplitude).sum();
    Ok(ApplicationReport {
        number,
        frames,
        mean_amplitude: sum / results.len() as f64,
        results,
    })
}

#[cfg(test)]
#[path = "../tests/report.rs"]
mod tests;
