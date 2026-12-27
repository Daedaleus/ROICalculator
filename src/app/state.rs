//! Inputs and results shown on the page.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::chart::Chart;
use super::worker::Message;
use crate::evaluation::{
    Application, ApplicationNumber, Correction, Corrections, Details, EvaluationError,
    ExclusionReason, Labels, Measurement, Report, Roi, RoiNumber, RoiResult, RowRange,
    RowRangeError, evaluate,
};
use crate::figure::FigureError;
use crate::saved::{ApplicationInput, SavedEvaluation, SavedEvaluations};
use crate::settings::Settings;
use crate::workbook::{ReadError, WriteError};
use crate::{present, tr};

pub const MAX_APPLICATIONS: usize = 20;

fn application(
    input: &ApplicationInput,
    number: ApplicationNumber,
) -> Result<Application, RowRangeError> {
    Ok(Application {
        number,
        name: input.name.clone(),
        treatment: input.treatment.clone(),
        rows: RowRange::parse(&input.start, &input.end)?,
    })
}

#[derive(Debug)]
pub enum Failure {
    Dialog(native_dialog::Error),
    RowRange(ApplicationNumber, RowRangeError),
    Read(ReadError),
    Evaluation(EvaluationError),
    Write(WriteError),
    Figure(FigureError),
    /// The ROI has gaps in the rows of the first application.
    NoSignal,
    WorkerStopped,
}

impl Failure {
    pub fn user_text(&self) -> String {
        match self {
            Failure::Dialog(cause) => tr!("error.dialog", cause = cause),
            Failure::RowRange(application, error) => present::row_range_error(*application, error),
            Failure::Read(error) => present::read_error(error),
            Failure::Evaluation(error) => present::evaluation_error(error),
            Failure::Write(error) => present::write_error(error),
            Failure::Figure(error) => present::figure_error(error),
            Failure::NoSignal => tr!("error.no_signal"),
            Failure::WorkerStopped => tr!("error.worker_stopped"),
        }
    }
}

/// Choice of the ROI that stands out in the chart.
#[derive(Debug, Clone, Copy)]
pub enum Focus {
    Off,
    Roi(RoiNumber),
    Previous,
    Next,
}

/// A loaded table with the decisions of the user.
pub struct Loaded {
    pub file: PathBuf,
    pub measurement: Measurement,
    pub excluded: BTreeSet<RoiNumber>,
    pub corrections: Corrections,
    pub details: Details,
    /// The inputs come from an earlier evaluation.
    pub restored: bool,
    /// ROI that stands out in the chart; may be an excluded one.
    pub focused: Option<RoiNumber>,
    /// Prepared lines, renewed when the selection changes.
    pub chart: Chart,
}

impl Loaded {
    fn new(file: PathBuf, measurement: Measurement, saved: Option<SavedEvaluation>) -> Self {
        let restored = saved.is_some();
        let saved = saved.unwrap_or_default();
        let chart = Chart::new(&measurement, &saved.excluded);
        Self {
            file,
            measurement,
            excluded: saved.excluded,
            corrections: saved.corrections,
            details: Details {
                labels: saved.labels,
                reasons: saved.exclusion_reasons,
            },
            restored,
            focused: None,
            chart,
        }
    }

    pub fn focused_roi(&self) -> Option<&Roi> {
        let number = self.focused?;
        self.measurement.rois.iter().find(|r| r.number == number)
    }

    /// Previous and next go round, starting at the last or first ROI.
    fn focus(&mut self, focus: Focus) {
        let rois = &self.measurement.rois;
        let current = rois.iter().position(|r| Some(r.number) == self.focused);
        let last = rois.len() - 1;
        let index = match focus {
            Focus::Off => {
                self.focused = None;
                return;
            }
            Focus::Roi(number) => {
                self.focused = Some(number);
                return;
            }
            Focus::Previous => current.map_or(last, |i| i.checked_sub(1).unwrap_or(last)),
            Focus::Next => current.map_or(0, |i| if i == last { 0 } else { i + 1 }),
        };
        self.focused = Some(rois[index].number);
    }
}

pub struct State {
    loaded: Option<Loaded>,
    inputs: Vec<ApplicationInput>,
    report: Option<Report>,
    /// Files of the last export.
    exported: Vec<PathBuf>,
    failure: Option<Failure>,
    busy: bool,
    saved: SavedEvaluations,
    /// Application whose rows are being set in the chart.
    placing: Option<ApplicationNumber>,
    /// See [`Report::response_limit`]; kept in the settings.
    response_limit: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::new(
            SavedEvaluations::default(),
            Settings::default().response_limit,
        )
    }
}

impl State {
    /// State with the evaluations of earlier sessions.
    pub fn new(saved: SavedEvaluations, response_limit: f64) -> Self {
        Self {
            loaded: None,
            inputs: vec![ApplicationInput::default()],
            report: None,
            exported: Vec::new(),
            failure: None,
            busy: false,
            saved,
            placing: None,
            response_limit,
        }
    }

    pub fn loaded(&self) -> Option<&Loaded> {
        self.loaded.as_ref()
    }

    pub fn labels_mut(&mut self) -> Option<&mut Labels> {
        self.loaded
            .as_mut()
            .map(|loaded| &mut loaded.details.labels)
    }

    pub fn inputs(&self) -> &[ApplicationInput] {
        &self.inputs
    }

    pub fn inputs_mut(&mut self) -> &mut [ApplicationInput] {
        &mut self.inputs
    }

    pub fn report(&self) -> Option<&Report> {
        self.report.as_ref()
    }

    pub fn exported(&self) -> &[PathBuf] {
        &self.exported
    }

    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    /// Closes the table; its evaluation can be continued after loading it
    /// again.
    pub fn reset(&mut self) {
        self.remember();
        *self = Self::new(std::mem::take(&mut self.saved), self.response_limit);
    }

    /// All evaluations including the current one.
    pub fn saved(&mut self) -> &SavedEvaluations {
        self.remember();
        &self.saved
    }

    pub fn set_response_limit(&mut self, limit: f64) {
        self.response_limit = limit;
        self.discard_results();
    }

    fn remember(&mut self) {
        if let Some(loaded) = &self.loaded {
            let evaluation = SavedEvaluation {
                applications: self.inputs.clone(),
                excluded: loaded.excluded.clone(),
                corrections: loaded.corrections.clone(),
                labels: loaded.details.labels.clone(),
                exclusion_reasons: loaded.details.reasons.clone(),
            };
            self.saved
                .store(loaded.measurement.fingerprint(), evaluation);
        }
    }

    /// Starts the evaluation of the loaded table from the beginning.
    pub fn start_over(&mut self) {
        self.inputs = vec![ApplicationInput::default()];
        self.placing = None;
        if let Some(loaded) = &mut self.loaded {
            loaded.corrections = Corrections::default();
            loaded.details = Details::default();
            loaded.restored = false;
        }
        self.include_all(true);
    }

    pub fn set_application_count(&mut self, count: usize) {
        self.inputs.resize(count, ApplicationInput::default());
        self.placing = None;
        if let Some(loaded) = &mut self.loaded {
            loaded.corrections.truncate(ApplicationNumber(count));
        }
        self.discard_results();
    }

    /// Leaves a ROI out or takes it in again.
    pub fn toggle_roi(&mut self, roi: RoiNumber) {
        if let Some(loaded) = &mut self.loaded {
            if loaded.excluded.remove(&roi) {
                loaded.details.reasons.remove(&roi);
            } else {
                loaded.excluded.insert(roi);
            }
            loaded.chart = Chart::new(&loaded.measurement, &loaded.excluded);
        }
        self.discard_results();
    }

    /// Takes all ROIs in or leaves all out.
    pub fn include_all(&mut self, included: bool) {
        if let Some(loaded) = &mut self.loaded {
            if included {
                loaded.details.reasons.clear();
            }
            loaded.excluded = if included {
                BTreeSet::new()
            } else {
                loaded.measurement.rois.iter().map(|r| r.number).collect()
            };
            loaded.chart = Chart::new(&loaded.measurement, &loaded.excluded);
        }
        self.discard_results();
    }

    /// States why a ROI was left out. Results stay: they do not depend on it.
    pub fn set_reason(&mut self, roi: RoiNumber, reason: Option<ExclusionReason>) {
        if let Some(loaded) = &mut self.loaded {
            let reasons = &mut loaded.details.reasons;
            match reason {
                Some(reason) => reasons.insert(roi, reason),
                None => reasons.remove(&roi),
            };
        }
    }

    /// Corrects the peak of the focused ROI; `None` returns to the automatic
    /// one.
    pub fn correct(&mut self, application: ApplicationNumber, correction: Option<Correction>) {
        if let Some(loaded) = &mut self.loaded
            && let Some(roi) = loaded.focused
        {
            loaded.corrections.set(application, roi, correction);
        }
        self.discard_results();
    }

    pub fn set_rows(&mut self, application: ApplicationNumber, rows: RowRange) {
        if let Some(input) = self.inputs.get_mut(application.0 - 1) {
            input.start = rows.start().to_string();
            input.end = rows.end().to_string();
        }
        self.discard_results();
    }

    /// The next click or drag in the chart sets the rows of the application;
    /// choosing the same one again cancels this.
    pub fn choose_placing(&mut self, application: ApplicationNumber) {
        self.placing = (self.placing != Some(application)).then_some(application);
    }

    pub fn placing(&self) -> Option<ApplicationNumber> {
        self.placing
    }

    /// `None` keeps the rows already set while dragging.
    pub fn finish_placing(&mut self, rows: Option<RowRange>) {
        if let (Some(application), Some(rows)) = (self.placing.take(), rows) {
            self.set_rows(application, rows);
        }
    }

    pub fn focus(&mut self, focus: Focus) {
        if let Some(loaded) = &mut self.loaded {
            loaded.focus(focus);
        }
    }

    /// Results of the focused ROI for all applications with complete rows.
    pub fn focused_results(&self) -> Vec<(Application, RoiResult)> {
        let Some(loaded) = &self.loaded else {
            return Vec::new();
        };
        let Some(roi) = loaded.focused_roi() else {
            return Vec::new();
        };
        (1..)
            .zip(&self.inputs)
            .filter_map(|(number, input)| {
                let application = application(input, ApplicationNumber(number)).ok()?;
                let correction = loaded.corrections.get(application.number, roi.number);
                let times = &loaded.measurement.times;
                let result =
                    roi.evaluate_with(application.rows, times, self.response_limit, correction);
                Some((application, result.ok()?))
            })
            .collect()
    }

    /// Results no longer match changed inputs.
    pub fn discard_results(&mut self) {
        self.report = None;
        self.exported.clear();
        self.failure = None;
    }

    fn applications(&self) -> Result<Vec<Application>, Failure> {
        self.inputs
            .iter()
            .zip(1..)
            .map(|(input, number)| {
                let number = ApplicationNumber(number);
                application(input, number).map_err(|error| Failure::RowRange(number, error))
            })
            .collect()
    }

    /// Ranges that are already complete, to mark them in the chart.
    pub fn valid_rows(&self) -> impl Iterator<Item = (ApplicationNumber, RowRange)> {
        (1..).zip(&self.inputs).filter_map(|(number, input)| {
            let rows = RowRange::parse(&input.start, &input.end).ok()?;
            Some((ApplicationNumber(number), rows))
        })
    }

    /// Fast enough for the interface thread: a few sums per ROI.
    pub fn evaluate(&mut self) {
        self.discard_results();
        let Some(loaded) = &self.loaded else {
            return;
        };
        let report = self.applications().and_then(|applications| {
            evaluate(
                &loaded.measurement,
                &loaded.excluded,
                &loaded.corrections,
                self.response_limit,
                &applications,
            )
            .map_err(Failure::Evaluation)
        });
        match report {
            Ok(report) => self.report = Some(report),
            Err(failure) => self.fail(failure),
        }
    }

    pub fn begin_job(&mut self) {
        self.busy = true;
        self.exported.clear();
        self.failure = None;
    }

    pub fn fail(&mut self, failure: Failure) {
        log::error!("{failure:?}");
        self.busy = false;
        self.exported.clear();
        self.failure = Some(failure);
    }

    /// Takes over the result of a finished job.
    pub fn apply(&mut self, message: Message) {
        self.busy = false;
        match message {
            Message::Loaded(Ok((file, measurement))) => {
                self.discard_results();
                self.remember();
                self.placing = None;
                let saved = self.saved.get(measurement.fingerprint()).cloned();
                // Without saved ones the inputs stay: measurements in a row
                // often have the same applications.
                if let Some(saved) = &saved {
                    self.inputs = saved.applications.clone();
                }
                self.loaded = Some(Loaded::new(file, measurement, saved));
            }
            Message::Exported(Ok(files)) => self.exported = files,
            Message::Loaded(Err(failure)) | Message::Exported(Err(failure)) => self.fail(failure),
        }
    }
}

#[cfg(test)]
#[path = "../tests/state.rs"]
mod tests;
