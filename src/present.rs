//! Display texts for domain values and errors in the current language.
//!
//! Create them only when displaying, never store them: otherwise the old
//! language stays after a switch.

use crate::evaluation::{
    Application, ApplicationNumber, ApplicationReport, BASELINE_ROWS, EvaluationError,
    ExclusionReason, Labels, Reference, Report, RoiError, RoiNumber, RoiResult, RowRange,
    RowRangeError, Statistics,
};
use crate::figure::FigureError;
use crate::overview::{Category, Comparison, Group, Level, Measure};
use crate::saved::ApplicationInput;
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
        Some(other) => match other.title() {
            Some(text) => text.to_owned(),
            None => tr!("exclusion.other"),
        },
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
    name_or_number(&application.name, application.number)
}

fn name_or_number(name: &str, number: ApplicationNumber) -> String {
    match name.trim() {
        "" => tr!("application.unnamed", application = number.0),
        name => name.to_owned(),
    }
}

fn with_treatment(name: String, treatment: &str) -> String {
    match treatment.trim() {
        "" => name,
        treatment => format!("{name}, {treatment}"),
    }
}

/// Name of an application with its treatment.
pub fn application_title(application: &Application) -> String {
    with_treatment(application_name(application), &application.treatment)
}

/// Like [`application_title`], for inputs that may not be complete.
pub fn input_name(number: ApplicationNumber, input: &ApplicationInput) -> String {
    with_treatment(name_or_number(&input.name, number), &input.treatment)
}

/// What the user stated about a measurement, in short.
pub fn labels(labels: &Labels) -> String {
    let slice = match labels.slice.trim() {
        "" => String::new(),
        slice => tr!("saved.slice", slice = slice),
    };
    let parts = [&labels.animal, &slice, &labels.group, &labels.sex];
    let parts = parts.map(|part| part.trim());
    let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(" · ")
}

/// Result of a ROI in a few letters: how strong it reacts to the first
/// application, or to how many if it does not react to all.
pub fn roi_note<'a>(
    roi: RoiNumber,
    applications: impl Iterator<Item = &'a ApplicationReport>,
    rois: &[RoiNumber],
) -> String {
    let Some(index) = rois.iter().position(|number| *number == roi) else {
        return tr!("exclusion.short");
    };
    let results = applications.filter_map(|report| report.results.get(index));
    let results: Vec<&RoiResult> = results.collect();
    let responding = results.iter().filter(|result| result.responds()).count();
    match results.first() {
        None => String::new(),
        Some(first) if responding == results.len() => {
            tr!("chart.amplitude", amplitude = first.amplitude : {:.0})
        }
        Some(_) => tr!(
            "results.responding_short",
            responding = responding,
            all = results.len()
        ),
    }
}

pub fn category(category: Category) -> String {
    match category {
        Category::Group => tr!("overview.group"),
        Category::Sex => tr!("overview.sex"),
        Category::ExperimentType => tr!("overview.experiment_type"),
    }
}

pub fn measure(measure: Measure) -> String {
    match measure {
        Measure::Amplitude => "norm Amp".to_owned(),
        Measure::OfFirst => tr!("overview.of_first"),
    }
}

pub fn level(level: Level) -> String {
    match level {
        Level::Cells => tr!("overview.cells"),
        Level::Slices => tr!("overview.slices"),
        Level::Animals => tr!("overview.animals"),
    }
}

/// Name of an application in several measurements.
pub fn comparison_title(comparison: &Comparison) -> String {
    let number = ApplicationNumber(comparison.number);
    with_treatment(
        name_or_number(&comparison.name, number),
        &comparison.treatment,
    )
}

pub fn group_name(group: &Group) -> String {
    match group.name.as_str() {
        "" => tr!("overview.no_group"),
        name => name.to_owned(),
    }
}

/// Peak, base and area of a ROI on one line.
pub fn roi_details(result: &RoiResult) -> String {
    let baseline = tr!(
        "results.base",
        baseline = result.baseline : {:.1},
        noise = result.noise : {:.1}
    );
    let text = match (result.peak_row, result.auc()) {
        (Some(row), Some(auc)) => tr!(
            "results.details_with_auc",
            row = row,
            base = baseline,
            auc = auc : {:.0}
        ),
        (Some(row), None) => tr!("results.details", row = row, base = baseline),
        (None, _) => tr!("results.details_no_response", base = baseline),
    };
    match result.correction {
        Some(_) => tr!("results.corrected", result = text),
        None => text,
    }
}

/// Noise of a ROI, and where a response begins.
pub fn threshold(result: &RoiResult) -> String {
    tr!(
        "results.threshold",
        noise = result.noise_percent() : {:.1},
        level = result.threshold_level() : {:.1},
        rise = result.threshold : {:.1}
    )
}

pub fn reference(reference: Reference, report: &Report) -> String {
    match reference {
        Reference::First => tr!("compared.first"),
        Reference::Last => tr!("compared.last"),
        Reference::Largest => tr!("compared.largest"),
        Reference::Application(_) => {
            let index = reference.index(report.applications.len()).unwrap_or(0);
            let application = report.applications.get(index);
            application.map_or_else(String::new, |a| application_title(&a.application))
        }
    }
}

/// When the peak of a ROI comes and how long it lasts; empty without times or
/// without a response.
pub fn roi_timing(result: &RoiResult) -> String {
    timing(result.time_to_peak(), result.duration())
}

/// Mean times of the ROIs that respond.
pub fn mean_timing(report: &ApplicationReport) -> String {
    let mean = |values: Option<Statistics>| values.map(|values| values.mean);
    let text = timing(mean(report.times_to_peak()), mean(report.durations()));
    match text.as_str() {
        "" => text,
        text => tr!("results.mean_timing", timing = text),
    }
}

fn timing(time_to_peak: Option<f64>, duration: Option<f64>) -> String {
    match (time_to_peak, duration) {
        (Some(peak), Some(duration)) => tr!(
            "results.timing",
            peak = peak : {:.0},
            duration = duration : {:.0}
        ),
        (Some(peak), None) => tr!("results.time_to_peak", peak = peak : {:.0}),
        (None, _) => String::new(),
    }
}

/// Mean amplitude of the evaluated ROIs with its standard error.
pub fn mean_amplitude(report: &ApplicationReport) -> String {
    let error = report.amplitudes().and_then(|values| values.error());
    match error {
        Some(error) => tr!(
            "results.mean_with_error",
            amplitude = report.mean_amplitude : {:.1},
            error = error : {:.1}
        ),
        None => tr!("results.mean", amplitude = report.mean_amplitude : {:.1}),
    }
}

pub fn responding(report: &ApplicationReport) -> String {
    tr!(
        "results.responding",
        responding = report.responding(),
        rois = report.results.len()
    )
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
