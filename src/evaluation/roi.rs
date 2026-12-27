//! Measured values of one ROI and their evaluation for one application.

use thiserror::Error;

use super::FrameRange;

/// Number of frames before the application that are averaged as baseline.
pub const BASELINE_FRAMES: usize = 40;

/// The peak is searched this many values later than the entered frames. The
/// baseline is not shifted. Both as in the Python predecessor RoiCalc.
const PEAK_OFFSET: usize = 3;

/// The baseline corresponds to this value after normalising.
const NORMALIZED_BASELINE: f64 = 100.0;

/// Number of a ROI, counted from 1 in the order of the table columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoiNumber(pub usize);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoiError {
    #[error("start frame {start} leaves fewer than {BASELINE_FRAMES} frames for the baseline")]
    BaselineTooShort { start: usize },
    #[error("range needs {needed} values, the table has {available}")]
    BeyondData { needed: usize, available: usize },
    #[error("value {index} of the baseline is missing or not a number")]
    MissingValue { index: usize },
    #[error("baseline is zero")]
    ZeroBaseline,
}

/// Result of one ROI for one application.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoiResult {
    pub baseline: f64,
    pub peak: f64,
    /// Always 100, the reference for `normalized_peak` (percent).
    pub normalized_baseline: f64,
    /// Peak in percent of the baseline.
    pub normalized_peak: f64,
    /// Rise of the normalised peak above the baseline, in percentage points.
    pub amplitude: f64,
}

impl RoiResult {
    pub fn new(peak: f64, baseline: f64) -> Result<Self, RoiError> {
        if baseline == 0.0 {
            return Err(RoiError::ZeroBaseline);
        }
        let normalized_peak = peak / baseline * NORMALIZED_BASELINE;
        Ok(Self {
            baseline,
            peak,
            normalized_baseline: NORMALIZED_BASELINE,
            normalized_peak,
            amplitude: normalized_peak - NORMALIZED_BASELINE,
        })
    }
}

/// Values of a region of interest, one per frame. Cells without a number stay
/// as `None`, so that the following values keep their frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Roi {
    values: Vec<Option<f64>>,
}

impl Roi {
    pub fn new(values: Vec<Option<f64>>) -> Self {
        Self { values }
    }

    pub fn evaluate(&self, frames: FrameRange) -> Result<RoiResult, RoiError> {
        RoiResult::new(self.peak(frames)?, self.baseline(frames)?)
    }

    /// Highest value in the range, at least 0. Missing values are skipped.
    fn peak(&self, frames: FrameRange) -> Result<f64, RoiError> {
        let beyond_data = |needed| RoiError::BeyondData {
            needed,
            available: self.values.len(),
        };
        let start = frames.start().saturating_add(PEAK_OFFSET);
        let end = frames.end().saturating_add(PEAK_OFFSET);
        let values = self.values.get(start..end).ok_or(beyond_data(end))?;
        Ok(values.iter().flatten().copied().fold(0.0, f64::max))
    }

    /// Mean of the [`BASELINE_FRAMES`] values before the start frame.
    fn baseline(&self, frames: FrameRange) -> Result<f64, RoiError> {
        let end = frames.start();
        let start = end
            .checked_sub(BASELINE_FRAMES)
            .ok_or(RoiError::BaselineTooShort { start: end })?;
        let mut sum = 0.0;
        for index in start..end {
            sum += self
                .values
                .get(index)
                .copied()
                .flatten()
                .ok_or(RoiError::MissingValue { index })?;
        }
        Ok(sum / BASELINE_FRAMES as f64)
    }
}

#[cfg(test)]
#[path = "../tests/roi.rs"]
mod tests;
