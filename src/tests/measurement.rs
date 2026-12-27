use super::*;
use crate::testutil::measurement;

#[test]
fn excluded_rois_are_left_out_and_the_others_keep_their_number() {
    let measurement = measurement();
    let numbers: Vec<usize> = measurement
        .included(&[RoiNumber(2)].into())
        .map(|roi| roi.number.0)
        .collect();
    assert_eq!(numbers, [1, 3]);
}

#[test]
fn mean_uses_the_existing_values_of_each_row() {
    let rois = [
        Roi::new(RoiNumber(1), vec![Some(1.0), None, None, Some(5.0)]),
        Roi::new(RoiNumber(2), vec![Some(3.0), Some(4.0)]),
    ];
    assert_eq!(Measurement::mean(&rois), [(2, 2.0), (3, 4.0), (5, 5.0)]);
}

#[test]
fn times_belong_to_table_rows() {
    let times = TimeAxis::new(vec![Some(0.0), None, Some(6.0)]);
    let at = [1, 2, 3, 4, 5].map(|row| times.at(row));
    assert_eq!(at, [None, Some(0.0), None, Some(6.0), None]);
}

#[test]
fn fingerprint_depends_on_the_values() {
    let original = measurement();
    assert_eq!(original.fingerprint(), measurement().fingerprint());
    let mut changed = measurement();
    changed.rois.pop();
    assert_ne!(original.fingerprint(), changed.fingerprint());
    assert_eq!(original.last_row(), 100);
}
