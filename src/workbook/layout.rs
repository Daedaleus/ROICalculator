//! Cells of the sheets with results (see also `summary`), independent of the library that
//! writes them: a new file and an extended one must look the same.
//!
//! - results: one row per ROI, for each application baseline, peak,
//!   amplitude and area side by side – the layout in which users collect the
//!   results of several measurements below each other; peaks corrected by hand
//!   are coloured
//! - timing: in the same rows, when each peak comes and how long it lasts
//! - compared: in the same rows, amplitudes in percent of the first application
//! - noise: in the same rows, noise and the rise needed for a response
//! - reference: in the same rows, amplitudes in percent of the response the user
//!   chose, and which application that is
//! - applications: per measurement what the user stated about it, the version
//!   of the program, the rows used, means, limit for no response, ROIs left out
//!   and corrections by hand
//!
//! Amplitudes are Excel formulas, so that every number can be traced. Names of
//! sheets and columns are part of the file format and therefore do not depend
//! on the interface language.

use std::ops::{RangeFrom, RangeInclusive};

use rust_xlsxwriter::utility::row_col_to_cell;

use crate::evaluation::{ApplicationReport, Correction, Details, Report, RoiResult};

pub const RESULTS_SHEET: &str = "Results";
pub const APPLICATIONS_SHEET: &str = "Applications";
/// First row with results: below names of applications and headings.
pub const FIRST_RESULT_ROW: u32 = 2;
/// Background of peaks corrected by hand.
pub const CORRECTED_COLOR: u32 = 0xFFE3C2;
pub const NUMBER_FORMAT: &str = "0.0";

pub const MEASUREMENT_HEADER: &str = "Measurement";
const ROIS_HEADER: &str = "ROIs";
pub const RESULT_HEADERS: [&str; 4] = ["Base", "Peak", "norm Amp", "AUC"];
/// Positions in [`RESULT_HEADERS`].
pub const AMPLITUDE_OFFSET: u16 = 2;
pub const AUC_OFFSET: u16 = 3;
/// Column of the ROI numbers, after the measurement.
pub const ROI_COLUMN: u16 = 1;
const FIRST_APPLICATION_COLUMN: u16 = 2;

/// Beside the results in a sheet of its own, so that the columns of the results
/// stay where they are.
pub const TIMING_SHEET: &str = "Timing";
pub const TIMING_HEADERS: [&str; 2] = ["Time to Peak (s)", "Duration (s)"];

pub const COMPARED_SHEET: &str = "Compared";
pub const COMPARED_HEADERS: [&str; 1] = ["% of first application"];

pub const NOISE_SHEET: &str = "Noise";
pub const NOISE_HEADERS: [&str; 2] = ["Noise (% of Base)", "Threshold (% of Base)"];

/// Not in [`COMPARED_SHEET`], whose columns mean the first application.
pub const REFERENCE_SHEET: &str = "Reference";
pub const REFERENCE_HEADERS: [&str; 1] = ["% of reference"];

pub const APPLICATIONS_HEADER: [&str; 8] = [
    "Application",
    "Start",
    "End",
    "Base Rows",
    "Peak Rows",
    "Mean norm Amp",
    "Mean AUC",
    "Treatment",
];
/// Columns of animal and slice, beside the name of the measurement.
pub const ANIMAL_COLUMN: u16 = 3;
pub const SLICE_COLUMN: u16 = 5;
/// Heading of the first of the other statements about a measurement.
const STATEMENTS_COLUMN: u16 = 6;
pub const VERSION_LABEL: &str = "App version";
pub const RESPONSE_LIMIT_LABEL: &str = "No response below (% of Base)";
/// Beside the limit, so that everything below stays where it was.
pub const NOISE_FACTOR_LABEL: &str = "or below noise x";
pub const REFERENCE_LABEL: &str = "Reference";
const EXCLUDED_LABEL: &str = "Excluded ROIs";
pub const REASONS_HEADER: [&str; 2] = ["Reason for exclusion", "ROI"];
pub const CORRECTIONS_HEADER: [&str; 3] = ["Corrected by hand", "ROI", "Peak Row"];
pub const NO_RESPONSE: &str = "no response";

/// Content of a cell at a position counted from 0.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    pub row: u32,
    pub column: u16,
    pub content: Content,
    pub look: Look,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(String),
    Number(f64),
    /// Without `=`; the result is for programs that do not calculate
    /// themselves.
    Formula {
        text: String,
        result: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Plain,
    Heading,
    /// Fixed number of decimals.
    Value,
    /// Value the user corrected.
    Corrected,
}

pub(super) fn cell(row: u32, column: u16, content: Content, look: Look) -> Cell {
    Cell {
        row,
        column,
        content,
        look,
    }
}

pub(super) fn text(row: u32, column: u16, text: impl Into<String>, look: Look) -> Cell {
    cell(row, column, Content::Text(text.into()), look)
}

pub(super) fn number(row: u32, column: u16, number: f64, look: Look) -> Cell {
    cell(row, column, Content::Number(number), look)
}

/// Columns of an application, baseline first.
pub fn application_columns(index: usize) -> RangeInclusive<u16> {
    let count = RESULT_HEADERS.len();
    let first = FIRST_APPLICATION_COLUMN + (index * count) as u16;
    first..=first + count as u16 - 1
}

/// Both rows above the results. The name of an application is in the first of
/// its columns.
pub fn result_headings(report: &Report) -> Vec<Cell> {
    let mut cells = vec![
        text(0, 0, MEASUREMENT_HEADER, Look::Heading),
        text(0, ROI_COLUMN, ROIS_HEADER, Look::Heading),
    ];
    for (index, application) in report.applications.iter().enumerate() {
        let columns = application_columns(index);
        let title = application.application.title();
        cells.push(text(0, *columns.start(), title, Look::Heading));
        let headers = columns.zip(RESULT_HEADERS);
        cells.extend(headers.map(|(column, header)| text(1, column, header, Look::Heading)));
    }
    cells
}

/// One row per ROI, starting at `first_row`.
pub fn result_rows(report: &Report, measurement: &str, first_row: u32) -> Vec<Cell> {
    let mut cells = vec![text(first_row, 0, measurement, Look::Plain)];
    let rois = (first_row..).zip(&report.rois);
    cells.extend(rois.map(|(row, roi)| number(row, ROI_COLUMN, roi.0 as f64, Look::Plain)));
    for (index, application) in report.applications.iter().enumerate() {
        let base_column = *application_columns(index).start();
        for (row, result) in (first_row..).zip(&application.results) {
            let look = match result.correction {
                Some(_) => Look::Corrected,
                None => Look::Value,
            };
            cells.push(number(row, base_column, result.baseline, Look::Value));
            cells.push(number(row, base_column + 1, result.peak, look));
            let base = row_col_to_cell(row, base_column);
            let peak = row_col_to_cell(row, base_column + 1);
            let amplitude = Content::Formula {
                text: format!("100*({peak}-{base})/{base}"),
                result: result.amplitude,
            };
            cells.push(cell(
                row,
                base_column + AMPLITUDE_OFFSET,
                amplitude,
                Look::Value,
            ));
            if let Some(auc) = result.auc() {
                cells.push(number(row, base_column + AUC_OFFSET, auc, Look::Value));
            }
        }
    }
    cells
}

/// Sheet with further values in the same rows as the results.
pub struct FurtherSheet {
    pub name: &'static str,
    headers: &'static [&'static str],
    /// Index of the first application it is about.
    first_application: usize,
    /// Number of applications it needs.
    at_least: usize,
    /// Values of a column for all ROIs; a missing one stays empty, it is not 0.
    values: fn(&Report, &ApplicationReport, usize) -> Vec<Option<f64>>,
}

const TIMING: FurtherSheet = FurtherSheet {
    name: TIMING_SHEET,
    headers: &TIMING_HEADERS,
    first_application: 0,
    at_least: 1,
    values: |_, application, column| {
        let value = [RoiResult::time_to_peak, RoiResult::duration][column];
        application.results.iter().map(value).collect()
    },
};

const COMPARED: FurtherSheet = FurtherSheet {
    name: COMPARED_SHEET,
    headers: &COMPARED_HEADERS,
    first_application: 1,
    at_least: 2,
    values: |report, application, _| report.percent_of_first(application),
};

const NOISE: FurtherSheet = FurtherSheet {
    name: NOISE_SHEET,
    headers: &NOISE_HEADERS,
    first_application: 0,
    at_least: 1,
    values: |_, application, column| {
        let value = [RoiResult::noise_percent, |r: &RoiResult| r.threshold][column];
        let results = application.results.iter();
        results.map(|result| Some(value(result))).collect()
    },
};

const REFERENCE: FurtherSheet = FurtherSheet {
    name: REFERENCE_SHEET,
    headers: &REFERENCE_HEADERS,
    first_application: 0,
    at_least: 2,
    values: |report, application, _| report.percent_of_reference(application),
};

/// Those the report has values for.
pub fn further_sheets(report: &Report) -> impl Iterator<Item = &'static FurtherSheet> {
    const SHEETS: [&FurtherSheet; 4] = [&TIMING, &COMPARED, &NOISE, &REFERENCE];
    let applications = report.applications.len();
    SHEETS
        .into_iter()
        .filter(move |sheet| sheet.at_least <= applications)
}

impl FurtherSheet {
    fn columns(&self, position: usize) -> RangeFrom<u16> {
        FIRST_APPLICATION_COLUMN + (position * self.headers.len()) as u16..
    }

    /// Both rows above the values, like [`result_headings`].
    pub fn headings(&self, report: &Report) -> Vec<Cell> {
        let mut cells = vec![
            text(0, 0, MEASUREMENT_HEADER, Look::Heading),
            text(0, ROI_COLUMN, ROIS_HEADER, Look::Heading),
        ];
        let titles = application_titles(report);
        let titles = titles.into_iter().skip(self.first_application);
        for (position, title) in titles.enumerate() {
            let columns = self.columns(position);
            cells.push(text(0, columns.start, title, Look::Heading));
            let headers = columns.zip(self.headers);
            cells.extend(headers.map(|(column, header)| text(1, column, *header, Look::Heading)));
        }
        cells
    }

    pub fn rows(&self, report: &Report, measurement: &str, first_row: u32) -> Vec<Cell> {
        let mut cells = vec![text(first_row, 0, measurement, Look::Plain)];
        let rois = (first_row..).zip(&report.rois);
        cells.extend(rois.map(|(row, roi)| number(row, ROI_COLUMN, roi.0 as f64, Look::Plain)));
        let applications = report.applications.iter().skip(self.first_application);
        for (position, application) in applications.enumerate() {
            for (column, index) in self.columns(position).zip(0..self.headers.len()) {
                let values = (self.values)(report, application, index);
                let values = (first_row..).zip(values);
                cells.extend(
                    values
                        .filter_map(|(row, value)| Some(number(row, column, value?, Look::Value))),
                );
            }
        }
        cells
    }
}

/// Everything about the evaluation of one measurement, starting at
/// `first_row`. Its results start at `first_result_row` of `results_sheet`.
pub fn application_rows(
    report: &Report,
    measurement: &str,
    details: &Details,
    first_row: u32,
    results_sheet: &str,
    first_result_row: u32,
) -> Vec<Cell> {
    let labels = &details.labels;
    let mut cells = vec![
        text(first_row, 0, MEASUREMENT_HEADER, Look::Heading),
        text(first_row, 1, measurement, Look::Plain),
        // Also without content, so that they can be filled in later.
        text(first_row, ANIMAL_COLUMN - 1, "Animal", Look::Heading),
        text(first_row, ANIMAL_COLUMN, &labels.animal, Look::Plain),
        text(first_row, SLICE_COLUMN - 1, "Slice", Look::Heading),
        text(first_row, SLICE_COLUMN, &labels.slice, Look::Plain),
    ];
    let statements = [
        ("Sex", labels.sex.as_str()),
        ("Group", &labels.group),
        ("Experiment type", &labels.experiment_type),
        (VERSION_LABEL, env!("CARGO_PKG_VERSION")),
    ];
    for (column, (label, value)) in (STATEMENTS_COLUMN..).step_by(2).zip(statements) {
        cells.push(text(first_row, column, label, Look::Heading));
        cells.push(text(first_row, column + 1, value, Look::Plain));
    }
    let headings = |row: u32, headings: &[&str]| -> Vec<Cell> {
        let headings = (0..).zip(headings);
        headings
            .map(|(column, heading)| text(row, column, *heading, Look::Heading))
            .collect()
    };
    let mut row = first_row + 1;
    cells.extend(headings(row, &APPLICATIONS_HEADER));

    let last_result_row = first_result_row + report.rois.len() as u32 - 1;
    // Quotes inside of a sheet name are doubled.
    let sheet = results_sheet.replace('\'', "''");
    let average = |column: u16, result: f64| {
        let first = row_col_to_cell(first_result_row, column);
        let last = row_col_to_cell(last_result_row, column);
        let text = format!("AVERAGE('{sheet}'!{first}:{last})");
        Content::Formula { text, result }
    };
    for (index, result) in report.applications.iter().enumerate() {
        row += 1;
        let rows = result.application.rows;
        let base_column = *application_columns(index).start();
        let title = result.application.title();
        cells.push(text(row, 0, title, Look::Plain));
        cells.push(number(row, 1, rows.start() as f64, Look::Plain));
        cells.push(number(row, 2, rows.end() as f64, Look::Plain));
        cells.push(text(row, 3, row_span(&rows.baseline()), Look::Plain));
        cells.push(text(row, 4, row_span(&rows.peak()), Look::Plain));
        let amplitude = average(base_column + AMPLITUDE_OFFSET, result.mean_amplitude);
        cells.push(cell(row, 5, amplitude, Look::Value));
        if let Some(auc) = result.mean_auc {
            let auc = average(base_column + AUC_OFFSET, auc);
            cells.push(cell(row, 6, auc, Look::Value));
        }
        let treatment = result.application.treatment.trim();
        if !treatment.is_empty() {
            cells.push(text(row, 7, treatment, Look::Plain));
        }
    }

    // Below the table, each after an empty row.
    row += 2;
    cells.push(text(row, 0, RESPONSE_LIMIT_LABEL, Look::Heading));
    cells.push(number(row, 1, report.rule.limit, Look::Value));
    cells.push(text(row, 2, NOISE_FACTOR_LABEL, Look::Heading));
    cells.push(number(row, 3, report.rule.noise_factor, Look::Value));
    cells.push(text(row, 4, REFERENCE_LABEL, Look::Heading));
    cells.push(text(row, 5, reference(report), Look::Plain));
    if !report.excluded.is_empty() {
        row += 2;
        let numbers: Vec<String> = report.excluded.iter().map(|r| r.0.to_string()).collect();
        cells.push(text(row, 0, EXCLUDED_LABEL, Look::Heading));
        cells.push(text(row, 1, numbers.join(", "), Look::Plain));
    }
    if report.corrected().next().is_some() {
        row += 2;
        cells.extend(headings(row, &CORRECTIONS_HEADER));
    }
    for (application, roi, result) in report.corrected() {
        row += 1;
        cells.push(text(row, 0, application.title(), Look::Plain));
        cells.push(number(row, 1, roi.0 as f64, Look::Plain));
        cells.push(match result.correction {
            Some(Correction::Peak(peak_row)) => number(row, 2, peak_row as f64, Look::Plain),
            _ => text(row, 2, NO_RESPONSE, Look::Plain),
        });
    }
    // Last, so that everything else stays where earlier versions had it.
    let reasons = report.excluded.iter().filter_map(|roi| {
        let reason = details.reasons.get(roi)?.title()?;
        Some((*roi, reason))
    });
    let reasons: Vec<_> = reasons.collect();
    if !reasons.is_empty() {
        row += 2;
        cells.extend(headings(row, &REASONS_HEADER));
    }
    for (roi, reason) in reasons {
        row += 1;
        cells.push(text(row, 0, reason, Look::Plain));
        cells.push(number(row, 1, roi.0 as f64, Look::Plain));
    }
    cells
}

/// The reference with the name of its application, if it is the same for all.
fn reference(report: &Report) -> String {
    let title = report.reference.title();
    let index = report.reference.index(report.applications.len());
    match index.and_then(|index| report.applications.get(index)) {
        Some(application) => format!("{title}: {}", application.application.title()),
        None => format!("{title} of each ROI"),
    }
}

pub fn application_titles(report: &Report) -> Vec<String> {
    let applications = report.applications.iter();
    applications
        .map(|report| report.application.title())
        .collect()
}

fn row_span(rows: &RangeInclusive<usize>) -> String {
    format!("{}-{}", rows.start(), rows.end())
}
