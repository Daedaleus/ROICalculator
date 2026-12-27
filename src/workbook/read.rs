//! Reads the ROIs from the measurement table.
//!
//! Layout: the first column holds labels, the second one the time, every
//! further column is one ROI. Values start in the fifth row.

use std::path::Path;

use calamine::{Data, Range, Reader, open_workbook_auto};
use thiserror::Error;

use super::biff2::{self, Biff2Error};
use crate::evaluation::Roi;

/// Preferred sheet; without it the first sheet of the file is read.
const INPUT_SHEET: &str = "Input";
/// First column with a ROI (counted from 0).
const FIRST_ROI_COLUMN: u32 = 2;
/// First row with values (counted from 0), as in the Python predecessor: one
/// header row plus three skipped rows.
const FIRST_VALUE_ROW: u32 = 4;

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
pub fn read_rois(path: &Path) -> Result<Vec<Roi>, ReadError> {
    let content = std::fs::read(path)?;
    if biff2::is_biff2(&content) {
        return rois_from_range(&biff2::read_numbers(&content)?);
    }
    let mut workbook = open_workbook_auto(path)?;
    let sheets = workbook.sheet_names();
    let sheet = sheets
        .iter()
        .find(|name| *name == INPUT_SHEET)
        .or(sheets.first())
        .cloned()
        .ok_or(ReadError::NoSheet)?;
    rois_from_range(&workbook.worksheet_range(&sheet)?)
}

fn rois_from_range(range: &Range<Data>) -> Result<Vec<Roi>, ReadError> {
    let (last_row, last_column) = range.end().ok_or(ReadError::NoRois)?;
    if last_row < FIRST_VALUE_ROW || last_column < FIRST_ROI_COLUMN {
        return Err(ReadError::NoRois);
    }
    // Absolute positions: `Range::rows` would start at the first used cell.
    let rois = (FIRST_ROI_COLUMN..=last_column)
        .map(|column| {
            let values = (FIRST_VALUE_ROW..=last_row)
                .map(|row| range.get_value((row, column)).and_then(number))
                .collect();
            Roi::new(values)
        })
        .collect();
    Ok(rois)
}

fn number(cell: &Data) -> Option<f64> {
    match cell {
        Data::Float(value) => Some(*value),
        Data::Int(value) => Some(*value as f64),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/read.rs"]
mod tests;
