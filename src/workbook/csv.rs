//! Results as text file in long format for statistics, e.g. in R: one row per
//! ROI and application. ROIs left out are included and marked.
//!
//! UTF-8 with commas, decimal points and all digits; `TRUE`, `FALSE` and `NA`
//! as R reads them. The columns are part of the file format.

use std::path::Path;

use super::EXPORT_EXTENSION;
use crate::evaluation::{ApplicationReport, Details, Report, RoiNumber, RoiResult};

pub const HEADER: &str = "measurement,animal,slice,sex,group,experiment_type,\
application,application_order,treatment,start_row,end_row,roi,f0,peak,peak_row,\
amplitude_percent,auc_percent_s,response,corrected_by_hand,\
response_limit_percent,excluded,exclusion_reason,time_to_peak_s,duration_s,\
percent_of_first,noise_percent,response_threshold_percent,noise_factor,\
reference,reference_application,percent_of_reference";
/// Columns of earlier versions. New ones only follow after them, because scripts
/// read these files.
const FORMER_HEADERS: [&str; 2] = [
    // Until version 0.7.
    "measurement,animal,slice,sex,group,experiment_type,\
application,application_order,treatment,start_row,end_row,roi,f0,peak,peak_row,\
amplitude_percent,auc_percent_s,response,corrected_by_hand,\
response_limit_percent,excluded,exclusion_reason,time_to_peak_s,duration_s,\
percent_of_first",
    // Until version 0.5.
    "measurement,animal,slice,sex,group,experiment_type,\
application,application_order,treatment,start_row,end_row,roi,f0,peak,peak_row,\
amplitude_percent,auc_percent_s,response,corrected_by_hand,\
response_limit_percent,excluded,exclusion_reason",
];
const SUFFIX: &str = "_long.csv";
const MISSING: &str = "NA";

/// Whole content of the file.
pub fn long_table(report: &Report, measurement: &str, details: &Details) -> String {
    let mut table = format!("{HEADER}\n");
    let first = report.applications.first();
    let first = first.map_or_else(Vec::new, |first| rois(report, first));
    let all: Vec<_> = report
        .applications
        .iter()
        .map(|application| rois(report, application))
        .collect();
    let references = (0..first.len()).map(|index| {
        let results: Vec<_> = all.iter().map(|rois| rois[index].2).collect();
        report.reference_of(&results)
    });
    let references: Vec<_> = references.collect();
    for application in &report.applications {
        let rois = rois(report, application).into_iter();
        for (((roi, excluded, result), (.., first)), reference) in rois.zip(&first).zip(&references)
        {
            let row = row(report, measurement, details, application, roi, result);
            let reason = details.reasons.get(&roi).filter(|_| excluded);
            let reason = text(reason.and_then(|reason| reason.title()).unwrap_or_default());
            let time_to_peak = number(result.and_then(RoiResult::time_to_peak));
            let duration = number(result.and_then(RoiResult::duration));
            let of_first = result.zip(*first);
            let of_first = number(of_first.and_then(|(result, first)| result.percent_of(first)));
            let excluded = flag(excluded);
            table.push_str(&format!(
                "{row},{excluded},{reason},{time_to_peak},{duration},{of_first},{}\n",
                further_columns(report, result, *reference)
            ));
        }
    }
    table
}

/// Columns since version 0.8.
fn further_columns(
    report: &Report,
    result: Option<&RoiResult>,
    reference: Option<(&ApplicationReport, f64)>,
) -> String {
    let application = reference.map(|(application, _)| application.application.title());
    let compared = result.zip(reference);
    [
        number(result.map(RoiResult::noise_percent)),
        number(result.map(|result| result.threshold)),
        number(Some(report.rule.noise_factor)),
        text(report.reference.title()),
        text(&application.unwrap_or_default()),
        number(compared.map(|(result, (_, amplitude))| 100.0 * result.amplitude / amplitude)),
    ]
    .join(",")
}

/// All ROIs in the order of their numbers, with whether they were left out.
fn rois<'a>(
    report: &'a Report,
    application: &'a ApplicationReport,
) -> Vec<(RoiNumber, bool, Option<&'a RoiResult>)> {
    let included = report.rois.iter().zip(&application.results);
    let excluded = report.excluded.iter().zip(&application.excluded);
    let mut rois: Vec<_> = included
        .map(|(roi, result)| (*roi, false, Some(result)))
        .chain(excluded.map(|(roi, result)| (*roi, true, result.as_ref())))
        .collect();
    rois.sort_by_key(|(roi, ..)| *roi);
    rois
}

/// All columns before the exclusion.
fn row(
    report: &Report,
    measurement: &str,
    details: &Details,
    application: &ApplicationReport,
    roi: RoiNumber,
    result: Option<&RoiResult>,
) -> String {
    let labels = &details.labels;
    let rows = application.application.rows;
    let value = |value: fn(&RoiResult) -> f64| number(result.map(value));
    [
        text(measurement),
        text(&labels.animal),
        text(&labels.slice),
        text(&labels.sex),
        text(&labels.group),
        text(&labels.experiment_type),
        text(&application.application.title()),
        application.application.number.0.to_string(),
        text(&application.application.treatment),
        rows.start().to_string(),
        rows.end().to_string(),
        roi.0.to_string(),
        value(|result| result.baseline),
        value(|result| result.peak),
        or_missing(result.and_then(|result| result.peak_row)),
        value(|result| result.amplitude),
        number(result.and_then(RoiResult::auc)),
        or_missing(result.map(|result| flag(result.responds()))),
        or_missing(result.map(|result| flag(result.correction.is_some()))),
        number(Some(report.rule.limit)),
    ]
    .join(",")
}

/// Quoted if needed; an empty text is a missing value.
fn text(text: &str) -> String {
    match text.trim() {
        "" => MISSING.to_owned(),
        text if text.contains([',', '"', '\n', '\r']) => {
            format!("\"{}\"", text.replace('"', "\"\""))
        }
        text => text.to_owned(),
    }
}

/// With as many digits as needed to read exactly the same number again.
fn number(number: Option<f64>) -> String {
    or_missing(number.filter(|number| number.is_finite()))
}

fn or_missing(value: Option<impl ToString>) -> String {
    value.map_or_else(|| MISSING.to_owned(), |value| value.to_string())
}

fn flag(value: bool) -> &'static str {
    if value { "TRUE" } else { "FALSE" }
}

/// Name of the file beside the Excel file `workbook`. Measurements added to it
/// got their own file with their name until version 0.6.
pub fn file_name(workbook: &str, added: Option<&str>) -> String {
    let path = Path::new(workbook);
    let extension = path.extension().unwrap_or_default();
    let name = match path.file_stem() {
        Some(stem) if extension.eq_ignore_ascii_case(EXPORT_EXTENSION) => stem.to_string_lossy(),
        _ => workbook.into(),
    };
    match added {
        Some(measurement) => format!("{name}_{measurement}{SUFFIX}"),
        None => format!("{name}{SUFFIX}"),
    }
}

/// Also of earlier versions.
fn is_header(line: &str) -> bool {
    line == HEADER || FORMER_HEADERS.contains(&line)
}

/// Whether the content is a file of this program.
pub fn is_long_table(content: &str) -> bool {
    content.lines().next().is_some_and(is_header)
}

/// Whether the content is a file of this program for this measurement alone.
pub fn contains_only(content: &str, measurement: &str) -> bool {
    let mut rows = records(content).skip(1).peekable();
    let first = first_column(measurement);
    is_long_table(content) && rows.peek().is_some() && rows.all(|row| row.starts_with(&first))
}

/// Content of a file with the rows of `table` below its own; those of the same
/// measurement are replaced. Rows of earlier versions get the columns they do
/// not have yet, without values. `None` if the file is not of this program.
pub fn extended(content: &str, measurement: &str, table: &str) -> Option<String> {
    let header = content.lines().next().filter(|line| is_header(line))?;
    let columns = |header: &str| header.split(',').count();
    let padding = format!(",{MISSING}").repeat(columns(HEADER) - columns(header));
    let first = first_column(measurement);
    let mut extended = format!("{HEADER}\n");
    let rows = records(content).skip(1);
    for row in rows.filter(|row| !row.is_empty() && !row.starts_with(&first)) {
        extended.push_str(&format!("{row}{padding}\n"));
    }
    extended.extend(records(table).skip(1).map(|row| format!("{row}\n")));
    Some(extended)
}

fn first_column(measurement: &str) -> String {
    format!("{},", text(measurement))
}

/// Rows without their line ends. A line end between quotes belongs to a text.
fn records(content: &str) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    let records = content.split_terminator(move |character| {
        quoted ^= character == '"';
        character == '\n' && !quoted
    });
    records.map(|record| record.strip_suffix('\r').unwrap_or(record))
}

#[cfg(test)]
#[path = "../tests/csv.rs"]
mod tests;
