//! Every value as a dot, side by side for each group, with mean and standard
//! error.

use eframe::egui::{Align2, FontId, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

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

/// Axis and names of the columns.
struct Plot<'a> {
    area: Rect,
    axis: Axis,
    columns: usize,
    response: Response,
    painter: Painter,
    colors: &'a Palette,
}

impl Plot<'_> {
    fn new<'n>(ui: &mut Ui, names: impl ExactSizeIterator<Item = &'n str>, axis: Axis) -> Self {
        let columns = names.len().max(1);
        let width = AXIS_WIDTH + GROUP_WIDTH * columns as f32;
        let size = vec2(width.min(ui.available_width()), HEIGHT);
        let (whole, response) = ui.allocate_exact_size(size, Sense::hover());
        let plot = Self {
            area: Rect::from_min_max(
                whole.min + vec2(AXIS_WIDTH, 8.0),
                whole.max - vec2(0.0, NAME_HEIGHT),
            ),
            axis,
            columns,
            response,
            painter: ui.painter().clone(),
            colors: theme::palette(ui),
        };
        plot.draw_axis();
        for (index, name) in names.enumerate() {
            let center = pos2(plot.x(index), plot.area.bottom() + 0.5 * NAME_HEIGHT);
            let area = Rect::from_center_size(center, vec2(plot.column_width(), NAME_HEIGHT));
            plot.painter.with_clip_rect(area).text(
                center,
                Align2::CENTER_CENTER,
                name,
                FontId::proportional(theme::BODY_SIZE),
                plot.colors.text,
            );
        }
        plot
    }

    fn column_width(&self) -> f32 {
        self.area.width() / self.columns as f32
    }

    /// Center of a column.
    fn x(&self, column: usize) -> f32 {
        self.area.left() + (column as f32 + 0.5) * self.column_width()
    }

    fn y(&self, value: f64) -> f32 {
        let share = (value - self.axis.low) / (self.axis.high - self.axis.low);
        self.area.bottom() - share as f32 * self.area.height()
    }

    fn draw_axis(&self) {
        let Axis { low, high, step } = self.axis;
        let lines = ((high - low) / step).round() as usize;
        for line in 0..=lines {
            let value = low + line as f64 * step;
            let strength = if value == 0.0 { 1.0 } else { 0.4 };
            let stroke = Stroke::new(1.0, self.colors.line.gamma_multiply(strength));
            self.painter
                .hline(self.area.x_range(), self.y(value), stroke);
            self.painter.text(
                pos2(self.area.left() - 8.0, self.y(value)),
                Align2::RIGHT_CENTER,
                format!("{value:.0} %"),
                FontId::proportional(12.5),
                self.colors.weak_text,
            );
        }
    }

    /// Mean and standard error of a column.
    fn draw_mean(&self, column: usize, values: &[f64]) {
        let Some(statistics) = Statistics::of(values) else {
            return;
        };
        let (center, mean) = (self.x(column), statistics.mean);
        let stroke = Stroke::new(theme::MEAN_LINE_WIDTH, self.colors.accent);
        let line = |half: f32, value: f64| {
            let y = self.y(value);
            self.painter.hline(center - half..=center + half, y, stroke);
        };
        line(26.0, mean);
        if let Some(error) = statistics.error() {
            line(8.0, mean + error);
            line(8.0, mean - error);
            let ends = self.y(mean + error)..=self.y(mean - error);
            self.painter.vline(center, ends, stroke);
        }
    }

    /// Shows the text of the point nearest to the pointer.
    fn show_nearest<'t>(self, points: impl Iterator<Item = (Pos2, &'t str)>) {
        let Some(pointer) = self.response.hover_pos() else {
            return;
        };
        let nearest = points
            .map(|(point, text)| (pointer.distance(point), text))
            .filter(|(distance, _)| *distance < HOVER_DISTANCE)
            .min_by(|(a, _), (b, _)| a.total_cmp(b));
        if let Some((_, text)) = nearest {
            self.response.on_hover_text_at_pointer(text);
        }
    }
}

/// The values of each group as dots beside each other.
pub fn show(ui: &mut Ui, groups: &[Dots], axis: Axis) {
    let plot = Plot::new(ui, groups.iter().map(|group| &*group.name), axis);
    let spread = SPREAD.min(plot.column_width());
    let mut points = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        let radius = if group.values.len() > MANY {
            0.65 * DOT_RADIUS
        } else {
            DOT_RADIUS
        };
        for (number, (value, text)) in group.values.iter().enumerate() {
            let dot = pos2(plot.x(index) + spread * offset(number), plot.y(*value));
            let color = plot.colors.weak_text.gamma_multiply(0.55);
            plot.painter.circle_filled(dot, radius, color);
            points.push((dot, &**text));
        }
        let values: Vec<f64> = group.values.iter().map(|(value, _)| *value).collect();
        plot.draw_mean(index, &values);
    }
    plot.show_nearest(points.into_iter());
}

/// One value per column for the same cell.
pub struct Line {
    pub name: String,
    pub values: Vec<f64>,
    /// The ROI the user looks at.
    pub focused: bool,
}

/// How each cell changes from column to column.
pub fn show_lines(ui: &mut Ui, columns: &[String], lines: &[Line], axis: Axis) {
    let plot = Plot::new(ui, columns.iter().map(|name| &**name), axis);
    let mut points = Vec::new();
    // The focused one last, above the others.
    let (focused, others): (Vec<&Line>, Vec<&Line>) = lines.iter().partition(|line| line.focused);
    for line in others.into_iter().chain(focused) {
        let (color, width) = if line.focused {
            (plot.colors.focused, theme::FOCUSED_LINE_WIDTH)
        } else {
            let color = plot.colors.weak_text.gamma_multiply(0.45);
            (color, theme::ROI_LINE_WIDTH)
        };
        let positions = line.values.iter().enumerate();
        let positions = positions.map(|(column, value)| pos2(plot.x(column), plot.y(*value)));
        let positions: Vec<Pos2> = positions.collect();
        plot.painter
            .line(positions.clone(), Stroke::new(width, color));
        for point in positions {
            plot.painter.circle_filled(point, DOT_RADIUS, color);
            points.push((point, &*line.name));
        }
    }
    for column in 0..columns.len() {
        let values = lines.iter().filter_map(|line| line.values.get(column));
        plot.draw_mean(column, &values.copied().collect::<Vec<_>>());
    }
    plot.show_nearest(points.into_iter());
}

/// Spreads the dots evenly, always in the same way: from -0.5 to 0.5.
fn offset(number: usize) -> f32 {
    const GOLDEN_RATIO: f64 = 0.618_033_988_75;
    ((number as f64 * GOLDEN_RATIO + 0.5).fract() - 0.5) as f32
}

#[cfg(test)]
#[path = "../tests/dot_plot.rs"]
mod tests;
