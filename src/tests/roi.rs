use super::*;
use crate::testutil::{roi, rows, values};

#[test]
fn amplitude_is_the_rise_in_percent_of_the_baseline() {
    let result = RoiResult::new(15.0, 10.0).unwrap();
    assert_eq!(result.amplitude, 50.0);
}

#[test]
fn zero_baseline_is_an_error() {
    assert_eq!(RoiResult::new(15.0, 0.0), Err(RoiError::ZeroBaseline));
}

#[test]
fn baseline_is_the_mean_of_the_40_rows_before_the_start() {
    // 19 and 60 are just outside, 20 and 59 just inside of the baseline.
    let data = values(100, &[(19, 1000.0), (20, 30.0), (59, 50.0), (60, 1000.0)]);
    let result = roi(1, &data).evaluate(rows(60, 70)).unwrap();
    assert_eq!(result.baseline, (38.0 * 10.0 + 30.0 + 50.0) / 40.0);
}

#[test]
fn peak_is_the_highest_value_from_start_to_end() {
    for (row, peak) in [(59, 10.0), (60, 30.0), (70, 30.0), (71, 10.0)] {
        let data = values(100, &[(row, 30.0)]);
        let result = roi(1, &data).evaluate(rows(60, 70)).unwrap();
        assert_eq!(result.peak, peak, "row {row}");
    }
}

#[test]
fn range_must_be_inside_of_the_table() {
    let roi = roi(1, &values(100, &[]));
    assert!(roi.evaluate(rows(50, 100)).is_ok());
    let error = Err(RoiError::BeyondData { last_row: 100 });
    assert_eq!(roi.evaluate(rows(50, 101)), error);
    assert_eq!(roi.evaluate(rows(50, usize::MAX)), error);
}

#[test]
fn missing_values_keep_the_position_of_the_others() {
    let mut data: Vec<_> = values(100, &[(55, 20.0)]).into_iter().map(Some).collect();
    let evaluate = |data: &[Option<f64>], start, end| {
        Roi::new(RoiNumber(1), data.to_vec()).evaluate(rows(start, end))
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
