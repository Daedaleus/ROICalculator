//! Inputs and results shown on the page.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::chart::{Chart, Sparkline};
use super::history::{Decisions, History};
use super::worker::Message;
use crate::evaluation::{
    Application, ApplicationNumber, ApplicationReport, Correction, Corrections, Details,
    EvaluationError, ExclusionReason, Fingerprint, Labels, Measurement, Reference, Report,
    ResponseRule, Roi, RoiNumber, RoiResult, RowRange, RowRangeError, evaluate,
};
use crate::figure::FigureError;
use crate::overview::Selection;
use crate::saved::{ApplicationInput, SavedEvaluation, SavedEvaluations, SavedResults, Source};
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
    /// Amplitudes of the last evaluation, if noise did not count in it yet.
    former_amplitudes: Option<Vec<Vec<f64>>>,
    /// ROI that stands out in the chart; may be an excluded one.
    pub focused: RoiNumber,
    /// Prepared lines, renewed when the selection changes.
    pub chart: Chart,
    /// One per ROI, for the list.
    pub sparklines: Vec<Sparkline>,
    /// See [`Source::exported`].
    exported: bool,
    /// Starts with the first [`State::track`].
    history: Option<History>,
}

impl Loaded {
    fn new(file: PathBuf, measurement: Measurement, saved: Option<SavedEvaluation>) -> Self {
        let restored = saved.is_some();
        let former = saved.as_ref().and_then(|saved| saved.results.as_ref());
        let former = former.filter(|results| results.noise_factor.is_none());
        let former_amplitudes = former.map(|results| results.amplitudes.clone());
        let saved = saved.unwrap_or_default();
        let chart = Chart::new(&measurement, &saved.excluded);
        // A table without ROIs is not loaded.
        let focused = measurement.rois.first().map_or(RoiNumber(1), |r| r.number);
        Self {
            file,
            excluded: saved.excluded,
            corrections: saved.corrections,
            details: Details {
                labels: saved.labels,
                reasons: saved.exclusion_reasons,
            },
            restored,
            former_amplitudes,
            focused,
            chart,
            sparklines: measurement.rois.iter().map(Sparkline::new).collect(),
            exported: saved.source.is_some_and(|source| source.exported),
            history: None,
            measurement,
        }
    }

    pub fn focused_roi(&self) -> Option<&Roi> {
        let mut rois = self.measurement.rois.iter();
        rois.find(|r| r.number == self.focused)
    }

    /// Previous and next go round, starting at the last or first ROI.
    fn focus(&mut self, focus: Focus) {
        let rois = &self.measurement.rois;
        let current = rois.iter().position(|r| r.number == self.focused);
        let last = rois.len() - 1;
        let index = match focus {
            Focus::Roi(number) => {
                self.focused = number;
                return;
            }
            Focus::Previous => current.map_or(last, |i| i.checked_sub(1).unwrap_or(last)),
            Focus::Next => current.map_or(0, |i| if i == last { 0 } else { i + 1 }),
        };
        self.focused = rois[index].number;
    }
}

pub struct State {
    loaded: Option<Loaded>,
    inputs: Vec<ApplicationInput>,
    /// One per application, always up to date with the inputs. Empty without a
    /// table.
    results: Vec<Result<ApplicationReport, Failure>>,
    /// All of them, if every application could be evaluated.
    report: Option<Report>,
    /// The page to save results is open.
    exporting: bool,
    /// The page to compare all measurements is open.
    comparing: bool,
    /// The open measurement was taken out of the list and is not stored again.
    forgotten: bool,
    pub selection: Selection,
    /// What the chart shows beside the focused ROI.
    pub visible: Visible,
    /// Files of the last export.
    exported: Vec<PathBuf>,
    failure: Option<Failure>,
    busy: bool,
    saved: SavedEvaluations,
    /// Application whose rows are being set in the chart.
    placing: Option<ApplicationNumber>,
    /// Of the open measurement. Its limit is the same for all, the factor is
    /// saved with each evaluation.
    rule: ResponseRule,
    /// For measurements without a saved one.
    default_noise_factor: f64,
    reference: Reference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visible {
    pub others: bool,
    pub mean: bool,
}

/// Page of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Start,
    Review,
    Export,
    /// All measurements compared.
    Overview,
}

impl Default for State {
    fn default() -> Self {
        Self::new(SavedEvaluations::default(), Settings::default().rule())
    }
}

impl State {
    /// State with the evaluations of earlier sessions.
    pub fn new(saved: SavedEvaluations, rule: ResponseRule) -> Self {
        Self {
            loaded: None,
            inputs: vec![ApplicationInput::default()],
            results: Vec::new(),
            report: None,
            exporting: false,
            comparing: false,
            forgotten: false,
            selection: Selection::default(),
            visible: Visible {
                others: true,
                mean: true,
            },
            exported: Vec::new(),
            failure: None,
            busy: false,
            saved,
            placing: None,
            rule,
            default_noise_factor: rule.noise_factor,
            reference: Reference::default(),
        }
    }

    pub fn loaded(&self) -> Option<&Loaded> {
        self.loaded.as_ref()
    }

    pub fn page(&self) -> Page {
        match self.loaded {
            None if self.comparing => Page::Overview,
            None => Page::Start,
            Some(_) if self.exporting => Page::Export,
            Some(_) => Page::Review,
        }
    }

    /// Opens or leaves the page to save results.
    pub fn set_exporting(&mut self, exporting: bool) {
        self.exporting = exporting && self.report.is_some();
        self.placing = None;
        self.exported.clear();
        self.failure = None;
    }

    /// Opens or leaves the page to compare all measurements.
    pub fn set_comparing(&mut self, comparing: bool) {
        self.comparing = comparing;
        self.failure = None;
    }

    pub fn set_compared(&mut self, measurement: Fingerprint, compared: bool) {
        self.saved.set_compared(measurement, compared);
    }

    /// Whether all measurements take part in the comparison.
    pub fn set_all_compared(&mut self, compared: bool) {
        self.saved.set_all_compared(compared);
    }

    /// Takes the measurement out of the list of earlier evaluations. The
    /// measured values stay; the one that is open is only forgotten when it is
    /// closed.
    pub fn forget(&mut self, measurement: Fingerprint) {
        self.saved.forget(measurement);
        let open = self
            .loaded
            .as_ref()
            .map(|loaded| loaded.measurement.fingerprint());
        if open == Some(measurement) {
            self.forgotten = true;
        }
    }

    /// All evaluations, also those whose file is not known.
    pub fn evaluations(&self) -> impl Iterator<Item = (Fingerprint, &SavedEvaluation)> {
        self.saved.all()
    }

    pub fn set_labels(&mut self, labels: Labels) {
        if let Some(loaded) = &mut self.loaded {
            loaded.details.labels = labels;
            loaded.exported = false;
        }
    }

    pub fn inputs(&self) -> &[ApplicationInput] {
        &self.inputs
    }

    pub fn set_input(&mut self, application: ApplicationNumber, input: ApplicationInput) {
        if let Some(current) = self.inputs.get_mut(application.0 - 1) {
            *current = input;
        }
        self.changed();
    }

    /// Result of every application, or why there is none.
    pub fn results(&self) -> &[Result<ApplicationReport, Failure>] {
        &self.results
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
    /// again. The applications stay for the next table, see [`Self::apply`].
    pub fn close(&mut self) {
        self.remember();
        let inputs = std::mem::take(&mut self.inputs);
        let (visible, selection) = (self.visible, self.selection);
        let reference = self.reference;
        *self = Self::new(std::mem::take(&mut self.saved), self.default_rule());
        self.reference = reference;
        self.inputs = inputs;
        self.visible = visible;
        self.selection = selection;
    }

    /// All evaluations including the current one.
    pub fn saved(&mut self) -> &SavedEvaluations {
        self.remember();
        &self.saved
    }

    pub fn recent(&self) -> impl Iterator<Item = (&SavedEvaluation, &Source)> {
        self.saved.recent()
    }

    /// Also the rule for further measurements.
    pub fn set_rule(&mut self, rule: ResponseRule) {
        self.rule = rule;
        self.default_noise_factor = rule.noise_factor;
        self.changed();
    }

    /// Other results stay: they do not depend on it.
    pub fn set_reference(&mut self, reference: Reference) {
        self.reference = reference;
        self.changed();
    }

    /// Results of the open measurement that were a response before noise
    /// counted and are none now, and the number of all results. `None` if this
    /// is not known or the choice of ROIs has changed.
    pub fn no_longer_responses(&self) -> Option<(usize, usize)> {
        let former = self.loaded.as_ref()?.former_amplitudes.as_ref()?;
        let now = &self.report.as_ref()?.applications;
        let same = former.len() == now.len()
            && former
                .iter()
                .zip(now)
                .all(|(a, b)| a.len() == b.results.len());
        let pairs = former.iter().flatten();
        let pairs = pairs.zip(now.iter().flat_map(|application| &application.results));
        let lost = pairs.filter(|(former, now)| **former > 0.0 && !now.responds());
        same.then(|| (lost.count(), former.iter().map(Vec::len).sum()))
    }

    fn remember(&mut self) {
        if self.forgotten {
            return;
        }
        if let Some(loaded) = &self.loaded {
            let fingerprint = loaded.measurement.fingerprint();
            let before = self.saved.get(fingerprint);
            let evaluation = SavedEvaluation {
                applications: self.inputs.clone(),
                excluded: loaded.excluded.clone(),
                corrections: loaded.corrections.clone(),
                labels: loaded.details.labels.clone(),
                exclusion_reasons: loaded.details.reasons.clone(),
                noise_factor: Some(self.rule.noise_factor),
                reference: self.reference,
                source: Some(Source {
                    file: loaded.file.clone(),
                    rois: loaded.measurement.rois.len(),
                    exported: loaded.exported,
                }),
                results: self.report.as_ref().map(SavedResults::new),
                not_compared: before.is_some_and(|before| before.not_compared),
            };
            self.saved.store(fingerprint, evaluation);
        }
    }

    /// Starts the evaluation of the loaded table from the beginning.
    pub fn start_over(&mut self) {
        self.inputs = vec![ApplicationInput::default()];
        self.placing = None;
        self.rule = self.default_rule();
        self.reference = Reference::default();
        if let Some(loaded) = &mut self.loaded {
            loaded.corrections = Corrections::default();
            loaded.details = Details::default();
            loaded.restored = false;
            loaded.former_amplitudes = None;
        }
        self.include_all(true);
    }

    pub fn set_application_count(&mut self, count: usize) {
        self.inputs.resize(count, ApplicationInput::default());
        if matches!(self.reference, Reference::Application(number) if number.0 > count) {
            self.reference = Reference::default();
        }
        self.placing = None;
        if let Some(loaded) = &mut self.loaded {
            loaded.corrections.truncate(ApplicationNumber(count));
        }
        self.changed();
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
        self.changed();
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
        self.changed();
    }

    /// States why a ROI was left out. Results stay: they do not depend on it.
    pub fn set_reason(&mut self, roi: RoiNumber, reason: Option<ExclusionReason>) {
        if let Some(loaded) = &mut self.loaded {
            let reasons = &mut loaded.details.reasons;
            match reason {
                Some(reason) => reasons.insert(roi, reason),
                None => reasons.remove(&roi),
            };
            loaded.exported = false;
        }
    }

    /// Corrects the peak of the focused ROI; `None` returns to the automatic
    /// one.
    pub fn correct(&mut self, application: ApplicationNumber, correction: Option<Correction>) {
        if let Some(loaded) = &mut self.loaded {
            let roi = loaded.focused;
            loaded.corrections.set(application, roi, correction);
        }
        self.changed();
    }

    pub fn set_rows(&mut self, application: ApplicationNumber, rows: RowRange) {
        if let Some(input) = self.inputs.get_mut(application.0 - 1) {
            input.start = rows.start().to_string();
            input.end = rows.end().to_string();
        }
        self.changed();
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

    fn decisions(&self, loaded: &Loaded) -> Decisions {
        Decisions {
            inputs: self.inputs.clone(),
            excluded: loaded.excluded.clone(),
            corrections: loaded.corrections.clone(),
            details: loaded.details.clone(),
            rule: self.rule,
            reference: self.reference,
        }
    }

    /// Notes what has changed since the last call as a step to undo, or as part
    /// of the last one until [`Self::end_step`].
    pub fn track(&mut self) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let decisions = self.decisions(loaded);
        if let Some(loaded) = &mut self.loaded {
            match &mut loaded.history {
                Some(history) => history.track(decisions, loaded.focused),
                None => loaded.history = Some(History::new(decisions)),
            }
        }
    }

    pub fn end_step(&mut self) {
        let loaded = self.loaded.as_mut();
        if let Some(history) = loaded.and_then(|loaded| loaded.history.as_mut()) {
            history.end_step();
        }
    }

    pub fn can_undo(&self) -> bool {
        let history = self.loaded.as_ref().and_then(|l| l.history.as_ref());
        history.is_some_and(History::can_undo)
    }

    pub fn undo(&mut self) {
        self.restore(History::undo);
    }

    pub fn redo(&mut self) {
        self.restore(History::redo);
    }

    fn restore(&mut self, step: impl Fn(&mut History) -> Option<(Decisions, RoiNumber)>) {
        // Changes of this moment count, too.
        self.track();
        self.end_step();
        let Some(loaded) = &mut self.loaded else {
            return;
        };
        let Some((decisions, roi)) = loaded.history.as_mut().and_then(step) else {
            return;
        };
        loaded.excluded = decisions.excluded;
        loaded.corrections = decisions.corrections;
        loaded.details = decisions.details;
        loaded.focused = roi;
        loaded.chart = Chart::new(&loaded.measurement, &loaded.excluded);
        self.inputs = decisions.inputs;
        if self.rule != decisions.rule {
            self.rule = decisions.rule;
            self.default_noise_factor = decisions.rule.noise_factor;
        }
        self.reference = decisions.reference;
        self.placing = None;
        self.changed();
    }

    pub fn rule(&self) -> ResponseRule {
        self.rule
    }

    /// Rule for a measurement without a saved one, to be kept in the settings.
    pub fn default_rule(&self) -> ResponseRule {
        ResponseRule {
            noise_factor: self.default_noise_factor,
            ..self.rule
        }
    }

    #[cfg(test)]
    pub fn reference(&self) -> Reference {
        self.reference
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
                let result = roi.evaluate_with(application.rows, times, self.rule, correction);
                Some((application, result.ok()?))
            })
            .collect()
    }

    /// Call after every change of the inputs.
    fn changed(&mut self) {
        if let Some(loaded) = &mut self.loaded {
            loaded.exported = false;
        }
        self.evaluate();
    }

    /// Ranges that are already complete, to mark them in the chart.
    pub fn valid_rows(&self) -> impl Iterator<Item = (ApplicationNumber, RowRange)> {
        (1..).zip(&self.inputs).filter_map(|(number, input)| {
            let rows = RowRange::parse(&input.start, &input.end).ok()?;
            Some((ApplicationNumber(number), rows))
        })
    }

    /// Fast enough for the interface thread: a few sums per ROI. Every
    /// application on its own, so that an incomplete one does not hide the
    /// others.
    fn evaluate(&mut self) {
        self.exported.clear();
        self.failure = None;
        self.report = None;
        self.results.clear();
        let Some(loaded) = &self.loaded else {
            return;
        };
        let mut all: Option<Report> = None;
        for (input, number) in self.inputs.iter().zip(1..) {
            let number = ApplicationNumber(number);
            let result = application(input, number)
                .map_err(|error| Failure::RowRange(number, error))
                .and_then(|application| {
                    evaluate(
                        &loaded.measurement,
                        &loaded.excluded,
                        &loaded.corrections,
                        self.rule,
                        &[application],
                    )
                    .map_err(Failure::Evaluation)
                });
            self.results.push(result.map(|mut report| {
                let result = report.applications[0].clone();
                match &mut all {
                    Some(all) => all.applications.append(&mut report.applications),
                    None => all = Some(report),
                }
                result
            }));
        }
        let complete = all.filter(|report| report.applications.len() == self.inputs.len());
        self.report = complete.map(|report| Report {
            reference: self.reference,
            ..report
        });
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
        // A preview is drawn beside the jobs to wait for.
        self.busy = self.busy && matches!(message, Message::Previewed(_));
        match message {
            Message::Loaded(Ok((file, measurement))) => {
                self.remember();
                self.placing = None;
                self.exporting = false;
                self.comparing = false;
                self.forgotten = false;
                let saved = self.saved.get(measurement.fingerprint()).cloned();
                // Without saved ones the inputs stay: measurements in a row
                // often have the same applications.
                self.rule = self.default_rule();
                if let Some(saved) = &saved {
                    self.inputs = saved.applications.clone();
                    self.reference = saved.reference;
                    if let Some(factor) = saved.noise_factor {
                        self.rule.noise_factor = factor;
                    }
                }
                self.loaded = Some(Loaded::new(file, measurement, saved));
                self.track();
                self.evaluate();
            }
            Message::Exported(Ok(files)) => {
                self.exported = files;
                if let Some(loaded) = &mut self.loaded {
                    loaded.exported = true;
                }
            }
            Message::FigureSaved(Ok(file)) => self.exported = vec![file],
            Message::Loaded(Err(failure))
            | Message::Exported(Err(failure))
            | Message::FigureSaved(Err(failure)) => self.fail(failure),
            Message::Previewed(_) => {}
        }
    }
}

#[cfg(test)]
#[path = "../tests/state.rs"]
mod tests;
