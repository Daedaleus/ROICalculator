//! Shared test data: generated tables in temporary folders.

use std::path::Path;

use calamine::{Data, Reader, Xlsx, open_workbook};
use rust_xlsxwriter::Workbook;

use crate::evaluation::{
    Application, ApplicationNumber, Correction, Corrections, FIRST_ROW, Measurement, Report,
    ResponseRule, Roi, RoiNumber, RowRange, TimeAxis, evaluate,
};

pub fn rows(start: usize, end: usize) -> RowRange {
    RowRange::new(start, end).unwrap()
}

/// Rule that ignores the noise.
pub fn limit(limit: f64) -> ResponseRule {
    ResponseRule {
        limit,
        noise_factor: 0.0,
    }
}

pub fn application(number: usize, name: &str, rows: RowRange) -> Application {
    Application {
        number: ApplicationNumber(number),
        name: name.to_owned(),
        treatment: String::new(),
        rows,
    }
}

/// Values of 10 for the table rows up to `last_row`, with the given exceptions
/// (row, value).
pub fn values(last_row: usize, exceptions: &[(usize, f64)]) -> Vec<f64> {
    let mut values = vec![10.0; last_row + 1 - FIRST_ROW];
    for (row, value) in exceptions {
        values[row - FIRST_ROW] = *value;
    }
    values
}

pub fn roi(number: usize, values: &[f64]) -> Roi {
    Roi::new(
        RoiNumber(number),
        values.iter().copied().map(Some).collect(),
    )
}

/// A row every two seconds.
pub fn times(last_row: usize) -> TimeAxis {
    let seconds = (0..last_row + 1 - FIRST_ROW).map(|index| Some(2.0 * index as f64));
    TimeAxis::new(seconds.collect())
}

/// Three ROIs with peaks of 20, 30 and 40.
pub fn measurement() -> Measurement {
    let roi = |number, peak| roi(number, &values(100, &[(47, peak)]));
    Measurement {
        rois: vec![roi(1, 20.0), roi(2, 30.0), roi(3, 40.0)],
        times: times(100),
    }
}

/// [`measurement`] without ROI 2; only the first of two applications has a
/// name and a reaction.
pub fn report() -> Report {
    report_with(&Corrections::default())
}

/// [`report`] with "no response" for ROI 3 in the first application and
/// another peak for ROI 1 in the second one.
pub fn corrected_report() -> Report {
    let mut corrections = Corrections::default();
    let no_response = Some(Correction::NoResponse);
    corrections.set(ApplicationNumber(1), RoiNumber(3), no_response);
    let peak = Some(Correction::Peak(92));
    corrections.set(ApplicationNumber(2), RoiNumber(1), peak);
    report_with(&corrections)
}

fn report_with(corrections: &Corrections) -> Report {
    let applications = [
        application(1, "Substance A", rows(42, 50)),
        application(2, "", rows(90, 95)),
    ];
    let excluded = [RoiNumber(2)].into();
    evaluate(
        &measurement(),
        &excluded,
        corrections,
        limit(0.0),
        &applications,
    )
    .unwrap()
}

/// Writes a measurement table: headings, then labels, time and one column per
/// ROI.
pub fn write_table(path: &Path, sheet_name: &str, rois: &[Vec<f64>]) {
    let mut workbook = Workbook::new();
    // A sheet before the others, to see that the name matters.
    if sheet_name == "Input" {
        workbook.add_worksheet().set_name("Notes").unwrap();
    }
    let sheet = workbook.add_worksheet().set_name(sheet_name).unwrap();
    for (column, values) in (2..).zip(rois) {
        // A number as heading must not be read as value.
        sheet.write(0, column, 999.0).unwrap();
        for (row, value) in (1..).zip(values) {
            sheet.write(row, 1, f64::from(row)).unwrap();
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

/// All cells of a sheet as text.
pub fn sheet_rows(path: &Path, sheet: &str) -> Vec<Vec<String>> {
    let mut workbook: Xlsx<_> = open_workbook(path).unwrap();
    let range = workbook.worksheet_range(sheet).unwrap();
    range
        .rows()
        .map(|row| row.iter().map(Data::to_string).collect())
        .collect()
}

/// All formulas of a sheet, row by row.
pub fn sheet_formulas(path: &Path, sheet: &str) -> Vec<String> {
    let mut workbook: Xlsx<_> = open_workbook(path).unwrap();
    let range = workbook.worksheet_formula(sheet).unwrap();
    range
        .used_cells()
        .map(|(_, _, text)| text.clone())
        .collect()
}
