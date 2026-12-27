//! Adds a report to an existing file with results. Everything else in the file
//! stays as it is, also own notes and formats of the user.

use std::path::Path;

use umya_spreadsheet::{Worksheet, reader, writer};

use super::layout::{self, Cell, Content, Look};
use super::write::{WriteError, is_same_file, measurement_name};
use crate::evaluation::Report;

/// Adds the report below the results in `path`, a file saved by
/// [`super::write_report`] with the same applications. `input` is the file with
/// the measured values.
pub fn append_report(report: &Report, input: &Path, path: &Path) -> Result<(), WriteError> {
    if is_same_file(input, path) {
        return Err(WriteError::OverwritesInput);
    }
    let measurement = measurement_name(input);
    let mut workbook = reader::xlsx::read(path)?;

    // Users may have renamed the sheet.
    let index = workbook
        .sheet_collection_no_check()
        .iter()
        .position(|sheet| sheet.name() == layout::RESULTS_SHEET)
        .unwrap_or(0);
    let results = workbook.sheet_mut(index)?;
    check_columns(results, report)?;
    if contains(results, &measurement) {
        return Err(WriteError::AlreadyContained { measurement });
    }
    let columns = layout::application_columns(report.applications.len() - 1);
    let first_result_row = next_row(results, *columns.end()).max(layout::FIRST_RESULT_ROW);
    write_cells(
        results,
        &layout::result_rows(report, &measurement, first_result_row),
    );
    let results_name = results.name().to_owned();

    if workbook.sheet_by_name(layout::APPLICATIONS_SHEET).is_err() {
        workbook.new_sheet(layout::APPLICATIONS_SHEET)?;
    }
    let applications = workbook.sheet_by_name_mut(layout::APPLICATIONS_SHEET)?;
    let first_row = match next_row(applications, u16::MAX) {
        0 => 0,
        // Two empty rows between the measurements.
        row => row + 2,
    };
    let rows = layout::application_rows(
        report,
        &measurement,
        first_row,
        &results_name,
        first_result_row,
    );
    write_cells(applications, &rows);

    save(&workbook, path)
}

/// Replaces the file only after the new one is complete: it may contain the
/// results of many measurements.
fn save(workbook: &umya_spreadsheet::Workbook, path: &Path) -> Result<(), WriteError> {
    let mut content = Vec::new();
    writer::xlsx::write_writer(workbook, &mut content)?;
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".new");
    let temporary = path.with_file_name(name);
    let saved =
        std::fs::write(&temporary, content).and_then(|()| std::fs::rename(&temporary, path));
    if saved.is_err() {
        // The first error counts; the file may not even exist.
        let _ = std::fs::remove_file(&temporary);
    }
    Ok(saved?)
}

/// The headings have to be the same, otherwise values would end up below the
/// wrong application.
fn check_columns(sheet: &Worksheet, report: &Report) -> Result<(), WriteError> {
    let normalized = |text: &str| text.trim().to_lowercase();
    let fits = layout::result_headings(report).iter().all(|heading| {
        let Content::Text(text) = &heading.content else {
            return true;
        };
        normalized(&value(sheet, heading.row, heading.column)) == normalized(text)
    });
    // Further applications of the file would stay empty without notice.
    let next = *layout::application_columns(report.applications.len()).start();
    if fits && value(sheet, 1, next).trim().is_empty() {
        Ok(())
    } else {
        Err(WriteError::OtherColumns)
    }
}

fn contains(sheet: &Worksheet, measurement: &str) -> bool {
    let mut cells = sheet.cells().into_iter();
    cells.any(|cell| cell.coordinate().col_num() == 1 && cell.value() == measurement)
}

/// Row after the last one with content up to `last_column`, counted from 0.
fn next_row(sheet: &Worksheet, last_column: u16) -> u32 {
    let cells = sheet.cells().into_iter();
    cells
        .filter(|cell| cell.coordinate().col_num() <= u32::from(last_column) + 1)
        .filter(|cell| cell.is_formula() || !cell.value().is_empty())
        .map(|cell| cell.coordinate().row_num())
        .max()
        .unwrap_or(0)
}

/// The library counts from 1, column first.
fn position(row: u32, column: u16) -> (u32, u32) {
    (u32::from(column) + 1, row + 1)
}

fn value(sheet: &Worksheet, row: u32, column: u16) -> String {
    sheet.value(position(row, column))
}

fn write_cells(sheet: &mut Worksheet, cells: &[Cell]) {
    for cell in cells {
        let target = sheet.cell_mut(position(cell.row, cell.column));
        match &cell.content {
            Content::Text(text) => target.set_value_string(text),
            Content::Number(number) => target.set_value_number(*number),
            Content::Formula { text, result } => {
                target.set_formula(text).set_formula_result_number(*result)
            }
        };
        let style = target.style_mut();
        match cell.look {
            Look::Plain => {}
            Look::Heading => {
                style.font_mut().set_bold(true);
            }
            Look::Value | Look::Corrected => {
                style
                    .numbering_format_mut()
                    .set_format_code(layout::NUMBER_FORMAT);
            }
        }
        if cell.look == Look::Corrected {
            style.set_background_color(format!("FF{:06X}", layout::CORRECTED_COLOR));
        }
    }
}

#[cfg(test)]
#[path = "../tests/append.rs"]
mod tests;
