//! Adds a report to an existing file with results. Everything else in the file
//! stays as it is, also own notes and formats of the user.

use std::path::{Path, PathBuf};

use umya_spreadsheet::{Workbook, Worksheet, reader, writer};

use super::files::{self, Export};
use super::layout::{self, Cell, Content, Look};
use super::summary::{Block, SUMMARY_SHEET, Values, summary_cells};
use super::write::{WriteError, is_same_file, measurement_name};
use crate::evaluation::{Details, Labels, Report};

/// Width of the names of applications in a new summary.
const SUMMARY_WIDTH: f64 = 22.0;

/// Adds the report below the results in `path`, a file saved by
/// [`super::write_report`] with the same applications, also by an earlier
/// version: what it wrote about its measurements stays as it is. Adds it to the
/// text file beside it, too; returns both paths. `input` is the file with the
/// measured values.
pub fn append_report(
    report: &Report,
    details: &Details,
    input: &Path,
    path: &Path,
) -> Result<Vec<PathBuf>, WriteError> {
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
        details,
        first_row,
        &results_name,
        first_result_row,
    );
    write_cells(applications, &rows);

    update_summary(&mut workbook, report, index)?;
    for further in layout::further_sheets(report) {
        // Missing in files of versions up to 0.5: their measurements get no
        // further values.
        if workbook.sheet_by_name(further.name).is_err() {
            let sheet = workbook.new_sheet(further.name)?;
            write_cells(sheet, &further.headings(report));
        }
        let sheet = workbook.sheet_by_name_mut(further.name)?;
        write_cells(sheet, &further.rows(report, &measurement, first_result_row));
    }
    let mut content = Vec::new();
    writer::xlsx::write_writer(&workbook, &mut content)?;
    files::save(content, path, report, details, input, Export::Added)
}

/// Calculates the summary again from all measurements in the file. Cells of the
/// user beside it stay.
fn update_summary(
    workbook: &mut Workbook,
    report: &Report,
    results_index: usize,
) -> Result<(), WriteError> {
    let titles = layout::application_titles(report);
    let results = workbook.sheet(results_index)?;
    let applications = workbook.sheet_by_name(layout::APPLICATIONS_SHEET)?;
    let blocks = blocks(results, applications, titles.len());
    let cells = summary_cells(&titles, &blocks, results.name());

    if workbook.sheet_by_name(SUMMARY_SHEET).is_err() {
        let summary = workbook.new_sheet(SUMMARY_SHEET)?;
        summary.column_dimension_mut("A").set_width(SUMMARY_WIDTH);
    }
    let summary = workbook.sheet_by_name_mut(SUMMARY_SHEET)?;
    let last_column = cells.iter().map(|cell| cell.column).max().unwrap_or(0);
    let old = summary.cells().into_iter().map(|cell| cell.coordinate());
    let old: Vec<(u32, u32)> = old
        .map(|coordinate| (coordinate.col_num(), coordinate.row_num()))
        .filter(|(column, _)| *column <= u32::from(last_column) + 1)
        .collect();
    for position in old {
        summary.remove_cell(position);
    }
    write_cells(summary, &cells);
    Ok(())
}

/// Finds the measurements in the sheet with results again: a name in the first
/// column and all following rows with the number of a ROI.
fn blocks(results: &Worksheet, applications: &Worksheet, count: usize) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut in_block = false;
    let columns = layout::application_columns(count - 1);
    for row in layout::FIRST_RESULT_ROW..next_row(results, *columns.end()) {
        if parsed(results, row, layout::ROI_COLUMN).is_none() {
            in_block = false;
            continue;
        }
        let name = value(results, row, 0).trim().to_owned();
        let continued = blocks.last().is_some_and(|block| block.measurement == name);
        if !name.is_empty() && !(in_block && continued) {
            blocks.push(Block {
                labels: labels(applications, &name),
                measurement: name,
                first_row: row,
                last_row: row,
                applications: vec![Values::default(); count],
            });
            in_block = true;
        }
        let Some(block) = blocks.last_mut().filter(|_| in_block) else {
            continue;
        };
        block.last_row = row;
        for (index, values) in block.applications.iter_mut().enumerate() {
            let base_column = *layout::application_columns(index).start();
            // Not from the formula: its stored result may be missing.
            let base = parsed(results, row, base_column);
            let peak = parsed(results, row, base_column + 1);
            if let Some((base, peak)) = base.zip(peak) {
                values.amplitudes.push(100.0 * (peak - base) / base);
            }
            let auc = parsed(results, row, base_column + layout::AUC_OFFSET);
            values.aucs.extend(auc);
        }
    }
    blocks
}

/// Animal and slice of a measurement, as they are in the file now.
fn labels(applications: &Worksheet, measurement: &str) -> Labels {
    let mut rows = 0..next_row(applications, layout::SLICE_COLUMN);
    let row = rows.find(|row| {
        value(applications, *row, 0) == layout::MEASUREMENT_HEADER
            && value(applications, *row, 1).trim() == measurement
    });
    row.map_or_else(Labels::default, |row| Labels {
        animal: value(applications, row, layout::ANIMAL_COLUMN),
        slice: value(applications, row, layout::SLICE_COLUMN),
        ..Labels::default()
    })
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

fn parsed(sheet: &Worksheet, row: u32, column: u16) -> Option<f64> {
    value(sheet, row, column).trim().parse().ok()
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
