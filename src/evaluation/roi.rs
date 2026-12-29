//! Measured values of one ROI and their evaluation for one application.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::area::{PeakArea, Sample, peak_area};
use super::rows::{BASELINE_ROWS, FIRST_ROW};
use super::{Correction, RowRange, TimeAxis};

const PERCENT: f64 = 100.0;
/// Rows averaged to decide whether a ROI reacts: noise is only one row long, a
/// reaction several.
const RESPONSE_ROWS: usize = 3;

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
    /// See [`Self::time_to_peak`]; also set if the peak is no response.
    seconds_to_peak: Option<f64>,
    /// Area of the peak. `None` without times or without a response.
    pub area: Option<PeakArea>,
    /// Set if the peak was corrected by hand.
    pub correction: Option<Correction>,
}

impl RoiResult {
    /// Area under the curve in percent of the baseline times seconds, so that
    /// bright and dark cells are comparable, like the amplitude. 0 without a
    /// response, `None` without times.
    pub fn auc(&self) -> Option<f64> {
        match self.peak_row {
            Some(_) => self.area.map(|area| PERCENT * area.area / self.baseline),
            None => Some(0.0),
        }
    }

    /// Seconds from the start row to the peak. `None` without times or without a
    /// response.
    pub fn time_to_peak(&self) -> Option<f64> {
        self.seconds_to_peak.filter(|_| self.responds())
    }

    /// Seconds from the rise of the peak until its return: the range of the
    /// area. `None` without times or without a response, and for a peak that
    /// hardly stands out from the noise: its limits are not known.
    pub fn duration(&self) -> Option<f64> {
        let area = self.area.filter(|_| self.responds());
        area.map(|area| area.duration()).filter(|time| *time > 0.0)
    }

    /// Amplitude in percent of that for the first application. `None` if the ROI
    /// did not respond to it: there is nothing to compare with.
    pub fn percent_of(&self, first: &Self) -> Option<f64> {
        percent_of_first(self.amplitude, first.amplitude)
    }

    pub fn responds(&self) -> bool {
        self.amplitude > 0.0
    }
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
        Ok(RoiResult {
            baseline,
            peak,
            peak_row: Some(peak_row),
            amplitude: rise(peak),
            seconds_to_peak: time_between(times, rows.start(), peak_row),
            area: self.area(rows, times, peak_row),
            correction: None,
        })
    }

    /// Like [`Self::evaluate`], but without a peak if the ROI rises by less than
    /// `limit` percent. A correction by hand comes first; a corrected peak
    /// counts only inside of the application, which may have changed since.
    pub fn evaluate_with(
        &self,
        rows: RowRange,
        times: &TimeAxis,
        limit: f64,
        correction: Option<Correction>,
    ) -> Result<RoiResult, RoiError> {
        let automatic = self.evaluate(rows, times)?;
        let baseline = automatic.baseline;
        let no_response = |correction| RoiResult {
            baseline,
            peak: baseline,
            peak_row: None,
            amplitude: 0.0,
            seconds_to_peak: None,
            area: None,
            correction,
        };
        Ok(match correction {
            Some(Correction::NoResponse) => no_response(correction),
            Some(Correction::Peak(row)) if rows.peak().contains(&row) => {
                let peak = self.value(row)?;
                RoiResult {
                    peak,
                    peak_row: Some(row),
                    amplitude: PERCENT * (peak - baseline) / baseline,
                    correction,
                    seconds_to_peak: time_between(times, rows.start(), row),
                    area: self.area(rows, times, row),
                    ..automatic
                }
            }
            _ if self.highest_rise(rows, baseline) < limit => no_response(None),
            _ => automatic,
        })
    }

    /// Highest rise of neighbouring rows together, in percent of the baseline.
    fn highest_rise(&self, rows: RowRange, baseline: f64) -> f64 {
        let values: Vec<f64> = rows.peak().filter_map(|r| self.value(r).ok()).collect();
        let means = values
            .windows(RESPONSE_ROWS.min(values.len()).max(1))
            .map(|near| near.iter().sum::<f64>() / near.len() as f64);
        let highest = means.fold(f64::NEG_INFINITY, f64::max);
        PERCENT * (highest - baseline) / baseline
    }

    fn area(&self, rows: RowRange, times: &TimeAxis, peak_row: usize) -> Option<PeakArea> {
        let samples: Vec<Sample> = self
            .points()
            .filter_map(|(row, value)| {
                let time = times.at(row)?;
                Some(Sample { row, time, value })
            })
            .collect();
        let first_from = |row| samples.partition_point(|sample| sample.row < row);
        let peak = first_from(peak_row);
        samples.get(peak).filter(|sample| sample.row == peak_row)?;
        let quiet = first_from(*rows.baseline().start())..first_from(rows.start());
        peak_area(&samples, quiet, peak)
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

/// See [`RoiResult::percent_of`].
pub fn percent_of_first(amplitude: f64, first: f64) -> Option<f64> {
    (first > 0.0).then_some(100.0 * amplitude / first)
}

/// Seconds between two rows, if both have a time.
fn time_between(times: &TimeAxis, start: usize, end: usize) -> Option<f64> {
    Some(times.at(end)? - times.at(start)?)
}

#[cfg(test)]
#[path = "../tests/roi.rs"]
mod tests;
