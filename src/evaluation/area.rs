//! Area of a single peak, close to "Integrate Peaks" of the Peak Analyzer in
//! OriginPro with a baseline drawn by hand: signal above a straight baseline,
//! integrated over the time from the rise of the peak until its return.

use std::ops::Range;

use super::rows::BASELINE_ROWS;

/// Points averaged when looking for the edges, so that noise doesn't end the
/// peak too early.
const SMOOTHING: usize = 3;
/// The signal has returned when it is less than this many standard deviations
/// above the baseline.
const NOISE_FACTOR: f64 = 3.0;
/// Samples after the peak in which the signal is expected to return.
const FOLLOWING: usize = 3 * BASELINE_ROWS;
/// Standard deviation of normally distributed noise per median deviation.
const DEVIATION_PER_MEDIAN: f64 = 1.4826;
/// The baseline depends on the edges and the edges on the baseline.
const PASSES: usize = 2;

/// One measured value with its table row and time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Sample {
    pub row: usize,
    pub time: f64,
    pub value: f64,
}

/// End of the integrated range with the height of the baseline there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    pub row: usize,
    /// In seconds.
    pub time: f64,
    pub baseline: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeakArea {
    /// Signal times seconds; values below the baseline count as negative.
    pub area: f64,
    pub start: Edge,
    pub end: Edge,
}

impl PeakArea {
    /// Seconds from the rise of the peak until its return.
    pub fn duration(&self) -> f64 {
        self.end.time - self.start.time
    }
}

/// Area of the peak at the index `peak`; `quiet` are the samples before the
/// application. `None` without values before it.
pub(super) fn peak_area(samples: &[Sample], quiet: Range<usize>, peak: usize) -> Option<PeakArea> {
    let level = median(samples.get(quiet.clone())?)?;
    // The signal may drift. Most of the lower values after the peak belong to
    // the baseline, even if it fades slowly or others follow.
    let following = &samples[peak..samples.len().min(peak + FOLLOWING)];
    let level_after = quantile(following, 0.25).unwrap_or(level).max(level);
    let deviations = samples[quiet].iter().map(|sample| Sample {
        value: (sample.value - level).abs(),
        ..*sample
    });
    let noise = DEVIATION_PER_MEDIAN * median(&deviations.collect::<Vec<_>>())?;
    let margin = NOISE_FACTOR * noise / (SMOOTHING as f64).sqrt();

    let (mut before, mut after) = (level, level_after);
    let (mut start, mut end) = (peak, peak);
    for _ in 0..PASSES {
        start = peak;
        while start > 0 && smoothed(samples, start) > before + margin {
            start -= 1;
        }
        end = peak;
        while end + 1 < samples.len() && smoothed(samples, end) > after + margin {
            end += 1;
        }
        before = median(left_of(samples, start)).unwrap_or(level);
        after = median(right_of(samples, end)).unwrap_or(level_after);
    }

    let line = line(
        (mean_time(left_of(samples, start)), before),
        (mean_time(right_of(samples, end)), after),
    );
    let edge = |index: usize| Edge {
        row: samples[index].row,
        time: samples[index].time,
        baseline: line(samples[index].time),
    };
    let above = |sample: &Sample| sample.value - line(sample.time);
    let trapezoids = samples[start..=end].windows(2).map(|pair| {
        let width = pair[1].time - pair[0].time;
        width * (above(&pair[0]) + above(&pair[1])) / 2.0
    });
    Some(PeakArea {
        area: trapezoids.fold(0.0, |sum, area| sum + area),
        start: edge(start),
        end: edge(end),
    })
}

fn left_of(samples: &[Sample], start: usize) -> &[Sample] {
    &samples[start.saturating_sub(BASELINE_ROWS)..start]
}

fn right_of(samples: &[Sample], end: usize) -> &[Sample] {
    &samples[end + 1..samples.len().min(end + 1 + BASELINE_ROWS)]
}

/// Mean of a value and its neighbours.
fn smoothed(samples: &[Sample], index: usize) -> f64 {
    let reach = SMOOTHING / 2;
    let near = &samples[index.saturating_sub(reach)..samples.len().min(index + reach + 1)];
    near.iter().map(|sample| sample.value).sum::<f64>() / near.len() as f64
}

fn median(samples: &[Sample]) -> Option<f64> {
    quantile(samples, 0.5)
}

/// Value below which the given share of the samples lies, interpolated.
fn quantile(samples: &[Sample], share: f64) -> Option<f64> {
    let mut values: Vec<f64> = samples.iter().map(|sample| sample.value).collect();
    values.sort_by(f64::total_cmp);
    let position = share * values.len().checked_sub(1)? as f64;
    let (lower, upper) = (position.floor() as usize, position.ceil() as usize);
    Some(values[lower] + (values[upper] - values[lower]) * position.fract())
}

fn mean_time(samples: &[Sample]) -> Option<f64> {
    let sum: f64 = samples.iter().map(|sample| sample.time).sum();
    (!samples.is_empty()).then_some(sum / samples.len() as f64)
}

/// Straight line through two points; horizontal if one has no time, because
/// the table starts or ends there.
fn line(from: (Option<f64>, f64), to: (Option<f64>, f64)) -> impl Fn(f64) -> f64 {
    let (origin, slope) = match (from.0, to.0) {
        (Some(start), Some(end)) if end > start => (start, (to.1 - from.1) / (end - start)),
        _ => (0.0, 0.0),
    };
    move |time| from.1 + slope * (time - origin)
}

#[cfg(test)]
#[path = "../tests/area.rs"]
mod tests;
