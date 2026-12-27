//! Mean signal of all evaluated ROIs over the whole recording.

use super::{ApplicationReport, FIRST_ROW, Measurement, Report, Roi, Statistics};

/// Rise above the baseline of the first application in percent (ΔF/F₀), so
/// that bright and dark cells count the same.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    /// Only rows with values, in ascending order.
    pub points: Vec<TracePoint>,
    pub axis: TraceAxis,
    pub spans: Vec<TraceSpan>,
    /// Number of ROIs.
    pub rois: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TracePoint {
    pub row: usize,
    pub position: f64,
    pub mean: f64,
    /// Standard error; needs two ROIs.
    pub error: Option<f64>,
}

/// Meaning of the positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceAxis {
    /// Since the first row.
    Seconds,
    /// Row numbers, if the table has no complete times.
    Rows,
}

/// Application with its name.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceSpan {
    pub name: String,
    pub start: f64,
    pub end: f64,
}

impl Trace {
    /// `report` has to belong to the measurement. `None` without applications.
    pub fn new(measurement: &Measurement, report: &Report) -> Option<Self> {
        let first = report.applications.first()?;
        let rois = normalized_rois(measurement, report, first);
        let last_row = measurement.last_row();
        let start = measurement.times.at(FIRST_ROW);
        let seconds = |row| Some(measurement.times.at(row)? - start?);
        let complete = (FIRST_ROW..=last_row).all(|row| seconds(row).is_some());
        let position = |row: usize| match seconds(row) {
            Some(seconds) if complete => seconds,
            _ => row as f64,
        };

        let mut values = vec![Vec::new(); last_row + 1];
        for (roi, baseline) in &rois {
            for (row, value) in roi.points() {
                values[row].push(100.0 * (value - baseline) / baseline);
            }
        }
        let points = values.iter().enumerate().filter_map(|(row, values)| {
            let statistics = Statistics::of(values)?;
            Some(TracePoint {
                row,
                position: position(row),
                mean: statistics.mean,
                error: statistics.error(),
            })
        });
        let spans = report.applications.iter().map(|report| TraceSpan {
            name: report.application.title(),
            start: position(report.application.rows.start()),
            end: position(report.application.rows.end()),
        });
        Some(Self {
            points: points.collect(),
            axis: if complete {
                TraceAxis::Seconds
            } else {
                TraceAxis::Rows
            },
            spans: spans.collect(),
            rois: rois.len(),
        })
    }
}

/// Evaluated ROIs with their baseline.
fn normalized_rois<'a>(
    measurement: &'a Measurement,
    report: &Report,
    application: &ApplicationReport,
) -> Vec<(&'a Roi, f64)> {
    let results = report.rois.iter().zip(&application.results);
    results
        .filter_map(|(number, result)| {
            let mut rois = measurement.rois.iter();
            let roi = rois.find(|roi| roi.number == *number)?;
            Some((roi, result.baseline))
        })
        .collect()
}

#[cfg(test)]
#[path = "../tests/trace.rs"]
mod tests;
