use super::*;

const FIRST: ApplicationNumber = ApplicationNumber(1);
const SECOND: ApplicationNumber = ApplicationNumber(2);
const ROI: RoiNumber = RoiNumber(7);

#[test]
fn one_correction_per_application_and_roi() {
    let mut corrections = Corrections::default();
    corrections.set(FIRST, ROI, Some(Correction::Peak(50)));
    corrections.set(FIRST, ROI, Some(Correction::NoResponse));
    assert_eq!(corrections.get(FIRST, ROI), Some(Correction::NoResponse));
    assert_eq!(corrections.get(SECOND, ROI), None);
    corrections.set(FIRST, ROI, None);
    assert!(corrections.is_empty());
}

#[test]
fn corrections_of_removed_applications_are_dropped() {
    let mut corrections = Corrections::default();
    corrections.set(FIRST, ROI, Some(Correction::NoResponse));
    corrections.set(SECOND, ROI, Some(Correction::NoResponse));
    corrections.truncate(FIRST);
    assert!(corrections.get(FIRST, ROI).is_some());
    assert!(corrections.get(SECOND, ROI).is_none());
}
