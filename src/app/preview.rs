//! Image for papers as it will be saved. It is drawn in the background, one
//! after the other, so that dragging a value stays smooth.

use eframe::egui::{self, ColorImage, Image, TextureHandle, TextureOptions, Ui};

use super::state::{Failure, State};
use super::worker::Job;
use super::{atoms, theme};
use crate::evaluation::{RoiNumber, Trace};
use crate::figure::{self, Style};

/// What an image shows.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Content {
    /// `None` for the mean.
    roi: Option<RoiNumber>,
    style: Style,
}

#[derive(Default)]
pub struct Preview {
    /// The focused ROI instead of the mean.
    pub single: bool,
    shown: Option<(Content, Result<TextureHandle, Failure>)>,
    /// Being drawn.
    pending: Option<Content>,
    /// The page was left since: the image may belong to other results.
    outdated: bool,
}

impl Preview {
    /// Starts with the focused ROI or the mean.
    pub fn new(single: bool) -> Self {
        Self {
            single,
            ..Self::default()
        }
    }

    /// Call when the results may change.
    pub fn clear(&mut self) {
        self.shown = None;
        self.outdated = self.pending.is_some();
    }

    /// Next image to draw, if another one is wanted than shown.
    pub fn next_job(&mut self, state: &State, style: Style) -> Option<Job> {
        let content = Content {
            roi: self.roi(state),
            style,
        };
        let is_shown = matches!(&self.shown, Some((shown, _)) if *shown == content);
        if self.pending.is_some() || is_shown {
            return None;
        }
        match trace(state, content.roi) {
            Some(trace) => {
                self.pending = Some(content);
                Some(Job::Preview { trace, style })
            }
            None => {
                self.shown = Some((content, Err(Failure::NoSignal)));
                None
            }
        }
    }

    /// Takes over the drawn image.
    pub fn apply(&mut self, ctx: &egui::Context, image: Result<figure::Preview, Failure>) {
        let content = self.pending.take();
        if std::mem::take(&mut self.outdated) {
            return;
        }
        let image = image.map(|image| {
            let size = [image.width, image.height];
            let pixels = ColorImage::from_rgba_unmultiplied(size, &image.rgba);
            ctx.load_texture("figure", pixels, TextureOptions::LINEAR)
        });
        self.shown = content.map(|content| (content, image));
    }

    pub fn is_drawn(&self) -> bool {
        matches!(self.shown, Some((_, Ok(_))))
    }

    /// Focused ROI, or `None` for the mean.
    pub fn roi(&self, state: &State) -> Option<RoiNumber> {
        let loaded = state.loaded()?;
        self.single.then_some(loaded.focused)
    }

    pub fn show(&self, ui: &mut Ui) {
        match &self.shown {
            Some((_, Ok(texture))) => {
                let image = Image::from_texture(texture).max_width(ui.available_width());
                let frame = egui::Frame::new().stroke(ui.visuals().window_stroke);
                frame.show(ui, |ui| ui.add(image.corner_radius(theme::CORNER_RADIUS)));
            }
            Some((_, Err(failure))) => atoms::error_text(ui, failure.user_text()),
            None => {
                ui.spinner();
            }
        }
    }
}

/// Signal of one ROI or the mean, from the current results.
pub fn trace(state: &State, roi: Option<RoiNumber>) -> Option<Trace> {
    let (loaded, report) = (state.loaded()?, state.report()?);
    match roi {
        Some(roi) => Trace::single(&loaded.measurement, report, roi),
        None => Trace::mean(&loaded.measurement, report),
    }
}
