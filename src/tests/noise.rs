use super::*;

#[test]
fn single_high_values_hardly_count() {
    let mut values: Vec<f64> = (0..40).map(|i| f64::from(i % 2) * 2.0).collect();
    assert_eq!(noise(&values), Some(1.4826));
    values[7] = 1000.0;
    assert_eq!(noise(&values), Some(1.4826));
}

#[test]
fn a_constant_signal_has_no_noise() {
    assert_eq!(noise(&[5.0; 40]), Some(0.0));
    assert_eq!(noise(&[]), None);
}
