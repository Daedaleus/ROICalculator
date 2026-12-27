//! Shared test data: generated tables in temporary folders.

use std::path::Path;

use rust_xlsxwriter::Workbook;

use crate::evaluation::{BASELINE_FRAMES, FrameRange, Report, Roi, evaluate};

/// First Excel row with values (counted from 0).
const FIRST_VALUE_ROW: u32 = 4;

pub fn frames(start: usize, end: usize) -> FrameRange {
    FrameRange::new(start, end).unwrap()
}

/// `count` values of 10, with the given exceptions (index, value).
pub fn values(count: usize, exceptions: &[(usize, f64)]) -> Vec<f64> {
    let mut values = vec![10.0; count];
    for (index, value) in exceptions {
        values[*index] = *value;
    }
    values
}

pub fn roi(values: &[f64]) -> Roi {
    Roi::new(values.iter().copied().map(Some).collect())
}

/// Two ROIs with peaks of 20 and 40, two applications.
pub fn report() -> Report {
    let first = roi(&values(100, &[(BASELINE_FRAMES + 5, 20.0)]));
    let second = roi(&values(100, &[(BASELINE_FRAMES + 5, 40.0)]));
    evaluate(&[first, second], &[frames(40, 50), frames(60, 70)]).unwrap()
}

/// Writes a measurement table: header, time, unused column, one column per ROI.
pub fn write_table(path: &Path, sheet_name: &str, rois: &[Vec<f64>]) {
    let mut workbook = Workbook::new();
    // A sheet before the others, to see that the name matters.
    if sheet_name == "Input" {
        workbook.add_worksheet().set_name("Notes").unwrap();
    }
    let sheet = workbook.add_worksheet().set_name(sheet_name).unwrap();
    sheet.write(0, 0, "Time").unwrap();
    for (column, values) in (2..).zip(rois) {
        // Numbers above the first value row must not be read as values.
        sheet.write(FIRST_VALUE_ROW - 1, column, 999.0).unwrap();
        for (row, value) in (FIRST_VALUE_ROW..).zip(values) {
            sheet.write(row, 0, f64::from(row)).unwrap();
            sheet.write(row, column, *value).unwrap();
        }
    }
    workbook.save(path).unwrap();
}

/// Cell record of an Excel 2 file: position, empty attributes and value.
pub fn biff2_cell(kind: u16, row: u16, column: u16, value: &[u8]) -> Vec<u8> {
    let position = [row.to_le_bytes(), column.to_le_bytes()].concat();
    biff2_record(kind, &[&position[..], &[0; 3], value].concat())
}

/// Excel 2 file with the given cell records.
pub fn biff2_file(cells: &[Vec<u8>]) -> Vec<u8> {
    let begin = biff2_record(0x0009, &[0x07, 0x00, 0x10, 0x00]);
    let end = biff2_record(0x000A, &[]);
    [begin, cells.concat(), end].concat()
}

fn biff2_record(kind: u16, data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len()).unwrap();
    [&kind.to_le_bytes()[..], &length.to_le_bytes(), data].concat()
}
