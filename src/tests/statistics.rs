use super::*;

#[test]
fn mean_and_spread_of_a_sample() {
    let result = Statistics::of(&[2.0, 4.0, 4.0, 6.0]).unwrap();
    assert_eq!((result.count, result.mean), (4, 4.0));
    let deviation = (8.0_f64 / 3.0).sqrt();
    assert_eq!(result.deviation, Some(deviation));
    assert_eq!(result.error(), Some(deviation / 2.0));
}

#[test]
fn one_value_has_no_spread() {
    let result = Statistics::of(&[5.0]).unwrap();
    assert_eq!(
        (result.mean, result.deviation, result.error()),
        (5.0, None, None)
    );
    assert_eq!(Statistics::of(&[]), None);
}
