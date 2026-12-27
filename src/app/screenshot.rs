//! Saves an image of the interface for the README and closes the window.

use std::path::{Path, PathBuf};

use eframe::egui;

/// Frames to draw first, until layout and fonts are settled.
const WARM_UP_FRAMES: u32 = 10;

pub struct Screenshot {
    path: PathBuf,
    frame: u32,
}

impl Screenshot {
    pub fn new(path: PathBuf) -> Self {
        Self { path, frame: 0 }
    }

    /// Call once per frame.
    pub fn advance(&mut self, ctx: &egui::Context) {
        self.frame += 1;
        if self.frame == WARM_UP_FRAMES {
            let path = self.path.clone();
            let close = ctx.clone();
            ctx.request_screenshot(move |image| {
                if let Err(error) = save_png(&image, &path) {
                    log::error!("{}: {error}", path.display());
                }
                close.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            });
        }
        ctx.request_repaint();
    }

    /// Draws even if the window is covered or the screen is locked.
    pub fn keep_drawing(ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
    }
}

fn save_png(image: &egui::ColorImage, path: &Path) -> image::ImageResult<()> {
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)?;
    }
    let [width, height] = image.resolution();
    image::save_buffer(
        path,
        image.as_raw(),
        width as u32,
        height as u32,
        image::ExtendedColorType::Rgba8,
    )
}
