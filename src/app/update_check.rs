//! Search for a newer version in a thread of its own: a slow network must not
//! hold up the files.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

use crate::update::{self, UpdateError, Version};

/// What the interface shows about newer versions.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStatus {
    /// The user did not ask yet.
    #[default]
    Unknown,
    Searching,
    UpToDate,
    Available(Version),
    Failed,
}

#[derive(Default)]
pub struct UpdateCheck {
    status: UpdateStatus,
    answer: Option<Receiver<Result<Version, UpdateError>>>,
}

impl UpdateCheck {
    pub fn status(&self) -> UpdateStatus {
        self.status
    }

    pub fn start(&mut self, ctx: egui::Context) {
        self.start_with(ctx, update::latest);
    }

    fn start_with(
        &mut self,
        ctx: egui::Context,
        latest: impl FnOnce() -> Result<Version, UpdateError> + Send + 'static,
    ) {
        if self.status == UpdateStatus::Searching {
            return;
        }
        let (sender, answer) = channel();
        self.status = UpdateStatus::Searching;
        self.answer = Some(answer);
        std::thread::spawn(move || {
            // Nobody listens any more if the window was closed.
            let _ = sender.send(latest());
            ctx.request_repaint();
        });
    }

    /// Call once per frame.
    pub fn poll(&mut self) {
        let Some(answer) = &self.answer else {
            return;
        };
        self.status = match answer.try_recv() {
            Ok(Ok(version)) if version > Version::current() => UpdateStatus::Available(version),
            Ok(Ok(_)) => UpdateStatus::UpToDate,
            Ok(Err(error)) => {
                log::warn!("{error}");
                UpdateStatus::Failed
            }
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => UpdateStatus::Failed,
        };
        self.answer = None;
    }
}

#[cfg(test)]
#[path = "../tests/update_check.rs"]
mod tests;
