//! Inputs and results shown on the page.

use std::path::PathBuf;

use super::worker::Message;
use crate::evaluation::{
    ApplicationNumber, EvaluationError, FrameRange, FrameRangeError, Report, Roi, evaluate,
};
use crate::workbook::{ReadError, WriteError};
use crate::{present, tr};

pub const MAX_APPLICATIONS: usize = 20;

/// Start and end of an application as typed.
#[derive(Debug, Default, Clone)]
pub struct FrameInput {
    pub start: String,
    pub end: String,
}

#[derive(Debug)]
pub enum Failure {
    Dialog(native_dialog::Error),
    FrameRange(ApplicationNumber, FrameRangeError),
    Read(ReadError),
    Evaluation(EvaluationError),
    Write(WriteError),
    WorkerStopped,
}

impl Failure {
    pub fn user_text(&self) -> String {
        match self {
            Failure::Dialog(cause) => tr!("error.dialog", cause = cause),
            Failure::FrameRange(application, error) => {
                present::frame_range_error(*application, error)
            }
            Failure::Read(error) => present::read_error(error),
            Failure::Evaluation(error) => present::evaluation_error(error),
            Failure::Write(error) => present::write_error(error),
            Failure::WorkerStopped => tr!("error.worker_stopped"),
        }
    }
}

pub struct State {
    file: Option<PathBuf>,
    inputs: Vec<FrameInput>,
    report: Option<Report>,
    exported: Option<PathBuf>,
    failure: Option<Failure>,
    busy: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            file: None,
            inputs: vec![FrameInput::default()],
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
        const FRAMES: usize = 400;
        const RANGES: [(usize, usize); 2] = [(60, 120), (200, 260)];
        const ROIS: usize = 12;

        let rois: Vec<Roi> = (1..=ROIS)
            .map(|roi| {
                let value = |frame: usize| {
                    let active = RANGES.iter().any(|(s, e)| (*s..*e).contains(&frame));
                    let rise = if active { 4.0 * roi as f64 } else { 0.0 };
                    Some(100.0 + rise)
                };
                Roi::new((0..FRAMES).map(value).collect())
            })
            .collect();
        let inputs: Vec<FrameInput> = RANGES
            .iter()
            .map(|(start, end)| FrameInput {
                start: start.to_string(),
                end: end.to_string(),
            })
            .collect();
        let mut state = Self {
            file: Some("experiment.xlsx".into()),
            inputs,
            ..Self::default()
        };
        let ranges = state.frame_ranges().expect("example ranges are valid");
        state.report = Some(evaluate(&rois, &ranges).expect("example data is valid"));
        state
    }

    pub fn file(&self) -> Option<&PathBuf> {
        self.file.as_ref()
    }

    pub fn inputs(&self) -> &[FrameInput] {
        &self.inputs
    }

    pub fn inputs_mut(&mut self) -> &mut [FrameInput] {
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

    pub fn set_file(&mut self, file: PathBuf) {
        self.file = Some(file);
        self.discard_results();
    }

    pub fn set_application_count(&mut self, count: usize) {
        self.inputs.resize(count, FrameInput::default());
        self.discard_results();
    }

    /// Results no longer match changed inputs.
    pub fn discard_results(&mut self) {
        self.report = None;
        self.exported = None;
        self.failure = None;
    }

    pub fn frame_ranges(&self) -> Result<Vec<FrameRange>, Failure> {
        self.inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                FrameRange::parse(&input.start, &input.end)
                    .map_err(|error| Failure::FrameRange(ApplicationNumber(index + 1), error))
            })
            .collect()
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
            Message::Evaluated(Ok(report)) => self.report = Some(report),
            Message::Evaluated(Err(failure)) => {
                self.report = None;
                self.fail(failure);
            }
            Message::Exported(Ok(file)) => self.exported = Some(file),
            Message::Exported(Err(failure)) => self.fail(failure),
        }
    }
}

#[cfg(test)]
#[path = "../tests/state.rs"]
mod tests;
