//! Display texts for domain values and errors in the current language.
//!
//! Create them only when displaying, never store them: otherwise the old
//! language stays after a switch.

use crate::evaluation::{
    ApplicationNumber, ApplicationReport, BASELINE_FRAMES, EvaluationError, FrameRangeError,
    Report, RoiError,
};
use crate::tr;
use crate::workbook::{ReadError, WriteError};

pub fn frame_range_error(application: ApplicationNumber, error: &FrameRangeError) -> String {
    let reason = match error {
        FrameRangeError::InvalidStart(_) => tr!("error.invalid_start"),
        FrameRangeError::InvalidEnd(_) => tr!("error.invalid_end"),
        FrameRangeError::Empty { .. } => tr!("error.empty_range"),
    };
    tr!(
        "error.in_application",
        application = application.0,
        reason = reason
    )
}

pub fn evaluation_error(error: &EvaluationError) -> String {
    match error {
        EvaluationError::NoRois => tr!("error.no_rois"),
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
        RoiError::BaselineTooShort { .. } => {
            tr!("error.baseline_too_short", frames = BASELINE_FRAMES)
        }
        RoiError::BeyondData { available, .. } => tr!("error.beyond_data", available = available),
        RoiError::MissingValue { .. } => tr!("error.missing_value"),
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
        WriteError::OverwritesInput => tr!("error.overwrites_input"),
        WriteError::Excel(cause) => tr!("error.write_file", cause = cause),
        WriteError::Io(cause) => tr!("error.write_file", cause = cause),
    }
}

pub fn summary(report: &Report) -> String {
    tr!("results.summary", rois = report.roi_count)
}

pub fn application_result(application: &ApplicationReport) -> String {
    tr!(
        "results.application",
        application = application.number.0,
        start = application.frames.start(),
        end = application.frames.end(),
        amplitude = application.mean_amplitude : {:.2}
    )
}

#[cfg(test)]
#[path = "tests/present.rs"]
mod tests;
