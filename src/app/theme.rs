//! Design tokens. Colours come from the egui style, which follows the light
//! or dark mode of the system.

use eframe::egui::{Color32, Ui};

pub const WINDOW_SIZE: [f32; 2] = [440.0, 560.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [360.0, 320.0];
pub const SECTION_SPACING: f32 = 8.0;
pub const FRAME_INPUT_WIDTH: f32 = 90.0;

pub fn error_color(ui: &Ui) -> Color32 {
    ui.visuals().error_fg_color
}
