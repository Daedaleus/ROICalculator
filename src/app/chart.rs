//! Signal over time, to check start and end of the applications at a glance.
//! The ROIs stay in the background, their mean stands out – and one ROI the
//! user looks at, with its peaks.

use std::collections::BTreeSet;

use eframe::egui::{Align2, Ui};
use egui_plot::{HoverPosition, Line, MarkerShape, Plot, PlotPoint, PlotPoints, Points, Span};

use super::theme;
use crate::evaluation::{Measurement, Roi, RoiNumber, RoiResult, RowRange};
use crate::tr;

/// One ROI to look at, with its results for the applications.
pub struct Focused<'a> {
    pub roi: &'a Roi,
    pub results: Vec<&'a RoiResult>,
}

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

    pub fn show(
        &self,
        ui: &mut Ui,
        applications: impl Iterator<Item = RowRange>,
        focused: Option<Focused<'_>>,
    ) {
        let colors = theme::chart_colors(ui);
        Plot::new("signal")
            .height(theme::CHART_HEIGHT)
            .allow_scroll(false)
            .x_axis_label(tr!("chart.rows"))
            .y_axis_label(tr!("chart.signal"))
            .label_formatter(hover_text)
            .show(ui, |plot| {
                for rows in applications {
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
                    let peaks = results.iter().map(|result| (result.peak_row, result.peak));
                    plot.points(
                        Points::new(name, PlotPoints::Owned(plot_points(peaks)))
                            .shape(MarkerShape::Circle)
                            .radius(theme::PEAK_MARKER_RADIUS)
                            .color(colors.focused),
                    );
                }
            });
    }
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
