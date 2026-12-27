//! Measured values of one ROI and their evaluation for one application.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::rows::{BASELINE_ROWS, FIRST_ROW};
use super::{Correction, RowRange, TimeAxis};

const PERCENT: f64 = 100.0;

/// Number of a ROI, counted from 1 in the order of the table columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RoiNumber(pub usize);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoiError {
    #[error("the table ends at row {last_row}")]
    BeyondData { last_row: usize },
    #[error("the value in row {row} is missing or not a number")]
    MissingValue { row: usize },
    #[error("baseline is zero")]
    ZeroBaseline,
}

/// Result of one ROI for one application.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoiResult {
    pub baseline: f64,
    pub peak: f64,
    /// First table row with the peak value; `None` without a response.
    pub peak_row: Option<usize>,
    /// Rise of the peak above the baseline, in percent of the baseline.
    pub amplitude: f64,
    /// Area under the curve from start to end: rise above the baseline in
    /// percent, integrated over time. Values below the baseline count as
    /// negative, so that noise cancels out. `None` without times.
    pub auc: Option<f64>,
    /// Set if the peak was corrected by hand.
    pub correction: Option<Correction>,
}

/// Values of a region of interest, one per table row. Cells without a number
/// stay as `None`, so that the following values keep their row.
#[derive(Debug, Clone, PartialEq)]
pub struct Roi {
    pub number: RoiNumber,
    values: Vec<Option<f64>>,
}

impl Roi {
    /// `values` start at [`FIRST_ROW`].
    pub fn new(number: RoiNumber, values: Vec<Option<f64>>) -> Self {
        Self { number, values }
    }

    /// All existing values with their row.
    pub fn points(&self) -> impl Iterator<Item = (usize, f64)> {
        (FIRST_ROW..)
            .zip(&self.values)
            .filter_map(|(row, value)| value.map(|value| (row, value)))
    }

    pub fn last_row(&self) -> usize {
        self.values.len() + FIRST_ROW - 1
    }

    pub fn evaluate(&self, rows: RowRange, times: &TimeAxis) -> Result<RoiResult, RoiError> {
        if rows.end() > self.last_row() {
            return Err(RoiError::BeyondData {
                last_row: self.last_row(),
            });
        }
        let (peak_row, peak) = self.peak(rows)?;
        let baseline = self.baseline(rows)?;
        if baseline == 0.0 {
            return Err(RoiError::ZeroBaseline);
        }
        let rise = |value: f64| PERCENT * (value - baseline) / baseline;
        let curve = rows
            .peak()
            .filter_map(|row| Some((times.at(row)?, rise(self.value(row).ok()?))));
        Ok(RoiResult {
            baseline,
            peak,
            peak_row: Some(peak_row),
            amplitude: rise(peak),
            auc: area(curve),
            correction: None,
        })
    }

    /// Like [`Self::evaluate`] with a correction by hand. A corrected peak
    /// counts only inside of the application, which may have changed since.
    pub fn evaluate_corrected(
        &self,
        rows: RowRange,
        times: &TimeAxis,
        correction: Option<Correction>,
    ) -> Result<RoiResult, RoiError> {
        let automatic = self.evaluate(rows, times)?;
        let baseline = automatic.baseline;
        Ok(match correction {
            Some(Correction::NoResponse) => RoiResult {
                peak: baseline,
                peak_row: None,
                amplitude: 0.0,
                auc: automatic.auc.map(|_| 0.0),
                correction,
                ..automatic
            },
            Some(Correction::Peak(row)) if rows.peak().contains(&row) => {
                let peak = self.value(row)?;
                RoiResult {
                    peak,
                    peak_row: Some(row),
                    amplitude: PERCENT * (peak - baseline) / baseline,
                    correction,
                    ..automatic
                }
            }
            Some(Correction::Peak(_)) | None => automatic,
        })
    }

    /// First row with the highest value and this value.
    pub fn highest(&self, rows: RangeInclusive<usize>) -> Option<(usize, f64)> {
        rows.filter_map(|row| Some((row, self.value(row).ok()?)))
            .reduce(|highest, next| if next.1 > highest.1 { next } else { highest })
    }

    /// Row and value of the peak. Missing values are skipped, as long as there
    /// is at least one.
    fn peak(&self, rows: RowRange) -> Result<(usize, f64), RoiError> {
        self.highest(rows.peak())
            .ok_or(RoiError::MissingValue { row: rows.start() })
    }

    fn baseline(&self, rows: RowRange) -> Result<f64, RoiError> {
        let mut sum = 0.0;
        for row in rows.baseline() {
            sum += self.value(row)?;
        }
        Ok(sum / BASELINE_ROWS as f64)
    }

    fn value(&self, row: usize) -> Result<f64, RoiError> {
        self.values
            .get(row - FIRST_ROW)
            .copied()
            .flatten()
            .ok_or(RoiError::MissingValue { row })
    }
}

/// Area under points of time and value by the trapezoidal rule; `None` with
/// fewer than two points.
fn area(points: impl Iterator<Item = (f64, f64)>) -> Option<f64> {
    let points: Vec<_> = points.collect();
    if points.len() < 2 {
        return None;
    }
    let trapezoids = points
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0) * (pair[0].1 + pair[1].1) / 2.0);
    Some(trapezoids.sum())
}

#[cfg(test)]
#[path = "../tests/roi.rs"]
mod tests;
