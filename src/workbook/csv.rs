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
percent_of_first";
/// Columns until version 0.5. New ones only follow after them, because scripts
/// read these files.
const FORMER_HEADERS: [&str; 1] = ["measurement,animal,slice,sex,group,experiment_type,\
application,application_order,treatment,start_row,end_row,roi,f0,peak,peak_row,\
amplitude_percent,auc_percent_s,response,corrected_by_hand,\
response_limit_percent,excluded,exclusion_reason"];
const SUFFIX: &str = "_long.csv";
const MISSING: &str = "NA";

/// Whole content of the file.
pub fn long_table(report: &Report, measurement: &str, details: &Details) -> String {
    let mut table = format!("{HEADER}\n");
    let first = report.applications.first();
    let first = first.map_or_else(Vec::new, |first| rois(report, first));
    for application in &report.applications {
        for ((roi, excluded, result), (.., first)) in
            rois(report, application).into_iter().zip(&first)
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
                "{row},{excluded},{reason},{time_to_peak},{duration},{of_first}\n"
            ));
        }
    }
    table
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
        number(Some(report.response_limit)),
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
/// later get their own file with their name.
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

/// Whether the content is a file of this program for the same measurement.
pub fn is_same_measurement(content: &str, measurement: &str) -> bool {
    let mut lines = content.lines();
    let first = format!("{},", text(measurement));
    lines.next().is_some_and(is_header) && lines.next().is_some_and(|line| line.starts_with(&first))
}

#[cfg(test)]
#[path = "../tests/csv.rs"]
mod tests;
