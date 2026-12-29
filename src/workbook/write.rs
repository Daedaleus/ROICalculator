//! Writes a report as new Excel file, see [`super::layout`].

use std::path::{Path, PathBuf};

use rust_xlsxwriter::{Format, FormatAlign, Formula, Workbook, Worksheet, XlsxError};
use thiserror::Error;

use super::files::{self, Export};
use super::layout::{self, Cell, Content, Look};
use super::summary::{Block, SUMMARY_SHEET, summary_cells};
use crate::evaluation::{Details, Report};

#[derive(Debug, Error)]
pub enum WriteError {
    #[error("the results must not overwrite the input file")]
    OverwritesInput,
    #[error("could not create the Excel file: {0}")]
    Excel(#[from] XlsxError),
    #[error("could not write the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not read or change the file with results: {0}")]
    Extend(#[from] umya_spreadsheet::XlsxError),
    #[error("the file has no columns for these applications")]
    OtherColumns,
    #[error("the file already contains {measurement}")]
    AlreadyContained { measurement: String },
    #[error("{} belongs to something else", path.display())]
    OtherTable { path: PathBuf },
}

/// Saves the report under `path`, with a text file for statistics beside it;
/// returns both paths. `input` is the file with the measured values, which is
/// never overwritten.
pub fn write_report(
    report: &Report,
    details: &Details,
    input: &Path,
    path: &Path,
) -> Result<Vec<PathBuf>, WriteError> {
    if is_same_file(input, path) {
        return Err(WriteError::OverwritesInput);
    }
    // Build the whole file first, so that an error leaves an existing file as
    // it is.
    let content = build_workbook(report, details, &measurement_name(input))?;
    files::save(content, path, report, details, input, Export::New)
}

/// Name of a measurement in the results.
pub(super) fn measurement_name(input: &Path) -> String {
    let name = input.file_stem().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

pub(super) fn is_same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        // At least one of them does not exist (yet).
        _ => false,
    }
}

fn build_workbook(
    report: &Report,
    details: &Details,
    measurement: &str,
) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let first_row = layout::FIRST_RESULT_ROW;

    let results = workbook.add_worksheet().set_name(layout::RESULTS_SHEET)?;
    let centered = Format::new().set_bold().set_align(FormatAlign::Center);
    for index in 0..report.applications.len() {
        let columns = layout::application_columns(index);
        results.merge_range(0, *columns.start(), 0, *columns.end(), "", &centered)?;
    }
    write_cells(results, &layout::result_headings(report))?;
    for index in 0..report.applications.len() {
        let column = *layout::application_columns(index).start();
        results.set_cell_format(0, column, &centered)?;
    }
    write_cells(
        results,
        &layout::result_rows(report, measurement, first_row),
    )?;
    results.autofit();

    let applications = workbook
        .add_worksheet()
        .set_name(layout::APPLICATIONS_SHEET)?;
    let rows = layout::application_rows(
        report,
        measurement,
        details,
        0,
        layout::RESULTS_SHEET,
        first_row,
    );
    write_cells(applications, &rows)?;
    applications.autofit();

    let summary = workbook.add_worksheet().set_name(SUMMARY_SHEET)?;
    let block = Block::new(report, measurement, &details.labels, first_row);
    let titles = layout::application_titles(report);
    let cells = summary_cells(&titles, &[block], layout::RESULTS_SHEET);
    write_cells(summary, &cells)?;
    summary.autofit();

    // Last, so that the others stay where users know them.
    for further in layout::further_sheets(report) {
        let sheet = workbook.add_worksheet().set_name(further.name)?;
        write_cells(sheet, &further.headings(report))?;
        write_cells(sheet, &further.rows(report, measurement, first_row))?;
        sheet.autofit();
    }
    workbook.save_to_buffer()
}

fn write_cells(sheet: &mut Worksheet, cells: &[Cell]) -> Result<(), XlsxError> {
    for cell in cells {
        let format = match cell.look {
            Look::Plain => Format::new(),
            Look::Heading => Format::new().set_bold(),
            Look::Value => Format::new().set_num_format(layout::NUMBER_FORMAT),
            Look::Corrected => Format::new()
                .set_num_format(layout::NUMBER_FORMAT)
                .set_background_color(layout::CORRECTED_COLOR),
        };
        let (row, column) = (cell.row, cell.column);
        match &cell.content {
            Content::Text(text) => sheet.write_with_format(row, column, text, &format)?,
            Content::Number(number) => sheet.write_with_format(row, column, *number, &format)?,
            Content::Formula { text, result } => {
                let formula = Formula::new(text).set_result(result.to_string());
                sheet.write_with_format(row, column, formula, &format)?
            }
        };
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/write.rs"]
mod tests;
