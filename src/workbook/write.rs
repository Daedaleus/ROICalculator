//! Writes a report as Excel file with two sheets: all results per ROI and the
//! mean amplitude per application.
//!
//! Names of sheets and columns are part of the file format and therefore do
//! not depend on the interface language.

use std::path::Path;

use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};
use thiserror::Error;

use crate::evaluation::Report;

const RESULTS_SHEET: &str = "Results";
const RESULTS_HEADER: [&str; 7] = [
    "ROI",
    "Application",
    "Base",
    "Peak",
    "Normalized Base",
    "Normalized Peak",
    "Amplitude",
];
const APPLICATIONS_SHEET: &str = "Applications";
const APPLICATIONS_HEADER: [&str; 4] = ["Application", "Start", "End", "Mean Amplitude"];

#[derive(Debug, Error)]
pub enum WriteError {
    #[error("the results must not overwrite the input file")]
    OverwritesInput,
    #[error("could not create the Excel file: {0}")]
    Excel(#[from] XlsxError),
    #[error("could not write the file: {0}")]
    Io(#[from] std::io::Error),
}

/// Saves the report under `path`. `input` is the file with the measured
/// values, which is never overwritten.
pub fn write_report(report: &Report, input: &Path, path: &Path) -> Result<(), WriteError> {
    if is_same_file(input, path) {
        return Err(WriteError::OverwritesInput);
    }
    // Build the whole file first, so that an error leaves an existing file as
    // it is.
    let content = build_workbook(report)?;
    std::fs::write(path, content)?;
    Ok(())
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        // At least one of them does not exist (yet).
        _ => false,
    }
}

fn build_workbook(report: &Report) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let results = workbook.add_worksheet().set_name(RESULTS_SHEET)?;
    write_results(results, report)?;
    let applications = workbook.add_worksheet().set_name(APPLICATIONS_SHEET)?;
    write_applications(applications, report)?;
    workbook.save_to_buffer()
}

fn write_results(sheet: &mut Worksheet, report: &Report) -> Result<(), XlsxError> {
    write_header(sheet, &RESULTS_HEADER)?;
    let mut row = 1;
    for roi in 0..report.roi_count {
        for application in &report.applications {
            let result = &application.results[roi];
            let values = [
                (roi + 1) as f64,
                application.number.0 as f64,
                result.baseline,
                result.peak,
                result.normalized_baseline,
                result.normalized_peak,
                result.amplitude,
            ];
            sheet.write_row(row, 0, values)?;
            row += 1;
        }
    }
    sheet.autofit();
    Ok(())
}

fn write_applications(sheet: &mut Worksheet, report: &Report) -> Result<(), XlsxError> {
    write_header(sheet, &APPLICATIONS_HEADER)?;
    for (row, application) in (1..).zip(&report.applications) {
        let values = [
            application.number.0 as f64,
            application.frames.start() as f64,
            application.frames.end() as f64,
            application.mean_amplitude,
        ];
        sheet.write_row(row, 0, values)?;
    }
    sheet.autofit();
    Ok(())
}

fn write_header(sheet: &mut Worksheet, names: &[&str]) -> Result<(), XlsxError> {
    let bold = Format::new().set_bold();
    sheet.write_row_with_format(0, 0, names.iter().copied(), &bold)?;
    Ok(())
}

#[cfg(test)]
#[path = "../tests/write.rs"]
mod tests;
