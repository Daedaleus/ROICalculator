use super::*;
use crate::testutil::{limit, roi, rows, times, values};

fn evaluate(roi: &Roi, start: usize, end: usize) -> Result<RoiResult, RoiError> {
    roi.evaluate(rows(start, end), &times(100))
}

#[test]
fn amplitude_is_the_rise_in_percent_of_the_baseline() {
    let data = values(100, &[(65, 15.0), (67, 15.0)]);
    let result = evaluate(&roi(1, &data), 60, 70).unwrap();
    assert_eq!(result.amplitude, 50.0);
    assert_eq!(result.peak_row, Some(65), "first row with the peak");
}

#[test]
fn zero_baseline_is_an_error() {
    let result = evaluate(&roi(1, &[0.0; 99]), 60, 70);
    assert_eq!(result, Err(RoiError::ZeroBaseline));
}

#[test]
fn area_belongs_to_the_used_peak() {
    // Rows are 2 s apart: triangles of 200 % and 150 % over 4 s, only one of
    // them counts.
    let roi = roi(1, &values(100, &[(62, 30.0), (68, 25.0)]));
    let automatic = evaluate(&roi, 60, 70).unwrap();
    assert_eq!(automatic.auc(), Some(400.0));
    let correction = Some(Correction::Peak(68));
    let corrected = roi.evaluate_with(rows(60, 70), &times(100), limit(0.0), correction);
    assert_eq!(corrected.unwrap().auc(), Some(300.0));
}

#[test]
fn area_needs_times() {
    let data = roi(1, &values(100, &[]));
    assert_eq!(evaluate(&data, 60, 61).unwrap().auc(), Some(0.0));
    let without_times = data.evaluate(rows(60, 70), &TimeAxis::default());
    assert_eq!(without_times.unwrap().auc(), None);
}

#[test]
fn baseline_is_the_mean_of_the_40_rows_before_the_start() {
    // 19 and 60 are just outside, 20 and 59 just inside of the baseline.
    let data = values(100, &[(19, 1000.0), (20, 30.0), (59, 50.0), (60, 1000.0)]);
    let result = evaluate(&roi(1, &data), 60, 70).unwrap();
    assert_eq!(result.baseline, (38.0 * 10.0 + 30.0 + 50.0) / 40.0);
}

#[test]
fn peak_is_the_highest_value_from_start_to_end() {
    for (row, peak) in [(59, 10.0), (60, 30.0), (70, 30.0), (71, 10.0)] {
        let data = values(100, &[(row, 30.0)]);
        let result = evaluate(&roi(1, &data), 60, 70).unwrap();
        assert_eq!(result.peak, peak, "row {row}");
    }
}

#[test]
fn range_must_be_inside_of_the_table() {
    let roi = roi(1, &values(100, &[]));
    assert!(evaluate(&roi, 50, 100).is_ok());
    let error = Err(RoiError::BeyondData { last_row: 100 });
    assert_eq!(evaluate(&roi, 50, 101), error);
    assert_eq!(evaluate(&roi, 50, usize::MAX), error);
}

#[test]
fn missing_values_keep_the_position_of_the_others() {
    let mut data: Vec<_> = values(100, &[(55, 20.0)]).into_iter().map(Some).collect();
    let evaluate = |data: &[Option<f64>], start, end| {
        evaluate(&Roi::new(RoiNumber(1), data.to_vec()), start, end)
    };
    data[54 - FIRST_ROW] = None;
    assert_eq!(evaluate(&data, 50, 60).unwrap().peak, 20.0);
    assert_eq!(
        evaluate(&data, 54, 54),
        Err(RoiError::MissingValue { row: 54 })
    );

    data[20 - FIRST_ROW] = None;
    assert_eq!(
        evaluate(&data, 50, 60),
        Err(RoiError::MissingValue { row: 20 })
    );
}

#[test]
fn points_carry_their_table_row() {
    let roi = Roi::new(RoiNumber(1), vec![Some(1.0), None, Some(3.0)]);
    assert_eq!(roi.points().collect::<Vec<_>>(), [(2, 1.0), (4, 3.0)]);
    assert_eq!(roi.last_row(), 4);
}

#[test]
fn corrections_replace_the_highest_value() {
    let roi = roi(1, &values(100, &[(62, 30.0), (68, 25.0)]));
    let corrected = |correction| {
        roi.evaluate_with(rows(60, 70), &times(100), limit(0.0), Some(correction))
            .unwrap()
    };
    let peak = corrected(Correction::Peak(68));
    assert_eq!(
        (peak.peak, peak.peak_row, peak.amplitude),
        (25.0, Some(68), 150.0)
    );
    assert!(peak.correction.is_some());

    let none = corrected(Correction::NoResponse);
    assert_eq!((none.peak, none.peak_row), (none.baseline, None));
    assert_eq!((none.amplitude, none.auc()), (0.0, Some(0.0)));
}

#[test]
fn corrected_peaks_outside_of_the_application_do_not_count() {
    let roi = roi(1, &values(100, &[(62, 30.0)]));
    let correction = Some(Correction::Peak(71));
    let result = roi.evaluate_with(rows(60, 70), &times(100), limit(0.0), correction);
    assert_eq!(result, evaluate(&roi, 60, 70));
}

#[test]
fn small_rises_and_single_rows_are_no_response() {
    let evaluate = |exceptions: &[(usize, f64)], correction| {
        let roi = roi(1, &values(100, exceptions));
        roi.evaluate_with(rows(60, 70), &times(100), limit(6.0), correction)
            .unwrap()
    };
    // Means of three rows: +5 %, +10 %.
    let noise = [(65, 11.5)];
    let reaction = [(64, 11.0), (65, 11.0), (66, 11.0)];
    let result = evaluate(&noise, None);
    assert_eq!((result.peak_row, result.amplitude), (None, 0.0));
    assert_eq!((result.auc(), result.correction), (Some(0.0), None));
    assert_eq!(evaluate(&reaction, None).peak_row, Some(64));

    let by_hand = Some(Correction::Peak(65));
    assert_eq!(evaluate(&noise, by_hand).peak_row, Some(65));
}

#[test]
fn the_limit_works_with_fewer_than_three_rows() {
    let roi = roi(1, &values(100, &[(60, 15.0)]));
    let result = roi.evaluate_with(rows(60, 60), &times(100), limit(6.0), None);
    assert_eq!(result.unwrap().peak, 15.0);
}

#[test]
fn times_belong_to_a_response() {
    let data = roi(1, &values(100, &[(65, 30.0)]));
    let result = evaluate(&data, 60, 70).unwrap();
    assert_eq!(result.time_to_peak(), Some(10.0));
    let area = result.area.unwrap();
    let between = 2.0 * (area.end.row - area.start.row) as f64;
    assert_eq!(result.duration(), Some(between));

    let correction = Some(Correction::Peak(68));
    let later = data.evaluate_with(rows(60, 70), &times(100), limit(0.0), correction);
    assert_eq!(later.unwrap().time_to_peak(), None, "no rise there");
    let correction = Some(Correction::NoResponse);
    let none = data.evaluate_with(rows(60, 70), &times(100), limit(0.0), correction);
    let none = none.unwrap();
    assert_eq!((none.time_to_peak(), none.duration()), (None, None));
    let without_times = data.evaluate(rows(60, 70), &TimeAxis::default()).unwrap();
    assert_eq!(without_times.time_to_peak(), None);
}

#[test]
fn a_peak_within_the_noise_has_no_duration() {
    let noise = |row: usize| if row % 2 == 0 { 9.0 } else { 11.0 };
    let mut data: Vec<f64> = (2..=100).map(noise).collect();
    data[65 - 2] = 12.0;
    let result = evaluate(&roi(1, &data), 60, 70).unwrap();
    assert_eq!(result.peak_row, Some(65));
    assert_eq!(result.time_to_peak(), Some(10.0));
    assert_eq!(result.duration(), None);
}

#[test]
fn compared_with_the_first_response() {
    assert_eq!(percent_of_first(30.0, 40.0), Some(75.0));
    assert_eq!(percent_of_first(0.0, 40.0), Some(0.0));
    assert_eq!(percent_of_first(30.0, 0.0), None, "no reference");
}

/// Baseline of 100 with a noise of 14.826 in single rows, and a peak over
/// three rows.
fn noisy(peak: f64) -> Roi {
    let value = |row: usize| match row {
        64..=66 => peak,
        _ if row % 2 == 0 => 90.0,
        _ => 110.0,
    };
    roi(1, &(2..=100).map(value).collect::<Vec<_>>())
}

#[test]
fn a_response_has_to_stand_out_from_the_noise() {
    let rule = |limit, noise_factor| ResponseRule {
        limit,
        noise_factor,
    };
    let evaluate = |peak, rule| {
        let result = noisy(peak).evaluate_with(rows(60, 70), &times(100), rule, None);
        result.unwrap()
    };
    // 4 x 14.826 / sqrt(3) = 34.2 %
    let weak = evaluate(134.0, rule(5.0, 4.0));
    assert_eq!((weak.amplitude, weak.peak_row), (0.0, None));
    assert!((weak.noise_percent() - 14.826).abs() < 1e-9);
    assert!((weak.threshold - 34.239).abs() < 1e-3);
    assert!((weak.threshold_level() - 134.239).abs() < 1e-3);
    assert_eq!(evaluate(135.0, rule(5.0, 4.0)).amplitude, 35.0);
    // Both parts count, and each can be turned off.
    assert!(!evaluate(135.0, rule(40.0, 4.0)).responds());
    assert!(evaluate(134.0, rule(5.0, 0.0)).responds());
}

#[test]
fn corrections_by_hand_ignore_the_noise() {
    let rule = ResponseRule {
        limit: 5.0,
        noise_factor: 50.0,
    };
    let correction = Some(Correction::Peak(65));
    let result = noisy(134.0).evaluate_with(rows(60, 70), &times(100), rule, correction);
    assert_eq!(result.unwrap().amplitude, 34.0);
}
