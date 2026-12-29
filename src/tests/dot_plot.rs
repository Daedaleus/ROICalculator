use super::*;

#[test]
fn axis_has_round_steps_and_contains_all_values() {
    let axis = |values: &[f64]| {
        let Axis { low, high, step } = Axis::of(values.iter().copied());
        (low, high, step)
    };
    assert_eq!(axis(&[12.0, 201.0]), (0.0, 250.0, 50.0));
    assert_eq!(axis(&[100.0]), (0.0, 100.0, 20.0));
    assert_eq!(axis(&[-7.0, 90.0]), (-20.0, 100.0, 20.0));
    let (low, high, step) = axis(&[]);
    assert!(low == 0.0 && high >= step && step > 0.0);
}

#[test]
fn dots_stay_in_their_column() {
    assert_eq!(offset(0), 0.0);
    assert!((0..500).all(|number| offset(number).abs() <= 0.5));
}
