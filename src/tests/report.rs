use super::*;
use crate::testutil::{application, measurement, report, roi, rows, times, values};

#[test]
fn evaluates_every_included_roi_for_every_application() {
    let report = report();
    assert_eq!(report.rois, [RoiNumber(1), RoiNumber(3)]);
    assert_eq!(report.excluded, [RoiNumber(2)]);
    let [first, second] = report.applications.as_slice() else {
        panic!("two applications expected");
    };
    assert_eq!(
        first.application,
        application(1, "Substance A", rows(42, 50))
    );
    let amplitudes: Vec<f64> = first.results.iter().map(|r| r.amplitude).collect();
    assert_eq!(amplitudes, [100.0, 300.0]);
    assert_eq!(first.mean_amplitude, 200.0);
    // Triangles of 100 % and 300 % over 4 s.
    assert_eq!(first.mean_auc, Some(400.0));
    assert_eq!(second.application.number, ApplicationNumber(2));
    assert_eq!(second.mean_amplitude, 0.0);
}

#[test]
fn needs_an_included_roi() {
    let all = [1, 2, 3].map(RoiNumber).into();
    assert_eq!(
        evaluate(&measurement(), &all, &[]),
        Err(EvaluationError::NoRois)
    );
}

#[test]
fn error_names_application_and_roi() {
    let measurement = Measurement {
        rois: vec![roi(1, &values(100, &[])), roi(4, &values(60, &[]))],
        times: times(100),
    };
    let applications = [
        application(1, "", rows(42, 50)),
        application(2, "", rows(60, 70)),
    ];
    let error = evaluate(&measurement, &BTreeSet::new(), &applications).unwrap_err();
    assert_eq!(
        error.to_string(),
        "application 2, ROI 4: the table ends at row 60"
    );
}
