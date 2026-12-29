//! Saves images of the interface for the README and closes the window.

use std::path::{Path, PathBuf};

use eframe::egui;

use super::state::Page;

/// Frames to draw first, until layout and fonts are settled.
const WARM_UP_FRAMES: u32 = 10;

/// One image.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    file: &'static str,
    pub page: Page,
    pub theme: egui::Theme,
}

const SCENES: [Scene; 6] = [
    Scene {
        file: "screenshot.png",
        page: Page::Review,
        theme: egui::Theme::Light,
    },
    Scene {
        file: "screenshot-dark.png",
        page: Page::Review,
        theme: egui::Theme::Dark,
    },
    Scene {
        file: "screenshot-export.png",
        page: Page::Export,
        theme: egui::Theme::Light,
    },
    Scene {
        file: "screenshot-export-dark.png",
        page: Page::Export,
        theme: egui::Theme::Dark,
    },
    // Last, as it closes the measurement.
    Scene {
        file: "screenshot-overview.png",
        page: Page::Overview,
        theme: egui::Theme::Light,
    },
    Scene {
        file: "screenshot-overview-dark.png",
        page: Page::Overview,
        theme: egui::Theme::Dark,
    },
];

pub struct Screenshot {
    directory: PathBuf,
    scene: usize,
    /// Of the current scene.
    frame: u32,
}

impl Screenshot {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            scene: 0,
            frame: 0,
        }
    }

    /// Call once per frame; `ready` if the page is complete. Returns the scene
    /// to show from now on.
    pub fn advance(&mut self, ctx: &egui::Context, ready: bool) -> Option<Scene> {
        ctx.request_repaint();
        let scene = SCENES.get(self.scene)?;
        self.frame += 1;
        if self.frame == 1 {
            return Some(*scene);
        }
        if self.frame < WARM_UP_FRAMES || !ready {
            return None;
        }
        self.scene += 1;
        self.frame = 0;
        let path = self.directory.join(scene.file);
        let close = (self.scene == SCENES.len()).then(|| ctx.clone());
        ctx.request_screenshot(move |image| {
            if let Err(error) = save_png(&image, &path) {
                log::error!("{}: {error}", path.display());
            }
            if let Some(ctx) = close {
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
        });
        None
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
