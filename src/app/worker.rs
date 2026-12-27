//! One background thread for everything that touches files, so that the
//! interface never blocks. Results come back as [`Message`].

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use eframe::egui;

use super::state::Failure;
use crate::evaluation::{FrameRange, Report, evaluate};
use crate::workbook;

pub enum Job {
    Evaluate {
        path: PathBuf,
        applications: Vec<FrameRange>,
    },
    Export {
        report: Report,
        input: PathBuf,
        output: PathBuf,
    },
}

pub enum Message {
    Evaluated(Result<Report, Failure>),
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
        Job::Evaluate { path, applications } => {
            Message::Evaluated(evaluate_file(&path, &applications))
        }
        Job::Export {
            report,
            input,
            output,
        } => {
            let written = workbook::write_report(&report, &input, &output);
            Message::Exported(written.map(|()| output).map_err(Failure::Write))
        }
    }
}

fn evaluate_file(path: &Path, applications: &[FrameRange]) -> Result<Report, Failure> {
    let rois = workbook::read_rois(path).map_err(Failure::Read)?;
    evaluate(&rois, applications).map_err(Failure::Evaluation)
}

#[cfg(test)]
#[path = "../tests/worker.rs"]
mod tests;
