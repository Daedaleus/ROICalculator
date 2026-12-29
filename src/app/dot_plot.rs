//! Every value as a dot, side by side for each group, with mean and standard
//! error.

use eframe::egui::{Align2, FontId, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::theme::{self, Palette};
use crate::evaluation::Statistics;

const HEIGHT: f32 = 230.0;
const GROUP_WIDTH: f32 = 130.0;
const AXIS_WIDTH: f32 = 48.0;
const NAME_HEIGHT: f32 = 24.0;
/// Width over which the dots of a group are spread.
const SPREAD: f32 = 62.0;
const DOT_RADIUS: f32 = 3.5;
/// With more values than this the dots get smaller.
const MANY: usize = 80;
const HOVER_DISTANCE: f32 = 7.0;
const TICKS: f64 = 5.0;

pub struct Dots {
    pub name: String,
    /// Value and what to show about it.
    pub values: Vec<(f64, String)>,
}

/// Range of the values in percent, with 0 and full steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis {
    low: f64,
    high: f64,
    step: f64,
}

impl Axis {
    pub fn of(values: impl Iterator<Item = f64>) -> Self {
        let (low, high) = values.fold((0.0_f64, 0.0_f64), |(low, high), value| {
            (low.min(value), high.max(value))
        });
        let step = step(high - low);
        Self {
            low: (low / step).floor() * step,
            high: (high / step).ceil().max(1.0) * step,
            step,
        }
    }
}

/// Distance of the grid lines: 1, 2 or 5 times a power of ten.
fn step(span: f64) -> f64 {
    let rough = span.max(1.0) / TICKS;
    let power = 10_f64.powf(rough.log10().floor());
    let factors = [1.0, 2.0, 5.0, 10.0];
    let factor = factors.into_iter().find(|factor| factor * power >= rough);
    factor.unwrap_or(10.0) * power
}

pub fn show(ui: &mut Ui, groups: &[Dots], axis: Axis) {
    let colors = theme::palette(ui);
    let width = AXIS_WIDTH + GROUP_WIDTH * groups.len() as f32;
    let width = width.min(ui.available_width());
    let (area, response) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::hover());
    let plot = Rect::from_min_max(
        area.min + vec2(AXIS_WIDTH, 8.0),
        area.max - vec2(0.0, NAME_HEIGHT),
    );
    let y = |value: f64| {
        plot.bottom() - ((value - axis.low) / (axis.high - axis.low)) as f32 * plot.height()
    };
    draw_axis(ui, plot, axis, y);

    let column = plot.width() / groups.len().max(1) as f32;
    let pointer = response.hover_pos();
    let mut hovered: Option<(f32, String)> = None;
    for (index, group) in groups.iter().enumerate() {
        let center = plot.left() + (index as f32 + 0.5) * column;
        let name = Rect::from_center_size(
            pos2(center, plot.bottom() + 0.5 * NAME_HEIGHT),
            vec2(column, NAME_HEIGHT),
        );
        ui.painter().with_clip_rect(name).text(
            name.center(),
            Align2::CENTER_CENTER,
            &group.name,
            FontId::proportional(theme::BODY_SIZE),
            colors.text,
        );
        let radius = if group.values.len() > MANY {
            0.65 * DOT_RADIUS
        } else {
            DOT_RADIUS
        };
        for (number, (value, text)) in group.values.iter().enumerate() {
            let dot = pos2(center + SPREAD.min(column) * offset(number), y(*value));
            let color = colors.weak_text.gamma_multiply(0.55);
            ui.painter().circle_filled(dot, radius, color);
            let distance = pointer.map_or(f32::INFINITY, |pointer| pointer.distance(dot));
            let nearest = hovered.as_ref().map_or(HOVER_DISTANCE, |(d, _)| *d);
            if distance < nearest {
                hovered = Some((distance, text.clone()));
            }
        }
        let values: Vec<f64> = group.values.iter().map(|(value, _)| *value).collect();
        if let Some(statistics) = Statistics::of(&values) {
            draw_mean(ui, center, &statistics, y, colors);
        }
    }
    if let Some((_, text)) = hovered {
        response.on_hover_text_at_pointer(text);
    }
}

fn draw_axis(ui: &Ui, plot: Rect, axis: Axis, y: impl Fn(f64) -> f32) {
    let colors = theme::palette(ui);
    let Axis { low, high, step } = axis;
    let lines = ((high - low) / step).round() as usize;
    for line in 0..=lines {
        let value = low + line as f64 * step;
        let strength = if value == 0.0 { 1.0 } else { 0.4 };
        let stroke = Stroke::new(1.0, colors.line.gamma_multiply(strength));
        ui.painter().hline(plot.x_range(), y(value), stroke);
        ui.painter().text(
            pos2(plot.left() - 8.0, y(value)),
            Align2::RIGHT_CENTER,
            format!("{value:.0} %"),
            FontId::proportional(12.5),
            colors.weak_text,
        );
    }
}

fn draw_mean(
    ui: &Ui,
    center: f32,
    statistics: &Statistics,
    y: impl Fn(f64) -> f32,
    colors: &Palette,
) {
    let stroke = Stroke::new(theme::MEAN_LINE_WIDTH, colors.accent);
    let line = |half: f32, value: f64| {
        let points = [pos2(center - half, y(value)), pos2(center + half, y(value))];
        ui.painter().line_segment(points, stroke);
    };
    line(26.0, statistics.mean);
    if let Some(error) = statistics.error() {
        let (top, bottom) = (statistics.mean + error, statistics.mean - error);
        line(8.0, top);
        line(8.0, bottom);
        let points: [Pos2; 2] = [pos2(center, y(top)), pos2(center, y(bottom))];
        ui.painter().line_segment(points, stroke);
    }
}

/// Spreads the dots evenly, always in the same way: from -0.5 to 0.5.
fn offset(number: usize) -> f32 {
    const GOLDEN_RATIO: f64 = 0.618_033_988_75;
    ((number as f64 * GOLDEN_RATIO + 0.5).fract() - 0.5) as f32
}

#[cfg(test)]
#[path = "../tests/dot_plot.rs"]
mod tests;
