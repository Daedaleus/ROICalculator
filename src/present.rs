//! Display texts for domain values and errors in the current language.
//!
//! Create them only when displaying, never store them: otherwise the old
//! language stays after a switch.

use crate::evaluation::{
    Application, ApplicationNumber, ApplicationReport, BASELINE_ROWS, EvaluationError,
    ExclusionReason, Report, RoiError, RoiResult, RowRange, RowRangeError,
};
use crate::figure::FigureError;
use crate::tr;
use crate::workbook::{ReadError, WriteError};

pub fn row_range_error(application: ApplicationNumber, error: &RowRangeError) -> String {
    let reason = match error {
        RowRangeError::InvalidStart(_) => tr!("error.invalid_start"),
        RowRangeError::InvalidEnd(_) => tr!("error.invalid_end"),
        RowRangeError::EndBeforeStart { .. } => tr!("error.end_before_start"),
        RowRangeError::BaselineTooShort { .. } => tr!(
            "error.baseline_too_short",
            first = RowRange::MIN_START,
            rows = BASELINE_ROWS
        ),
    };
    tr!(
        "error.in_application",
        application = application.0,
        reason = reason
    )
}

pub fn evaluation_error(error: &EvaluationError) -> String {
    match error {
        EvaluationError::NoRois => tr!("error.no_included_rois"),
        EvaluationError::Roi {
            application,
            roi,
            source,
        } => tr!(
            "error.in_roi",
            application = application.0,
            roi = roi.0,
            reason = roi_error(source)
        ),
    }
}

fn roi_error(error: &RoiError) -> String {
    match error {
        RoiError::BeyondData { last_row } => tr!("error.beyond_data", row = last_row),
        RoiError::MissingValue { row } => tr!("error.missing_value", row = row),
        RoiError::ZeroBaseline => tr!("error.zero_baseline"),
    }
}

pub fn read_error(error: &ReadError) -> String {
    match error {
        ReadError::Excel(cause) => tr!("error.read_file", cause = cause),
        ReadError::Io(cause) => tr!("error.read_file", cause = cause),
        ReadError::Biff2(cause) => tr!("error.read_file", cause = cause),
        ReadError::NoSheet | ReadError::NoRois => tr!("error.no_rois"),
    }
}

pub fn write_error(error: &WriteError) -> String {
    match error {
        WriteError::Extend(cause) => tr!("error.extend", cause = cause),
        WriteError::OtherColumns => tr!("error.other_columns"),
        WriteError::AlreadyContained { measurement } => {
            tr!("error.already_contained", measurement = measurement)
        }
        WriteError::OtherTable { path } => tr!("error.other_table", file = path.display()),
        WriteError::OverwritesInput => tr!("error.overwrites_input"),
        WriteError::Excel(cause) => tr!("error.write_file", cause = cause),
        WriteError::Io(cause) => tr!("error.write_file", cause = cause),
    }
}

pub fn figure_error(error: &FigureError) -> String {
    match error {
        FigureError::UnknownFormat => tr!("error.unknown_image_format"),
        FigureError::ScaleBarSize => tr!("error.scale_bar_size"),
        FigureError::Draw(cause) => tr!("error.write_file", cause = cause),
        FigureError::Io(cause) => tr!("error.write_file", cause = cause),
    }
}

pub fn exclusion_reason(reason: Option<&ExclusionReason>) -> String {
    match reason {
        None => tr!("exclusion.none"),
        Some(ExclusionReason::AmbiguousPeak) => tr!("exclusion.ambiguous_peak"),
        Some(ExclusionReason::NoClearResponse) => tr!("exclusion.no_clear_response"),
        Some(ExclusionReason::ActivityOutside) => tr!("exclusion.activity_outside"),
        Some(ExclusionReason::Other(_)) => tr!("exclusion.other"),
    }
}

pub fn summary(report: &Report) -> String {
    tr!(
        "results.summary",
        rois = report.rois.len(),
        excluded = report.excluded.len(),
        corrected = report.corrected().count()
    )
}

/// Name of an application, or its number if it has none.
pub fn application_name(application: &Application) -> String {
    match application.name.trim() {
        "" => tr!("application.unnamed", application = application.number.0),
        name => name.to_owned(),
    }
}

/// Result of one ROI, to check its peak.
pub fn roi_result(application: &Application, result: &RoiResult) -> String {
    let application = application_name(application);
    let text = match result.peak_row {
        Some(row) => {
            let text = tr!(
                "results.roi",
                application = application,
                peak = result.peak : {:.1},
                row = row,
                baseline = result.baseline : {:.1},
                amplitude = result.amplitude : {:.1}
            );
            match result.area.zip(result.auc()) {
                Some((area, auc)) => tr!(
                    "results.with_auc_rows",
                    result = text,
                    auc = auc : {:.0},
                    area = area.area : {:.0},
                    start = area.start.row,
                    end = area.end.row
                ),
                None => text,
            }
        }
        None => tr!(
            "results.no_response",
            application = application,
            baseline = result.baseline : {:.1}
        ),
    };
    match result.correction {
        Some(_) => tr!("results.corrected", result = text),
        None => text,
    }
}

pub fn application_result(report: &ApplicationReport) -> String {
    let text = tr!(
        "results.application",
        application = application_name(&report.application),
        start = report.application.rows.start(),
        end = report.application.rows.end(),
        amplitude = report.mean_amplitude : {:.1}
    );
    let error = report
        .amplitudes()
        .and_then(|amplitudes| amplitudes.error());
    let text = match error {
        Some(error) => tr!("results.with_error", result = text, error = error : {:.1}),
        None => text,
    };
    let text = match report.mean_auc {
        Some(auc) => tr!("results.with_auc", result = text, auc = auc : {:.0}),
        None => text,
    };
    tr!(
        "results.with_responding",
        result = text,
        responding = report.responding(),
        rois = report.results.len()
    )
}

#[cfg(test)]
#[path = "tests/present.rs"]
mod tests;
