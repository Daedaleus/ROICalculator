//! Drawing of the signal, for a mean with its standard error, and the
//! applications as bars above.

use std::fmt::Write;
use std::ops::RangeInclusive;

use super::{FigureError, Style, scale_bar};
use crate::evaluation::{Trace, TraceAxis, TracePoint, TraceSpan};

const WIDTH: f64 = 900.0;
const PLOT_HEIGHT: f64 = 300.0;
const LEFT: f64 = 85.0;
const RIGHT: f64 = 25.0;
const BOTTOM: f64 = 65.0;
/// Above the plot, without the bars of the applications.
const TOP: f64 = 12.0;
/// Bar and name of an application.
const BAR_HEIGHT: f64 = 30.0;
/// 180 mm for the whole width.
const MILLIMETRES: f64 = 0.2;
/// 9 pt in the printed size.
pub const FONT_SIZE: f64 = 16.0;
/// Rough width of a letter, to keep names apart.
const LETTER_WIDTH: f64 = 0.6 * FONT_SIZE;
const TICK: f64 = 6.0;
const TICK_COUNT: f64 = 6.0;
const LINE_COLOR: &str = "#2a78d6";

/// Straight mapping of values to the drawing.
pub struct Scale {
    values: RangeInclusive<f64>,
    from: f64,
    to: f64,
}

impl Scale {
    pub fn new(values: RangeInclusive<f64>, from: f64, to: f64) -> Self {
        Self { values, from, to }
    }

    pub fn at(&self, value: f64) -> f64 {
        self.from + (value - self.values.start()) * self.factor()
    }

    fn factor(&self) -> f64 {
        (self.to - self.from) / (self.values.end() - self.values.start())
    }

    /// Length of a difference of values.
    pub fn length(&self, difference: f64) -> f64 {
        difference * self.factor().abs()
    }

    /// Same place in the drawing, but `length` of it for lower values.
    pub fn extended(&self, length: f64) -> Self {
        let start = self.values.start() - length / self.factor().abs();
        Self::new(start..=*self.values.end(), self.from, self.to)
    }

    pub fn size(&self) -> f64 {
        (self.to - self.from).abs()
    }

    pub fn start(&self) -> f64 {
        self.from
    }

    pub fn end(&self) -> f64 {
        self.to
    }
}

pub fn draw(trace: &Trace, style: Style) -> Result<String, FigureError> {
    let (left, below) = if style.axes {
        (LEFT, BOTTOM)
    } else {
        (RIGHT, TOP)
    };
    let mut x = x_scale(trace, left);
    let mut y = Scale::new(value_range(&trace.points), PLOT_HEIGHT, 0.0);
    let mut scale_bar = None;
    if let Some(bar) = style.scale_bar {
        let (layout, extended) = scale_bar::with_space(bar, trace, x, &y)?;
        x = extended;
        let first_start = scale_bar::first_start(trace, &x);
        let place = layout.place(&trace.points, &x, &y, first_start);
        scale_bar = Some((layout, place));
    }

    let bars = bars(&trace.spans, &x);
    let levels = bars.iter().map(|bar| bar.level + 1).max().unwrap_or(0);
    let top = TOP + BAR_HEIGHT * levels as f64;
    // More height above the signal, if the scale bar needs it.
    let extra = scale_bar
        .as_ref()
        .map_or(0.0, |(layout, place)| layout.missing(*place));
    y = Scale::new(y.values, y.from + top + extra, y.to + top + extra);
    let bottom = y.start();
    let height = bottom + below;

    let mut parts = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.1}mm\" height=\"{:.1}mm\" \
             viewBox=\"0 0 {WIDTH} {height:.2}\" font-family=\"Arial, Helvetica, sans-serif\" \
             font-size=\"{FONT_SIZE}\" fill=\"black\">",
            WIDTH * MILLIMETRES,
            height * MILLIMETRES
        ),
        format!("<rect width=\"{WIDTH}\" height=\"{height:.2}\" fill=\"white\"/>"),
    ];
    parts.extend(bars.iter().flat_map(|bar| application(bar, top)));
    parts.push(format!(
        "<path d=\"{}\" fill=\"{LINE_COLOR}\" fill-opacity=\"0.25\"/>",
        band(&trace.points, &x, &y)
    ));
    // A single ROI has more noise.
    let line_width = if trace.rois == 1 { 1.5 } else { 2.0 };
    parts.push(format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"{LINE_COLOR}\" stroke-width=\"{line_width}\" \
         stroke-linejoin=\"round\"/>",
        mean_line(&trace.points, &x, &y)
    ));
    if let Some((layout, place)) = &scale_bar {
        parts.extend(layout.draw(*place, top));
    }
    if style.axes {
        parts.extend(axes(trace, &x, &y, top, height));
    } else if trace.rois > 1 {
        let baseline = bottom + 0.5 * FONT_SIZE;
        parts.push(text(WIDTH - RIGHT, baseline, "end", &legend(trace)));
    }
    parts.push("</svg>\n".to_owned());
    Ok(parts.join("\n"))
}

/// Bar with the name above.
fn application(bar: &Bar<'_>, top: f64) -> [String; 2] {
    let base = top - BAR_HEIGHT * bar.level as f64 - 8.0;
    let line = format!(
        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"4\"/>",
        bar.start,
        base - 4.0,
        bar.end - bar.start
    );
    [
        line,
        text(bar.label, base - 9.0, "middle", &escaped(bar.name)),
    ]
}

/// Both axes with ticks and titles. `top` may be above the values.
fn axes(trace: &Trace, x: &Scale, y: &Scale, top: f64, height: f64) -> Vec<String> {
    let bottom = y.start();
    let mut parts = Vec::new();
    let mut lines = format!("M{LEFT} {top}V{bottom:.2}H{}", WIDTH - RIGHT);
    let label_row = bottom + TICK + FONT_SIZE + 2.0;
    // Space for the scale bar is before the recording.
    let recorded = trace.points.first().map_or(0.0, |point| point.position);
    let times = ticks(&x.values).into_iter();
    for (value, label) in times.filter(|(value, _)| *value >= recorded) {
        let position = x.at(value);
        // Writing to a string never fails.
        let _ = write!(lines, "M{position:.2} {bottom:.2}v{TICK}");
        parts.push(text(position, label_row, "middle", &label));
    }
    for (value, label) in ticks(&y.values) {
        let position = y.at(value);
        let _ = write!(lines, "M{LEFT} {position:.2}h-{TICK}");
        let baseline = position + 0.35 * FONT_SIZE;
        parts.push(text(LEFT - TICK - 4.0, baseline, "end", &label));
    }
    parts.push(format!(
        "<path d=\"{lines}\" fill=\"none\" stroke=\"black\" stroke-width=\"1.5\"/>"
    ));

    let title = match trace.axis {
        TraceAxis::Seconds => "Time (s)",
        TraceAxis::Rows => "Row of the table",
    };
    let title_row = height - 12.0;
    let center = 0.5 * (LEFT + WIDTH - RIGHT);
    parts.push(text(center, title_row, "middle", title));
    parts.push(text(WIDTH - RIGHT, title_row, "end", &legend(trace)));
    let middle = 0.5 * (top + bottom);
    parts.push(format!(
        "<text transform=\"translate(24 {middle:.2}) rotate(-90)\" text-anchor=\"middle\">ΔF/F\
         <tspan font-size=\"11\" dy=\"4\">0</tspan><tspan dy=\"-4\"> (%)</tspan></text>"
    ));
    parts
}

fn legend(trace: &Trace) -> String {
    match (trace.single, trace.rois) {
        (Some(roi), _) => format!("ROI {}", roi.0),
        (None, 1) => "n = 1 cell".to_owned(),
        (None, count) => format!("Mean ± SEM, n = {count} cells"),
    }
}

pub fn text(x: f64, y: f64, anchor: &str, content: &str) -> String {
    format!("<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{anchor}\">{content}</text>")
}

fn escaped(text: &str) -> String {
    // Control characters are not allowed in XML at all.
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn x_scale(trace: &Trace, left: f64) -> Scale {
    let position = |point: Option<&TracePoint>| point.map_or(0.0, |point| point.position);
    let start = position(trace.points.first());
    let end = position(trace.points.last());
    // One single row would have no width.
    let end = if end > start { end } else { start + 1.0 };
    Scale::new(start..=end, left, WIDTH - RIGHT)
}

/// All values with their errors and 0, with some space.
fn value_range(points: &[TracePoint]) -> RangeInclusive<f64> {
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    for point in points {
        let error = point.error.unwrap_or(0.0);
        low = low.min(point.mean - error);
        high = high.max(point.mean + error);
    }
    let space = 0.05 * (high - low);
    if space > 0.0 {
        low - space..=high + space
    } else {
        -1.0..=1.0
    }
}

/// Round numbers in the range with their labels.
fn ticks(values: &RangeInclusive<f64>) -> Vec<(f64, String)> {
    let rough = (values.end() - values.start()) / TICK_COUNT;
    let power = 10.0_f64.powf(rough.log10().floor());
    let steps = [1.0, 2.0, 5.0, 10.0].map(|factor| factor * power);
    let step = steps.into_iter().find(|step| *step >= rough);
    let step = step.unwrap_or(10.0 * power);
    let decimals = (-step.log10().floor()).max(0.0) as usize;
    let first = (values.start() / step).ceil() as i64;
    let last = (values.end() / step).floor() as i64;
    (first..=last)
        .map(|index| {
            let value = index as f64 * step;
            (
                value,
                format!("{value:.decimals$}").replace('-', "\u{2212}"),
            )
        })
        .collect()
}

/// Points without a missing row between them.
fn runs(points: &[TracePoint]) -> impl Iterator<Item = &[TracePoint]> {
    points.chunk_by(|a, b| a.row + 1 == b.row)
}

fn mean_line(points: &[TracePoint], x: &Scale, y: &Scale) -> String {
    let lines = runs(points).map(|run| {
        let corners = run.iter().map(|point| (point.position, point.mean));
        format!("M{}", corners_text(corners, x, y))
    });
    lines.collect()
}

/// Areas from mean − error to mean + error.
fn band(points: &[TracePoint], x: &Scale, y: &Scale) -> String {
    let areas = runs(points)
        .flat_map(|run| run.chunk_by(|a, b| a.error.is_some() == b.error.is_some()))
        .filter(|run| run[0].error.is_some())
        .map(|run| {
            let edge = |point: &TracePoint, sign: f64| {
                let error = sign * point.error.unwrap_or(0.0);
                (point.position, point.mean + error)
            };
            let upper = run.iter().map(|point| edge(point, 1.0));
            let lower = run.iter().rev().map(|point| edge(point, -1.0));
            format!("M{}Z", corners_text(upper.chain(lower), x, y))
        });
    areas.collect()
}

fn corners_text(corners: impl Iterator<Item = (f64, f64)>, x: &Scale, y: &Scale) -> String {
    let corners = corners.map(|(a, b)| format!("{:.2} {:.2}", x.at(a), y.at(b)));
    corners.collect::<Vec<_>>().join("L")
}

struct Bar<'a> {
    name: &'a str,
    start: f64,
    end: f64,
    /// Middle of the name.
    label: f64,
    /// Counted upwards from the plot.
    level: usize,
}

/// Bars whose names would touch are put above each other.
fn bars<'a>(spans: &'a [TraceSpan], x: &Scale) -> Vec<Bar<'a>> {
    let mut sorted: Vec<&TraceSpan> = spans.iter().collect();
    sorted.sort_by(|a, b| a.start.total_cmp(&b.start));
    // Right end of the last bar in every level.
    let mut occupied: Vec<f64> = Vec::new();
    let bars = sorted.into_iter().map(|span| {
        let (start, end) = (x.at(span.start), x.at(span.end));
        let half = 0.5 * LETTER_WIDTH * span.name.chars().count() as f64;
        // Inside of the image, if the name is not too long for it.
        let label = (0.5 * (start + end)).min(WIDTH - half).max(half);
        let (left, right) = (start.min(label - half), end.max(label + half));
        let free = occupied.iter().position(|end| *end < left);
        let level = free.unwrap_or(occupied.len());
        if level == occupied.len() {
            occupied.push(right);
        } else {
            occupied[level] = right;
        }
        Bar {
            name: &span.name,
            start,
            end,
            label,
            level,
        }
    });
    bars.collect()
}

#[cfg(test)]
#[path = "../tests/svg.rs"]
mod tests;
