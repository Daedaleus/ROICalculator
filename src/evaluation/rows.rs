//! Row range of an application.

use std::ops::RangeInclusive;

use thiserror::Error;

/// First table row with values; row 1 holds the headings.
pub const FIRST_ROW: usize = 2;

/// Number of rows before the application that are averaged as baseline.
pub const BASELINE_ROWS: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RowRangeError {
    #[error("start row is not a whole number: {0:?}")]
    InvalidStart(String),
    #[error("end row is not a whole number: {0:?}")]
    InvalidEnd(String),
    #[error("end row {end} is before start row {start}")]
    EndBeforeStart { start: usize, end: usize },
    #[error("start row {start} leaves fewer than {BASELINE_ROWS} rows for the baseline")]
    BaselineTooShort { start: usize },
}

/// Table rows of an application, including both `start` and `end`. There are
/// always enough rows for the baseline before the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowRange {
    start: usize,
    end: usize,
}

impl RowRange {
    /// Smallest possible start row.
    pub const MIN_START: usize = FIRST_ROW + BASELINE_ROWS;

    pub fn new(start: usize, end: usize) -> Result<Self, RowRangeError> {
        if start < Self::MIN_START {
            Err(RowRangeError::BaselineTooShort { start })
        } else if end < start {
            Err(RowRangeError::EndBeforeStart { start, end })
        } else {
            Ok(Self { start, end })
        }
    }

    /// Reads the range from two text inputs.
    pub fn parse(start: &str, end: &str) -> Result<Self, RowRangeError> {
        let start_row = start
            .trim()
            .parse()
            .map_err(|_| RowRangeError::InvalidStart(start.to_owned()))?;
        let end_row = end
            .trim()
            .parse()
            .map_err(|_| RowRangeError::InvalidEnd(end.to_owned()))?;
        Self::new(start_row, end_row)
    }

    pub fn start(self) -> usize {
        self.start
    }

    pub fn end(self) -> usize {
        self.end
    }

    /// Range between two rows in any order, as far as baseline and table allow;
    /// `None` if the table is too short.
    pub fn between(a: usize, b: usize, last_row: usize) -> Option<Self> {
        let inside = |row: usize| row.min(last_row).max(Self::MIN_START);
        let rows = Self {
            start: inside(a.min(b)),
            end: inside(a.max(b)),
        };
        (rows.end <= last_row).then_some(rows)
    }

    /// Moves the start as far as baseline and end allow.
    pub fn with_start(self, start: usize) -> Self {
        Self {
            start: start.clamp(Self::MIN_START, self.end),
            ..self
        }
    }

    /// Moves the end as far as start and table allow.
    pub fn with_end(self, end: usize, last_row: usize) -> Self {
        Self {
            end: end.clamp(self.start, last_row.max(self.start)),
            ..self
        }
    }

    /// Rows averaged as baseline: directly before the start.
    pub fn baseline(self) -> RangeInclusive<usize> {
        self.start - BASELINE_ROWS..=self.start - 1
    }

    /// Rows in which the peak is searched.
    pub fn peak(self) -> RangeInclusive<usize> {
        self.start..=self.end
    }
}

#[cfg(test)]
#[path = "../tests/rows.rs"]
mod tests;
