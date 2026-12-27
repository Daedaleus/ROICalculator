use super::*;

/// A sample every two seconds; rows count from 2.
fn samples(values: impl IntoIterator<Item = f64>) -> Vec<Sample> {
    let values = values.into_iter().enumerate();
    let sample = |(index, value)| Sample {
        row: index + 2,
        time: 2.0 * index as f64,
        value,
    };
    values.map(sample).collect()
}

/// Triangle with a height of 50 at the index 60, 10 samples to each side.
fn triangle(index: usize) -> f64 {
    (50.0 - 5.0 * index.abs_diff(60) as f64).max(0.0)
}

#[test]
fn area_of_the_peak_above_a_level_baseline() {
    let samples = samples((0..120).map(|index| 100.0 + triangle(index)));
    let result = peak_area(&samples, 0..40, 60).unwrap();
    // Half of 20 samples of 2 s each times the height.
    assert!((result.area - 1000.0).abs() < 1e-9, "{result:?}");
    // The first smoothed value without a rise is one further.
    assert_eq!((result.start.row, result.end.row), (51, 73));
    assert_eq!(result.start.baseline, 100.0);
}

#[test]
fn baseline_follows_a_drift() {
    let drift = |index: usize| 100.0 + 0.1 * index as f64;
    let samples = samples((0..120).map(|index| drift(index) + triangle(index)));
    let result = peak_area(&samples, 0..40, 60).unwrap();
    assert!((result.area - 1000.0).abs() < 20.0, "{result:?}");
    assert!(result.end.baseline > result.start.baseline);
}

#[test]
fn noise_does_not_end_the_peak() {
    let noise = |index: usize| [3.0, -4.0, 1.0, 4.0, -3.0, -1.0][index % 6];
    let samples = samples((0..120).map(|index| 100.0 + noise(index) + triangle(index)));
    let result = peak_area(&samples, 0..40, 60).unwrap();
    assert!((result.area - 1000.0).abs() < 60.0, "{result:?}");
}

#[test]
fn other_peaks_do_not_count() {
    let other = |index: usize| {
        if (90..95).contains(&index) {
            500.0
        } else {
            0.0
        }
    };
    let samples = samples((0..160).map(|index| 100.0 + triangle(index) + other(index)));
    let result = peak_area(&samples, 0..40, 60).unwrap();
    assert!((result.area - 1000.0).abs() < 1e-9, "{result:?}");
}

#[test]
fn peak_at_the_end_of_the_table_uses_the_baseline_before() {
    let samples = samples((0..61).map(|index| 100.0 + triangle(index)));
    let result = peak_area(&samples, 0..40, 60).unwrap();
    assert!((result.area - 500.0).abs() < 1e-9, "{result:?}");
    assert_eq!(result.end.row, 62);
}

#[test]
fn needs_values_before_the_application() {
    assert_eq!(peak_area(&samples([1.0, 2.0]), 0..0, 1), None);
    assert_eq!(peak_area(&samples([1.0]), 0..40, 0), None);
}
