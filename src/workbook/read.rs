//! Reads the measurement table.
//!
//! Layout: row 1 holds the headings; the first column holds labels, the second
//! one the time, every further column is one ROI.

use std::path::Path;

use calamine::{Data, Range, Reader, open_workbook_auto};
use thiserror::Error;

use super::biff2::{self, Biff2Error};
use crate::evaluation::{FIRST_ROW, Measurement, Roi, RoiNumber, TimeAxis};

/// Preferred sheet; without it the first sheet of the file is read.
const INPUT_SHEET: &str = "Input";
/// Column with the time (counted from 0).
const TIME_COLUMN: u32 = 1;
/// First column with a ROI (counted from 0).
const FIRST_ROI_COLUMN: u32 = 2;
/// [`FIRST_ROW`] as calamine counts it (from 0).
const FIRST_VALUE_ROW: u32 = FIRST_ROW as u32 - 1;

#[derive(Debug, Error)]
pub enum ReadError {
    #[error("could not read the Excel file: {0}")]
    Excel(#[from] calamine::Error),
    #[error("could not read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Biff2(#[from] Biff2Error),
    #[error("the Excel file has no sheet")]
    NoSheet,
    #[error("the sheet has no values where ROIs are expected")]
    NoRois,
}

/// Reads all ROIs of an Excel file, in the order of their columns.
pub fn read_measurement(path: &Path) -> Result<Measurement, ReadError> {
    let content = std::fs::read(path)?;
    if biff2::is_biff2(&content) {
        return measurement_from_range(&biff2::read_numbers(&content)?);
    }
    let mut workbook = open_workbook_auto(path)?;
    let sheets = workbook.sheet_names();
    let sheet = sheets
        .iter()
        .find(|name| *name == INPUT_SHEET)
        .or(sheets.first())
        .cloned()
        .ok_or(ReadError::NoSheet)?;
    measurement_from_range(&workbook.worksheet_range(&sheet)?)
}

fn measurement_from_range(range: &Range<Data>) -> Result<Measurement, ReadError> {
    let (last_row, last_column) = range.end().ok_or(ReadError::NoRois)?;
    // Absolute positions: `Range::rows` would start at the first used cell.
    let numbers = |column| {
        (FIRST_VALUE_ROW..=last_row)
            .map(|row| range.get_value((row, column)).and_then(as_number))
            .collect()
    };
    let rois: Vec<Roi> = (FIRST_ROI_COLUMN..=last_column)
        .zip(1..)
        .map(|(column, number)| Roi::new(RoiNumber(number), numbers(column)))
        // Columns with text only, e.g. remarks.
        .filter(|roi| roi.points().next().is_some())
        .collect();
    if rois.is_empty() {
        return Err(ReadError::NoRois);
    }
    Ok(Measurement {
        rois,
        times: TimeAxis::new(numbers(TIME_COLUMN)),
    })
}

fn as_number(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(value) => Some(*value),
        Data::Int(value) => Some(*value as f64),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/read.rs"]
mod tests;
