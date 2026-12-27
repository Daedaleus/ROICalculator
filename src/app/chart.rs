//! Signal over time, to check start and end of the applications at a glance.
//! The ROIs stay in the background, their mean stands out – and one ROI the
//! user looks at, with its peaks.

use std::collections::BTreeSet;

use eframe::egui::{Align2, CursorIcon, PointerButton, Pos2, Response, Ui};
use egui_plot::{
    HoverPosition, Line, LineStyle, MarkerShape, Plot, PlotPoint, PlotPoints, PlotTransform,
    Points, Span,
};

use super::theme;
use crate::evaluation::{ApplicationNumber, Measurement, Roi, RoiNumber, RoiResult, RowRange};
use crate::tr;

/// One ROI to look at, with its results for the applications.
pub struct Focused<'a> {
    pub roi: &'a Roi,
    pub results: Vec<&'a RoiResult>,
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
    pub fn show(
        &self,
        ui: &mut Ui,
        applications: &[(ApplicationNumber, RowRange)],
        last_row: usize,
        focused: Option<&Focused<'_>>,
        placing: Option<ApplicationNumber>,
    ) -> Option<ChartEvent> {
        let colors = theme::chart_colors(ui);
        // Edge under the pointer, from the last frame: it stays held, even if
        // the pointer is faster.
        let grip_id = ui.scope_id().with("grip");
        let grip: Option<Grip> = ui.data(|data| data.get_temp(grip_id)).flatten();
        let plot = Plot::new("signal")
            .height(theme::CHART_HEIGHT)
            .allow_scroll(false)
            // The left button only works on rows and peaks; the view must not
            // move by accident.
            .pan_pointer_button(PointerButton::Middle)
            .x_axis_label(tr!("chart.rows"))
            .y_axis_label(tr!("chart.signal"))
            .label_formatter(hover_text)
            .show(ui, |plot| {
                for (_, rows) in applications {
                    let base = rows.baseline();
                    let peak = rows.peak();
                    plot.span(
                        Span::new(tr!("chart.base"), edges(*base.start(), *base.end()))
                            .fill(colors.baseline)
                            .label_align(Align2::CENTER_TOP),
                    );
                    plot.span(
                        Span::new(tr!("chart.peak"), edges(*peak.start(), *peak.end()))
                            .fill(colors.peak)
                            .label_align(Align2::CENTER_TOP),
                    );
                }
                for (number, points) in &self.rois {
                    plot.line(
                        Line::new(tr!("chart.roi", roi = number.0), points.as_slice())
                            .color(colors.roi)
                            .width(theme::ROI_LINE_WIDTH),
                    );
                }
                plot.line(
                    Line::new(tr!("chart.mean"), self.mean.as_slice())
                        .color(colors.mean)
                        .width(theme::MEAN_LINE_WIDTH),
                );
                if let Some(Focused { roi, results }) = focused {
                    // Own points: an excluded ROI has no prepared line.
                    let name = tr!("chart.roi", roi = roi.number.0);
                    plot.line(
                        Line::new(&name, PlotPoints::Owned(plot_points(roi.points())))
                            .color(colors.focused)
                            .width(theme::FOCUSED_LINE_WIDTH),
                    );
                    for area in results.iter().filter_map(|result| result.area) {
                        let edges = [area.start, area.end].map(|edge| (edge.row, edge.baseline));
                        plot.line(
                            Line::new(tr!("chart.auc"), PlotPoints::Owned(plot_points(edges)))
                                .color(colors.focused)
                                .style(LineStyle::dashed_loose())
                                .width(theme::FOCUSED_LINE_WIDTH),
                        );
                    }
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
            });

        let (response, transform) = (plot.response, plot.transform);
        if !ui.input(|input| input.pointer.any_down()) {
            let next = response
                .hover_pos()
                .and_then(|pointer| edge_at(pointer, &transform, applications));
            ui.data_mut(|data| data.insert_temp(grip_id, next));
        }
        if let Some(application) = placing {
            if response.contains_pointer() {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
            let press = ui.input(|input| input.pointer.press_origin());
            return placed(&response, &transform, application, press, last_row);
        }
        if grip.is_some() && (response.contains_pointer() || response.dragged()) {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        let pointer = response.interact_pointer_pos()?;
        if let Some(grip) = grip {
            let row = transform.value_from_position(pointer).x;
            return response
                .dragged_by(PointerButton::Primary)
                .then(|| grip.moved(row, applications, last_row))?;
        }
        let roi = focused.filter(|_| response.clicked())?.roi;
        peak_at(pointer, &transform, applications, roi)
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

fn hover_text(hover: &HoverPosition<'_>) -> Option<String> {
    match hover {
        HoverPosition::NearDataPoint {
            plot_name,
            position,
            ..
        } => Some(tr!(
            "chart.point",
            name = plot_name,
            row = position.x,
            value = position.y : {:.1}
        )),
        HoverPosition::Elsewhere { .. } => None,
    }
}

#[cfg(test)]
#[path = "../tests/chart.rs"]
mod tests;
