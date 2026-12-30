//! Noise of a signal, estimated so that single peaks hardly count.

/// Standard deviation of normally distributed noise per median deviation.
const DEVIATION_PER_MEDIAN: f64 = 1.4826;

/// Standard deviation of the noise: from the median distance to the median, so
/// that a few high values do not change it. `None` without values.
pub(super) fn noise(values: &[f64]) -> Option<f64> {
    let level = median(values)?;
    let deviations: Vec<f64> = values.iter().map(|value| (value - level).abs()).collect();
    Some(DEVIATION_PER_MEDIAN * median(&deviations)?)
}

pub(super) fn median(values: &[f64]) -> Option<f64> {
    quantile(values, 0.5)
}

/// Value below which the given share of the values lies, interpolated.
pub(super) fn quantile(values: &[f64], share: f64) -> Option<f64> {
    let mut values = values.to_vec();
    values.sort_by(f64::total_cmp);
    let position = share * values.len().checked_sub(1)? as f64;
    let (lower, upper) = (position.floor() as usize, position.ceil() as usize);
    Some(values[lower] + (values[upper] - values[lower]) * position.fract())
}

#[cfg(test)]
#[path = "../tests/noise.rs"]
mod tests;
