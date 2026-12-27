//! Writes a report as Excel file with two sheets:
//!
//! - results: one row per ROI, for each application baseline, peak,
//!   amplitude and area side by side – the layout in which users collect the
//!   results of several measurements, ready to be copied below each other;
//!   peaks corrected by hand are coloured
//! - applications: rows used, means, ROIs left out and corrections by hand
//!
//! Amplitudes are Excel formulas, so that every number can be traced. Names of
//! sheets and columns are part of the file format and therefore do not depend
//! on the interface language.

use std::ops::RangeInclusive;
use std::path::Path;

use rust_xlsxwriter::utility::row_col_to_cell;
use rust_xlsxwriter::{Format, FormatAlign, Formula, Workbook, Worksheet, XlsxError};
use thiserror::Error;

use crate::evaluation::{Application, Correction, Report};

const RESULTS_SHEET: &str = "Results";
const MEASUREMENT_HEADER: &str = "Measurement";
const ROIS_HEADER: &str = "ROIs";
const RESULT_HEADERS: [&str; 4] = ["Base", "Peak", "norm Amp", "AUC"];
/// Column of the ROI numbers, after the measurement.
const ROI_COLUMN: u16 = 1;
const FIRST_APPLICATION_COLUMN: u16 = 2;
/// First row with results: below names of applications and headings.
const FIRST_RESULT_ROW: u32 = 2;

const APPLICATIONS_SHEET: &str = "Applications";
const APPLICATIONS_HEADER: [&str; 7] = [
    "Application",
    "Start",
    "End",
    "Base Rows",
    "Peak Rows",
    "Mean norm Amp",
    "Mean AUC",
];

const EXCLUDED_LABEL: &str = "Excluded ROIs";
const RESPONSE_LIMIT_LABEL: &str = "No response below (% of Base)";
const CORRECTIONS_HEADER: [&str; 3] = ["Corrected by hand", "ROI", "Peak Row"];
const NO_RESPONSE: &str = "no response";
/// Background of peaks corrected by hand.
const CORRECTED_COLOR: u32 = 0xFFE3C2;

const NUMBER_FORMAT: &str = "0.0";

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
    let measurement = input.file_stem().unwrap_or_default().to_string_lossy();
    // Build the whole file first, so that an error leaves an existing file as
    // it is.
    let content = build_workbook(report, &measurement)?;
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

fn build_workbook(report: &Report, measurement: &str) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let results = workbook.add_worksheet().set_name(RESULTS_SHEET)?;
    write_results(results, report, measurement)?;
    let applications = workbook.add_worksheet().set_name(APPLICATIONS_SHEET)?;
    write_applications(applications, report)?;
    workbook.save_to_buffer()
}

fn write_results(
    sheet: &mut Worksheet,
    report: &Report,
    measurement: &str,
) -> Result<(), XlsxError> {
    let bold = Format::new().set_bold();
    sheet.write_with_format(0, 0, MEASUREMENT_HEADER, &bold)?;
    sheet.write_with_format(0, ROI_COLUMN, ROIS_HEADER, &bold)?;
    sheet.write(FIRST_RESULT_ROW, 0, measurement)?;
    for (row, roi) in (FIRST_RESULT_ROW..).zip(&report.rois) {
        sheet.write(row, ROI_COLUMN, roi.0 as f64)?;
    }

    let centered = Format::new().set_bold().set_align(FormatAlign::Center);
    let number = Format::new().set_num_format(NUMBER_FORMAT);
    let corrected = number.clone().set_background_color(CORRECTED_COLOR);
    for (index, application) in report.applications.iter().enumerate() {
        let baseline_column = application_column(index);
        let peak_column = baseline_column + 1;
        let amplitude_column = baseline_column + 2;
        let area_column = baseline_column + 3;
        let title = application_title(&application.application);
        sheet.merge_range(0, baseline_column, 0, area_column, &title, &centered)?;
        sheet.write_row_with_format(1, baseline_column, RESULT_HEADERS, &bold)?;
        for (row, result) in (FIRST_RESULT_ROW..).zip(&application.results) {
            sheet.write_with_format(row, baseline_column, result.baseline, &number)?;
            let format = match result.correction {
                Some(_) => &corrected,
                None => &number,
            };
            sheet.write_with_format(row, peak_column, result.peak, format)?;
            let base = row_col_to_cell(row, baseline_column);
            let peak = row_col_to_cell(row, peak_column);
            let amplitude = formula(format!("=100*({peak}-{base})/{base}"), result.amplitude);
            sheet.write_with_format(row, amplitude_column, amplitude, &number)?;
            if let Some(area) = result.auc() {
                sheet.write_with_format(row, area_column, area, &number)?;
            }
        }
    }
    sheet.autofit();
    Ok(())
}

fn write_applications(sheet: &mut Worksheet, report: &Report) -> Result<(), XlsxError> {
    let bold = Format::new().set_bold();
    let number = Format::new().set_num_format(NUMBER_FORMAT);
    sheet.write_row_with_format(0, 0, APPLICATIONS_HEADER, &bold)?;
    for (index, result) in report.applications.iter().enumerate() {
        let row = index as u32 + 1;
        let rows = result.application.rows;
        sheet.write(row, 0, application_title(&result.application))?;
        sheet.write(row, 1, rows.start() as f64)?;
        sheet.write(row, 2, rows.end() as f64)?;
        sheet.write(row, 3, row_span(&rows.baseline()))?;
        sheet.write(row, 4, row_span(&rows.peak()))?;

        let last_row = FIRST_RESULT_ROW + result.results.len() as u32 - 1;
        let average = |column: u16, result: f64| {
            let first = row_col_to_cell(FIRST_RESULT_ROW, column);
            let last = row_col_to_cell(last_row, column);
            formula(format!("=AVERAGE({RESULTS_SHEET}!{first}:{last})"), result)
        };
        let amplitude = average(application_column(index) + 2, result.mean_amplitude);
        sheet.write_with_format(row, 5, amplitude, &number)?;
        if let Some(area) = result.mean_auc {
            let area = average(application_column(index) + 3, area);
            sheet.write_with_format(row, 6, area, &number)?;
        }
    }
    // Below the table, each after an empty row.
    let mut row = report.applications.len() as u32 + 2;
    sheet.write_with_format(row, 0, RESPONSE_LIMIT_LABEL, &bold)?;
    sheet.write_with_format(row, 1, report.response_limit, &number)?;
    row += 2;
    if !report.excluded.is_empty() {
        let numbers: Vec<String> = report.excluded.iter().map(|r| r.0.to_string()).collect();
        sheet.write_with_format(row, 0, EXCLUDED_LABEL, &bold)?;
        sheet.write(row, 1, numbers.join(", "))?;
        row += 2;
    }
    if report.corrected().next().is_some() {
        sheet.write_row_with_format(row, 0, CORRECTIONS_HEADER, &bold)?;
    }
    for (row, (application, roi, result)) in (row + 1..).zip(report.corrected()) {
        sheet.write(row, 0, application_title(application))?;
        sheet.write(row, 1, roi.0 as f64)?;
        match result.correction {
            Some(Correction::Peak(peak_row)) => sheet.write(row, 2, peak_row as f64)?,
            _ => sheet.write(row, 2, NO_RESPONSE)?,
        };
    }
    sheet.autofit();
    Ok(())
}

/// Column with the baseline of an application; peak and amplitude follow.
fn application_column(index: usize) -> u16 {
    FIRST_APPLICATION_COLUMN + (index * RESULT_HEADERS.len()) as u16
}

fn application_title(application: &Application) -> String {
    match application.name.trim() {
        "" => format!("Application {}", application.number.0),
        name => name.to_owned(),
    }
}

/// Formula with its result, for programs that do not calculate themselves.
fn formula(text: String, result: f64) -> Formula {
    Formula::new(text).set_result(result.to_string())
}

fn row_span(rows: &RangeInclusive<usize>) -> String {
    format!("{}-{}", rows.start(), rows.end())
}

#[cfg(test)]
#[path = "../tests/write.rs"]
mod tests;
