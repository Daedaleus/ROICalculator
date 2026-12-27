//! Scale bar: a vertical line for the signal and a horizontal one for the time,
//! put where the drawing has space for it.

use super::svg::{FONT_SIZE, Scale, text};
use super::{FigureError, ScaleBar};
use crate::evaluation::{Trace, TraceAxis, TracePoint};

/// Around the scale bar, and between its lines and texts.
const SPACE: f64 = 12.0;
const TEXT_SPACE: f64 = 6.0;
const LETTER_WIDTH: f64 = 0.6 * FONT_SIZE;
const SECONDS: f64 = 60.0;

/// Size of the scale bar in the drawing.
pub struct Layout {
    /// 0 without times.
    bar_width: f64,
    bar_height: f64,
    time: String,
    signal: String,
}

/// Position found for a scale bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Left edge.
    x: f64,
    /// Free height below the upper edge of the plot.
    free: f64,
}

impl Layout {
    pub fn new(bar: ScaleBar, trace: &Trace, x: &Scale, y: &Scale) -> Result<Self, FigureError> {
        let bar_width = match trace.axis {
            TraceAxis::Seconds => x.length(SECONDS * bar.minutes),
            TraceAxis::Rows => 0.0,
        };
        let bar_height = y.length(bar.percent);
        let fits = |length: f64, scale: &Scale| length <= scale.size();
        let valid = bar.minutes > 0.0 && bar.percent > 0.0;
        if !valid || !fits(bar_width, x) || !fits(bar_height, y) {
            return Err(FigureError::ScaleBarSize);
        }
        Ok(Self {
            bar_width,
            bar_height,
            time: time_label(bar.minutes),
            signal: format!("{} %", bar.percent),
        })
    }

    fn width(&self) -> f64 {
        // The time is centered below its line and may be wider.
        let time = 0.5 * (self.bar_width + text_width(&self.time));
        let signal = self.bar_width + TEXT_SPACE + text_width(&self.signal);
        self.overhang() + time.max(signal) + 2.0 * SPACE
    }

    /// Part of the time on the left of its line.
    fn overhang(&self) -> f64 {
        (0.5 * (text_width(&self.time) - self.bar_width)).max(0.0)
    }

    pub fn height(&self) -> f64 {
        self.bar_height + TEXT_SPACE + FONT_SIZE + 2.0 * SPACE
    }

    /// Place with enough space above the signal as far right as possible, or
    /// the one with the most space.
    pub fn place(&self, points: &[TracePoint], x: &Scale, y: &Scale) -> Place {
        const STEP: f64 = 10.0;
        let width = self.width();
        let steps = ((x.size() - width) / STEP).max(0.0) as usize;
        let places = (0..=steps).map(|step| {
            let left = x.end() - width - step as f64 * STEP;
            let covered = points.iter().filter(|point| {
                let position = x.at(point.position);
                (left..=left + width).contains(&position)
            });
            let highest = covered
                .map(|point| y.at(point.mean + point.error.unwrap_or(0.0)))
                .fold(y.start(), f64::min);
            Place {
                x: left,
                free: highest - y.end(),
            }
        });
        let places: Vec<Place> = places.collect();
        let enough = places.iter().find(|place| place.free >= self.height());
        let most = || places.iter().max_by(|a, b| a.free.total_cmp(&b.free));
        // There is at least one place.
        enough.or_else(most).copied().unwrap_or(Place {
            x: x.end() - width,
            free: 0.0,
        })
    }

    /// Height missing at the place.
    pub fn missing(&self, place: Place) -> f64 {
        (self.height() - place.free).max(0.0)
    }

    /// `top` is the upper edge of the plot, including the missing height.
    pub fn draw(&self, place: Place, top: f64) -> Vec<String> {
        // In the middle of the free space.
        let free = place.free + self.missing(place);
        let upper = top + 0.5 * (free - self.height()) + SPACE;
        let lower = upper + self.bar_height;
        let left = place.x + SPACE + self.overhang();
        let right = left + self.bar_width;
        let mut parts = vec![
            format!(
                "<path d=\"M{right:.2} {upper:.2}V{lower:.2}H{left:.2}\" fill=\"none\" \
                 stroke=\"black\" stroke-width=\"2\"/>"
            ),
            text(
                right + TEXT_SPACE,
                0.5 * (upper + lower) + 0.35 * FONT_SIZE,
                "start",
                &self.signal,
            ),
        ];
        if self.bar_width > 0.0 {
            let middle = 0.5 * (left + right);
            let baseline = lower + TEXT_SPACE + 0.8 * FONT_SIZE;
            parts.push(text(middle, baseline, "middle", &self.time));
        }
        parts
    }
}

fn time_label(minutes: f64) -> String {
    if minutes < 1.0 {
        format!("{} s", (SECONDS * minutes).round())
    } else {
        format!("{minutes} min")
    }
}

fn text_width(text: &str) -> f64 {
    LETTER_WIDTH * text.chars().count() as f64
}

#[cfg(test)]
#[path = "../tests/scale_bar.rs"]
mod tests;
