//! Design tokens. Colours follow the light or dark mode of the system.

use eframe::egui::{Color32, Ui};

pub const WINDOW_SIZE: [f32; 2] = [900.0, 880.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [560.0, 400.0];
pub const SECTION_SPACING: f32 = 4.0;
pub const NAME_INPUT_WIDTH: f32 = 180.0;
pub const LABEL_INPUT_WIDTH: f32 = 110.0;
pub const REASON_WIDTH: f32 = 220.0;
/// Longer lists of excluded ROIs scroll.
pub const REASONS_HEIGHT: f32 = 120.0;
pub const ROW_INPUT_WIDTH: f32 = 70.0;
pub const CHART_HEIGHT: f32 = 230.0;
pub const ROI_LINE_WIDTH: f32 = 1.0;
pub const MEAN_LINE_WIDTH: f32 = 2.5;
pub const FOCUSED_LINE_WIDTH: f32 = 2.0;
pub const PEAK_MARKER_RADIUS: f32 = 5.0;
/// Distance in which the pointer takes an edge of an application.
pub const GRIP_DISTANCE: f32 = 5.0;
/// Horizontal distance in which a click finds a peak.
pub const PEAK_CLICK_DISTANCE: f32 = 10.0;

pub fn error_color(ui: &Ui) -> Color32 {
    ui.visuals().error_fg_color
}

pub struct ChartColors {
    pub roi: Color32,
    pub mean: Color32,
    pub focused: Color32,
    pub baseline: Color32,
    pub peak: Color32,
}

pub fn chart_colors(ui: &Ui) -> ChartColors {
    let (roi, mean, focused) = if ui.visuals().dark_mode {
        (
            Color32::from_gray(95),
            Color32::from_rgb(0x33, 0x8c, 0xed),
            Color32::from_rgb(0xe7, 0x66, 0x24),
        )
    } else {
        (
            Color32::from_gray(185),
            Color32::from_rgb(0x25, 0x7d, 0xe0),
            Color32::from_rgb(0xf4, 0x72, 0x30),
        )
    };
    ChartColors {
        roi,
        mean,
        focused,
        baseline: Color32::from_gray(128).gamma_multiply(0.18),
        peak: mean.gamma_multiply(0.18),
    }
}
