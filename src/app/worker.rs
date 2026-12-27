//! One background thread for everything that touches files, so that the
//! interface never blocks. Results come back as [`Message`].

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use eframe::egui;

use super::state::Failure;
use crate::evaluation::{Labels, Measurement, Report, Trace};
use crate::figure::{self, Style};
use crate::workbook;

pub enum Job {
    Load(PathBuf),
    Export {
        report: Report,
        labels: Labels,
        input: PathBuf,
        output: PathBuf,
    },
    /// Adds the report to an existing file with results.
    Append {
        report: Report,
        labels: Labels,
        input: PathBuf,
        output: PathBuf,
    },
    /// Saves an image of a signal.
    Figure {
        trace: Trace,
        style: Style,
        output: PathBuf,
    },
}

pub enum Message {
    Loaded(Result<(PathBuf, Measurement), Failure>),
    Exported(Result<PathBuf, Failure>),
}

pub struct Worker {
    jobs: Sender<Job>,
    messages: Receiver<Message>,
    thread: JoinHandle<()>,
}

impl Worker {
    pub fn start(ctx: egui::Context) -> Self {
        let (jobs, job_receiver) = channel();
        let (message_sender, messages) = channel();
        let thread = std::thread::spawn(move || {
            // Wakes the interface even if a job panics.
            let _wake = RepaintOnDrop(ctx.clone());
            for job in job_receiver {
                if message_sender.send(run(job)).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        Self {
            jobs,
            messages,
            thread,
        }
    }

    /// Returns `false` if the thread is no longer running.
    pub fn submit(&self, job: Job) -> bool {
        self.jobs.send(job).is_ok()
    }

    pub fn poll(&self) -> Option<Message> {
        self.messages.try_recv().ok()
    }

    pub fn is_stopped(&self) -> bool {
        self.thread.is_finished()
    }
}

struct RepaintOnDrop(egui::Context);

impl Drop for RepaintOnDrop {
    fn drop(&mut self) {
        // A little later, when the thread has really finished.
        self.0
            .request_repaint_after(std::time::Duration::from_millis(100));
    }
}

fn run(job: Job) -> Message {
    match job {
        Job::Load(path) => {
            let measurement = workbook::read_measurement(&path);
            Message::Loaded(
                measurement
                    .map(|measurement| (path, measurement))
                    .map_err(Failure::Read),
            )
        }
        Job::Export {
            report,
            labels,
            input,
            output,
        } => {
            let written = workbook::write_report(&report, &labels, &input, &output);
            Message::Exported(written.map(|()| output).map_err(Failure::Write))
        }
        Job::Append {
            report,
            labels,
            input,
            output,
        } => {
            let written = workbook::append_report(&report, &labels, &input, &output);
            Message::Exported(written.map(|()| output).map_err(Failure::Write))
        }
        Job::Figure {
            trace,
            style,
            output,
        } => {
            let written = figure::save(&trace, style, &output);
            Message::Exported(written.map(|()| output).map_err(Failure::Figure))
        }
    }
}

#[cfg(test)]
#[path = "../tests/worker.rs"]
mod tests;
