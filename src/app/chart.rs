//! Signal over time, to check start and end of the applications at a glance.
//! The ROIs stay in the background, their mean stands out – and one ROI the
//! user looks at, with its peaks.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use eframe::egui::{
    CursorIcon, FontId, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke, TextWrapMode,
    Ui, WidgetText, pos2, vec2,
};
use egui_plot::{
    AxisHints, FilledArea, HoverPosition, Line, LineStyle, MarkerShape, Plot, PlotPoint,
    PlotPoints, PlotTransform, PlotUi, Points, Span,
};

use super::state::Visible;
use super::theme::{self, Palette};
use crate::evaluation::{
    ApplicationNumber, Measurement, Roi, RoiNumber, RoiResult, RowRange, TimeAxis,
};
use crate::tr;

/// What the chart shows beside the prepared lines.
pub struct View<'a> {
    pub applications: &'a [(ApplicationNumber, RowRange)],
    /// Of the applications, in the same order.
    pub names: &'a [String],
    pub last_row: usize,
    pub times: &'a TimeAxis,
    pub focused: Option<Focused<'a>>,
    pub placing: Option<ApplicationNumber>,
    pub visible: Visible,
    pub height: f32,
}

/// One ROI to look at, with its results for the applications.
pub struct Focused<'a> {
    pub roi: &'a Roi,
    pub results: Vec<&'a RoiResult>,
    /// Of the applications the results belong to.
    pub rows: Vec<RowRange>,
}

/// Change made with the mouse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChartEvent {
    /// Start or end was dragged, or a new range is being dragged.
    Rows(ApplicationNumber, RowRange),
    /// A click set a new range.
    Placed(RowRange),
    /// The new range was dragged; it has the rows reported last.
    PlacingEnded,
    /// Another peak of the focused ROI was clicked, with its row.
    Peak(ApplicationNumber, usize),
}

/// Length of an application set with a single click.
const PLACED_ROWS: usize = 60;

/// Prepared points, so that nothing is calculated per frame.
pub struct Chart {
    rois: Vec<(RoiNumber, Vec<PlotPoint>)>,
    mean: Vec<PlotPoint>,
}

impl Chart {
    pub fn new(measurement: &Measurement, excluded: &BTreeSet<RoiNumber>) -> Self {
        let rois: Vec<&Roi> = measurement.included(excluded).collect();
        Self {
            rois: rois
                .iter()
                .map(|roi| (roi.number, plot_points(roi.points())))
                .collect(),
            mean: plot_points(Measurement::mean(rois)),
        }
    }

    /// Returns what the user changed with the mouse.
    pub fn show(&self, ui: &mut Ui, view: &View<'_>) -> Option<ChartEvent> {
        let colors = theme::palette(ui);
        let applications = view.applications;
        // Edge under the pointer, from the last frame: it stays held, even if
        // the pointer is faster.
        let grip_id = ui.scope_id().with("grip");
        let grip: Option<Grip> = ui.data(|data| data.get_temp(grip_id)).flatten();
        let names_size = vec2(ui.available_width(), theme::NAMES_HEIGHT);
        let (names, _) = ui.allocate_exact_size(names_size, Sense::hover());

        let roi = view.focused.as_ref().map(|focused| focused.roi);
        let mut plot = Plot::new(("signal", roi.map(|roi| roi.number.0)))
            .height(view.height)
            .allow_scroll(false)
            // The left button only works on rows and peaks; the view must not
            // move by accident.
            .pan_pointer_button(PointerButton::Middle)
            .show_grid([false, true])
            .grid_color(colors.grid)
            .custom_y_axes(vec![AxisHints::new_y().label_spacing(theme::LABEL_SPACING)])
            .x_axis_formatter(|mark, _| row_text(mark.value, view.times))
            .label_formatter(|hover| hover_text(hover, view.times));
        // The ROI fills the height; brighter ones may be cut off.
        if let Some(range) = view.focused.as_ref().and_then(value_range) {
            plot = plot.default_y_bounds(*range.start(), *range.end());
        }
        let plot = plot.show(ui, |plot| self.draw(plot, view, colors));

        let (response, transform) = (plot.response, plot.transform);
        paint_names(ui, names, &transform, view);
        if let Some(focused) = &view.focused {
            let painter = ui.painter().with_clip_rect(response.rect);
            paint_amplitudes(&painter, &transform, focused, colors);
        }
        if !ui.input(|input| input.pointer.any_down()) {
            let next = response
                .hover_pos()
                .and_then(|pointer| edge_at(pointer, &transform, applications));
            ui.data_mut(|data| data.insert_temp(grip_id, next));
        }
        if let Some(application) = view.placing {
            if response.contains_pointer() {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
            let press = ui.input(|input| input.pointer.press_origin());
            return placed(&response, &transform, application, press, view.last_row);
        }
        if grip.is_some() && (response.contains_pointer() || response.dragged()) {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        let pointer = response.interact_pointer_pos()?;
        if let Some(grip) = grip {
            let row = transform.value_from_position(pointer).x;
            return response
                .dragged_by(PointerButton::Primary)
                .then(|| grip.moved(row, applications, view.last_row))?;
        }
        let roi = roi.filter(|_| response.clicked())?;
        peak_at(pointer, &transform, applications, roi)
    }

    fn draw<'a>(&'a self, plot: &mut PlotUi<'a>, view: &View<'_>, colors: &Palette) {
        for (_, rows) in view.applications {
            let (base, peak) = (rows.baseline(), rows.peak());
            let base = Span::new("", edges(*base.start(), *base.end()));
            plot.span(base.fill(colors.base_rows).border_width(0.0));
            let peak = Span::new("", edges(*peak.start(), *peak.end()));
            let edge = Stroke::new(theme::EDGE_WIDTH, colors.accent);
            plot.span(peak.fill(colors.peak_rows).border(edge));
        }
        if view.visible.others {
            for (number, points) in &self.rois {
                plot.line(
                    Line::new(tr!("chart.roi", roi = number.0), points.as_slice())
                        .color(colors.others)
                        .width(theme::ROI_LINE_WIDTH),
                );
            }
        }
        if let Some(focused) = &view.focused {
            draw_areas(plot, focused, colors);
            draw_thresholds(plot, focused, colors);
        }
        if view.visible.mean {
            plot.line(
                Line::new(tr!("chart.mean"), self.mean.as_slice())
                    .color(colors.accent)
                    .width(theme::MEAN_LINE_WIDTH),
            );
        }
        if let Some(Focused { roi, results, .. }) = &view.focused {
            // Own points: an excluded ROI has no prepared line.
            let name = tr!("chart.roi", roi = roi.number.0);
            plot.line(
                Line::new(&name, PlotPoints::Owned(plot_points(roi.points())))
                    .color(colors.focused)
                    .width(theme::FOCUSED_LINE_WIDTH),
            );
            let peaks = results
                .iter()
                .filter_map(|result| Some((result.peak_row?, result.peak)));
            plot.points(
                Points::new(name, PlotPoints::Owned(plot_points(peaks)))
                    .shape(MarkerShape::Circle)
                    .radius(theme::PEAK_MARKER_RADIUS)
                    .color(colors.focused),
            );
        }
    }
}

/// Areas under the curve with their baseline.
fn draw_areas(plot: &mut PlotUi<'_>, focused: &Focused<'_>, colors: &Palette) {
    for area in focused.results.iter().filter_map(|result| result.area) {
        let (start, end) = (area.start, area.end);
        let slope = (end.baseline - start.baseline) / (end.row - start.row).max(1) as f64;
        let points = focused.roi.points();
        let points: Vec<_> = points
            .filter(|(row, _)| (start.row..=end.row).contains(row))
            .collect();
        let rows: Vec<f64> = points.iter().map(|(row, _)| *row as f64).collect();
        let base = |row: f64| start.baseline + slope * (row - start.row as f64);
        let base: Vec<f64> = rows.iter().map(|row| base(*row)).collect();
        let values: Vec<f64> = points.iter().map(|(_, value)| *value).collect();
        plot.add(
            FilledArea::new("", &rows, &base, &values)
                .fill_color(colors.focused.gamma_multiply(0.35)),
        );
        let edges = [start, end].map(|edge| (edge.row, edge.baseline));
        plot.line(
            Line::new(tr!("chart.auc"), PlotPoints::Owned(plot_points(edges)))
                .color(colors.focused)
                .style(LineStyle::dashed_loose())
                .width(theme::FOCUSED_LINE_WIDTH),
        );
    }
}

/// Signal at which a response begins, from the start to the end of each
/// application.
fn draw_thresholds(plot: &mut PlotUi<'_>, focused: &Focused<'_>, colors: &Palette) {
    for (result, rows) in focused.results.iter().zip(&focused.rows) {
        let level = result.threshold_level();
        let line = [rows.start(), rows.end()].map(|row| (row, level));
        plot.line(
            Line::new(tr!("chart.threshold"), PlotPoints::Owned(plot_points(line)))
                .color(colors.text)
                .style(LineStyle::dashed_dense())
                .width(theme::FOCUSED_LINE_WIDTH),
        );
    }
}

/// Names above their application, shortened before the next one.
fn paint_names(ui: &Ui, area: Rect, transform: &PlotTransform, view: &View<'_>) {
    let mut names: Vec<_> = view
        .applications
        .iter()
        .zip(view.names)
        .map(|((_, rows), name)| (transform.position_from_point_x(rows.start() as f64), name))
        .collect();
    names.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let frame = transform.frame().x_range();
    for (index, (x, name)) in names.iter().enumerate() {
        let end = names.get(index + 1).map_or(area.right(), |(next, _)| *next);
        let width = end - x - ui.spacing().item_spacing.x;
        if !frame.contains(*x) || width <= 0.0 {
            continue;
        }
        let galley = WidgetText::from(theme::strong_body(*name)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            width,
            eframe::egui::TextStyle::Body,
        );
        let color = theme::palette(ui).accent;
        ui.painter().galley(pos2(*x, area.top()), galley, color);
    }
}

/// Amplitudes beside their peaks.
fn paint_amplitudes(
    painter: &Painter,
    transform: &PlotTransform,
    focused: &Focused<'_>,
    colors: &Palette,
) {
    for result in &focused.results {
        let Some(row) = result.peak_row else {
            continue;
        };
        let peak = transform.position_from_point(&PlotPoint::new(row as f64, result.peak));
        let text = tr!("chart.amplitude", amplitude = result.amplitude : {:.0});
        let font = FontId::new(13.0, theme::strong_family());
        let galley = painter.layout_no_wrap(text, font, colors.focused_text);
        // Inside of the chart, also at its edges.
        let size = galley.size() + vec2(10.0, 4.0);
        let space = painter.clip_rect();
        let left = (peak.x + 11.0).min(space.right() - size.x);
        let top = (peak.y - 25.0).max(space.top() + 2.0);
        let label = Rect::from_min_size(pos2(left, top), size);
        painter.rect_filled(label, theme::CORNER_RADIUS, colors.page);
        painter.galley(label.min + vec2(5.0, 2.0), galley, colors.focused_text);
    }
}

/// Values of the ROI and its thresholds with some space above and below.
fn value_range(focused: &Focused<'_>) -> Option<RangeInclusive<f64>> {
    let (low, high) = low_and_high(focused.roi)?;
    let thresholds = focused.results.iter().map(|r| r.threshold_level());
    let high = thresholds.fold(high, f64::max);
    let space = (0.12 * (high - low)).max(0.01 * high.abs()).max(1e-6);
    Some(low - space..=high + 1.5 * space)
}

fn low_and_high(roi: &Roi) -> Option<(f64, f64)> {
    roi.points()
        .map(|(_, value)| (value, value))
        .reduce(|(low, high), (value, _)| (low.min(value), high.max(value)))
}

/// Small line without axes for the list of ROIs.
pub struct Sparkline(Vec<Pos2>);

impl Sparkline {
    const POINTS: usize = 70;
    /// Smaller changes, relative to the lowest value, do not fill the height:
    /// noise must not look like a response.
    const FULL_HEIGHT: f64 = 0.3;

    pub fn new(roi: &Roi) -> Self {
        let Some((low, high)) = low_and_high(roi) else {
            return Self(Vec::new());
        };
        let height = (high - low)
            .max(Self::FULL_HEIGHT * low.abs())
            .max(f64::MIN_POSITIVE);
        let points: Vec<_> = roi.points().collect();
        // The highest value of each part, so that no peak is lost.
        let parts = points.chunks(points.len().div_ceil(Self::POINTS));
        let last_row = roi.last_row() as f64;
        let points = parts.map(|part| {
            let highest = part.iter().map(|(_, value)| *value).fold(low, f64::max);
            let x = part[0].0 as f64 / last_row;
            pos2(x as f32, 1.0 - ((highest - low) / height) as f32)
        });
        Self(points.collect())
    }

    pub fn paint(&self, painter: &Painter, area: Rect, stroke: Stroke) {
        let points = self.0.iter();
        let points = points.map(|point| area.lerp_inside(point.to_vec2()));
        painter.line(points.collect(), stroke);
    }
}

/// New range from the pressed row to the pointer. A click without dragging
/// gives a usual length, to be adjusted at the edges.
fn placed(
    response: &Response,
    transform: &PlotTransform,
    application: ApplicationNumber,
    press: Option<Pos2>,
    last_row: usize,
) -> Option<ChartEvent> {
    // Negative positions become 0.
    let row_at = |x: f32| {
        let position = Pos2::new(x, response.rect.center().y);
        transform.value_from_position(position).x.round() as usize
    };
    let row = row_at(response.interact_pointer_pos()?.x);
    if response.clicked() {
        return RowRange::between(row, row + PLACED_ROWS, last_row).map(ChartEvent::Placed);
    }
    if response.drag_stopped_by(PointerButton::Primary) {
        return Some(ChartEvent::PlacingEnded);
    }
    if !response.dragged_by(PointerButton::Primary) {
        return None;
    }
    let rows = RowRange::between(row_at(press?.x), row, last_row)?;
    Some(ChartEvent::Rows(application, rows))
}

/// Edge of an application that can be dragged.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grip {
    application: ApplicationNumber,
    edge: Edge,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Edge {
    Start,
    End,
}

impl Grip {
    /// `None` if the edge stays in its row.
    fn moved(
        self,
        row: f64,
        applications: &[(ApplicationNumber, RowRange)],
        last_row: usize,
    ) -> Option<ChartEvent> {
        let number = self.application;
        let (_, rows) = applications.iter().find(|(n, _)| *n == number)?;
        // Edges are drawn between the rows, see `edges`. Negative positions
        // become 0.
        let moved = match self.edge {
            Edge::Start => rows.with_start((row + 0.5).round() as usize),
            Edge::End => rows.with_end((row - 0.5).round() as usize, last_row),
        };
        (moved != *rows).then_some(ChartEvent::Rows(number, moved))
    }
}

fn edge_at(
    pointer: Pos2,
    transform: &PlotTransform,
    applications: &[(ApplicationNumber, RowRange)],
) -> Option<Grip> {
    applications
        .iter()
        .flat_map(|(application, rows)| {
            let edges = edges(rows.start(), rows.end());
            [(Edge::Start, *edges.start()), (Edge::End, *edges.end())].map(|(edge, x)| {
                let distance = (transform.position_from_point_x(x) - pointer.x).abs();
                let application = *application;
                (distance, Grip { application, edge })
            })
        })
        .filter(|(distance, _)| *distance <= theme::GRIP_DISTANCE)
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, grip)| grip)
}

/// Peak of the ROI next to a click. The click has to be near the line: a
/// double click resets the view and must not change a peak.
fn peak_at(
    pointer: Pos2,
    transform: &PlotTransform,
    applications: &[(ApplicationNumber, RowRange)],
    roi: &Roi,
) -> Option<ChartEvent> {
    let row_at = |x: f32| transform.value_from_position(Pos2::new(x, pointer.y)).x;
    let first = row_at(pointer.x - theme::PEAK_CLICK_DISTANCE).ceil() as usize;
    let last = row_at(pointer.x + theme::PEAK_CLICK_DISTANCE).floor() as usize;
    applications.iter().find_map(|(application, rows)| {
        let near = first.max(rows.start())..=last.min(rows.end());
        let (row, value) = roi.highest(near)?;
        let peak = transform.position_from_point(&PlotPoint::new(row as f64, value));
        let hit = (peak.y - pointer.y).abs() <= 2.0 * theme::PEAK_CLICK_DISTANCE;
        hit.then_some(ChartEvent::Peak(*application, row))
    })
}

fn plot_points(points: impl IntoIterator<Item = (usize, f64)>) -> Vec<PlotPoint> {
    points
        .into_iter()
        .map(|(row, value)| PlotPoint::new(row as f64, value))
        .collect()
}

/// Edges of a span between the rows, so that single rows are visible, too.
fn edges(first: usize, last: usize) -> std::ops::RangeInclusive<f64> {
    first as f64 - 0.5..=last as f64 + 0.5
}

fn hover_text(hover: &HoverPosition<'_>, times: &TimeAxis) -> Option<String> {
    match hover {
        HoverPosition::NearDataPoint {
            plot_name,
            position,
            ..
        } => Some(tr!(
            "chart.point",
            name = plot_name,
            row = row_text(position.x, times),
            value = position.y : {:.1}
        )),
        HoverPosition::Elsewhere { .. } => None,
    }
}

/// Row as in Excel, which the user enters, and below it its time. Empty between
/// two rows.
fn row_text(row: f64, times: &TimeAxis) -> String {
    if row < 0.0 || row.fract() != 0.0 {
        return String::new();
    }
    let text = tr!("chart.row", row = row);
    let Some(seconds) = times.at(row as usize) else {
        return text;
    };
    // Recorded times are often a little off, e.g. 2.99998.
    let decimals = usize::from((seconds - seconds.round()).abs() >= 0.05);
    let seconds = format!("{seconds:.decimals$}");
    format!("{text}\n{}", tr!("chart.seconds", seconds = seconds))
}

#[cfg(test)]
#[path = "../tests/chart.rs"]
mod tests;
