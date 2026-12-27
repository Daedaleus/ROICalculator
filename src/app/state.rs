//! Inputs and results shown on the page.

use std::collections::BTreeSet;
use std::path::PathBuf;

use super::chart::Chart;
use super::worker::Message;
use crate::evaluation::{
    Application, ApplicationNumber, EvaluationError, FIRST_ROW, Measurement, Report, Roi,
    RoiNumber, RoiResult, RowRange, RowRangeError, TimeAxis, evaluate,
};
use crate::workbook::{ReadError, WriteError};
use crate::{present, tr};

pub const MAX_APPLICATIONS: usize = 20;

/// Name, start and end of an application as typed.
#[derive(Debug, Default, Clone)]
pub struct ApplicationInput {
    pub name: String,
    pub start: String,
    pub end: String,
}

impl ApplicationInput {
    fn application(&self, number: ApplicationNumber) -> Result<Application, RowRangeError> {
        Ok(Application {
            number,
            name: self.name.clone(),
            rows: RowRange::parse(&self.start, &self.end)?,
        })
    }
}

#[derive(Debug)]
pub enum Failure {
    Dialog(native_dialog::Error),
    RowRange(ApplicationNumber, RowRangeError),
    Read(ReadError),
    Evaluation(EvaluationError),
    Write(WriteError),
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

/// A loaded table with the ROIs left out by the user.
pub struct Loaded {
    pub file: PathBuf,
    pub measurement: Measurement,
    pub excluded: BTreeSet<RoiNumber>,
    /// ROI that stands out in the chart; may be an excluded one.
    pub focused: Option<RoiNumber>,
    /// Prepared lines, renewed when the selection changes.
    pub chart: Chart,
}

impl Loaded {
    fn new(file: PathBuf, measurement: Measurement, excluded: BTreeSet<RoiNumber>) -> Self {
        let chart = Chart::new(&measurement, &excluded);
        Self {
            file,
            measurement,
            excluded,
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
    exported: Option<PathBuf>,
    failure: Option<Failure>,
    busy: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            loaded: None,
            inputs: vec![ApplicationInput::default()],
            report: None,
            exported: None,
            failure: None,
            busy: false,
        }
    }
}

impl State {
    /// Generated data for the screenshot.
    pub fn example() -> Self {
        const ROWS: usize = 400;
        const ROIS: usize = 12;
        const APPLICATIONS: [(&str, usize, usize); 2] =
            [("Substance A", 80, 130), ("Substance B", 240, 290)];

        let value = |roi: usize, row: usize| {
            let rise: f64 = APPLICATIONS
                .iter()
                .filter(|(_, start, _)| row >= *start)
                .map(|(_, start, _)| {
                    let since = (row - start) as f64;
                    (since / 6.0).min(1.0) * (-since / 40.0).exp()
                })
                .sum();
            let noise = ((row * (roi * 7 + 3)) % 11) as f64 - 5.0;
            Some(100.0 + 8.0 * roi as f64 + rise * 15.0 * roi as f64 + noise * 0.6)
        };
        let rois = (1..=ROIS)
            .map(|roi| {
                let values = (FIRST_ROW..FIRST_ROW + ROWS).map(|row| value(roi, row));
                Roi::new(RoiNumber(roi), values.collect())
            })
            .collect();
        let times = TimeAxis::new((0..ROWS).map(|index| Some(index as f64)).collect());
        let inputs = APPLICATIONS
            .map(|(name, start, end)| ApplicationInput {
                name: name.to_owned(),
                start: start.to_string(),
                end: end.to_string(),
            })
            .to_vec();
        let excluded = BTreeSet::from([RoiNumber(1)]);
        let mut state = Self {
            loaded: Some(Loaded::new(
                "experiment.xls".into(),
                Measurement { rois, times },
                excluded,
            )),
            inputs,
            ..Self::default()
        };
        state.focus(Focus::Roi(RoiNumber(9)));
        state.evaluate();
        state
    }

    pub fn loaded(&self) -> Option<&Loaded> {
        self.loaded.as_ref()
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

    pub fn exported(&self) -> Option<&PathBuf> {
        self.exported.as_ref()
    }

    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    pub fn is_busy(&self) -> bool {
        self.busy
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn set_application_count(&mut self, count: usize) {
        self.inputs.resize(count, ApplicationInput::default());
        self.discard_results();
    }

    /// Leaves a ROI out or takes it in again.
    pub fn toggle_roi(&mut self, roi: RoiNumber) {
        if let Some(loaded) = &mut self.loaded {
            if !loaded.excluded.remove(&roi) {
                loaded.excluded.insert(roi);
            }
            loaded.chart = Chart::new(&loaded.measurement, &loaded.excluded);
        }
        self.discard_results();
    }

    /// Takes all ROIs in or leaves all out.
    pub fn include_all(&mut self, included: bool) {
        if let Some(loaded) = &mut self.loaded {
            loaded.excluded = if included {
                BTreeSet::new()
            } else {
                loaded.measurement.rois.iter().map(|r| r.number).collect()
            };
            loaded.chart = Chart::new(&loaded.measurement, &loaded.excluded);
        }
        self.discard_results();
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
                let application = input.application(ApplicationNumber(number)).ok()?;
                let result = roi.evaluate(application.rows, &loaded.measurement.times);
                Some((application, result.ok()?))
            })
            .collect()
    }

    /// Results no longer match changed inputs.
    pub fn discard_results(&mut self) {
        self.report = None;
        self.exported = None;
        self.failure = None;
    }

    fn applications(&self) -> Result<Vec<Application>, Failure> {
        self.inputs
            .iter()
            .zip(1..)
            .map(|(input, number)| {
                let number = ApplicationNumber(number);
                input
                    .application(number)
                    .map_err(|error| Failure::RowRange(number, error))
            })
            .collect()
    }

    /// Ranges that are already complete, to mark them in the chart.
    pub fn valid_rows(&self) -> impl Iterator<Item = RowRange> {
        self.inputs
            .iter()
            .filter_map(|input| RowRange::parse(&input.start, &input.end).ok())
    }

    /// Fast enough for the interface thread: a few sums per ROI.
    pub fn evaluate(&mut self) {
        self.discard_results();
        let Some(loaded) = &self.loaded else {
            return;
        };
        let report = self.applications().and_then(|applications| {
            evaluate(&loaded.measurement, &loaded.excluded, &applications)
                .map_err(Failure::Evaluation)
        });
        match report {
            Ok(report) => self.report = Some(report),
            Err(failure) => self.fail(failure),
        }
    }

    pub fn begin_job(&mut self) {
        self.busy = true;
        self.exported = None;
        self.failure = None;
    }

    pub fn fail(&mut self, failure: Failure) {
        log::error!("{failure:?}");
        self.busy = false;
        self.exported = None;
        self.failure = Some(failure);
    }

    /// Takes over the result of a finished job.
    pub fn apply(&mut self, message: Message) {
        self.busy = false;
        match message {
            Message::Loaded(Ok((file, measurement))) => {
                self.discard_results();
                self.loaded = Some(Loaded::new(file, measurement, BTreeSet::new()));
            }
            Message::Exported(Ok(file)) => self.exported = Some(file),
            Message::Loaded(Err(failure)) | Message::Exported(Err(failure)) => self.fail(failure),
        }
    }
}

#[cfg(test)]
#[path = "../tests/state.rs"]
mod tests;
