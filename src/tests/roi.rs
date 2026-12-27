use super::*;
use crate::testutil::{frames, roi, values};

#[test]
fn normalises_to_the_baseline() {
    let result = RoiResult::new(15.0, 10.0).unwrap();
    assert_eq!(result.normalized_baseline, 100.0);
    assert_eq!(result.normalized_peak, 150.0);
    assert_eq!(result.amplitude, 50.0);
}

#[test]
fn zero_baseline_is_an_error() {
    assert_eq!(RoiResult::new(15.0, 0.0), Err(RoiError::ZeroBaseline));
}

#[test]
fn baseline_is_the_mean_of_the_40_values_before_the_start() {
    // 9 and 50 are just outside, 10 and 49 just inside of the baseline.
    let data = values(100, &[(9, 1000.0), (10, 30.0), (49, 50.0), (50, 1000.0)]);
    let result = roi(&data).evaluate(frames(50, 60)).unwrap();
    assert_eq!(result.baseline, (38.0 * 10.0 + 30.0 + 50.0) / 40.0);
}

#[test]
fn peak_is_searched_three_values_later_without_the_end() {
    // Searched: 53 to 62.
    let data = values(100, &[(52, 99.0), (53, 20.0), (62, 30.0), (63, 99.0)]);
    let result = roi(&data).evaluate(frames(50, 60)).unwrap();
    assert_eq!(result.peak, 30.0);
}

#[test]
fn needs_enough_frames_for_the_baseline() {
    let roi = roi(&values(100, &[]));
    assert_eq!(
        roi.evaluate(frames(39, 60)),
        Err(RoiError::BaselineTooShort { start: 39 })
    );
    assert!(roi.evaluate(frames(40, 60)).is_ok());
}

#[test]
fn range_must_be_inside_of_the_data() {
    let roi = roi(&values(100, &[]));
    assert!(roi.evaluate(frames(50, 97)).is_ok());
    assert_eq!(
        roi.evaluate(frames(50, 98)),
        Err(RoiError::BeyondData {
            needed: 101,
            available: 100
        })
    );
    assert!(roi.evaluate(frames(50, usize::MAX)).is_err());
}

#[test]
fn missing_values_keep_the_position_of_the_others() {
    let mut data: Vec<_> = values(100, &[(55, 20.0)]).into_iter().map(Some).collect();
    data[54] = None;
    let result = Roi::new(data.clone()).evaluate(frames(50, 60)).unwrap();
    assert_eq!(result.peak, 20.0);

    data[20] = None;
    assert_eq!(
        Roi::new(data).evaluate(frames(50, 60)),
        Err(RoiError::MissingValue { index: 20 })
    );
}
