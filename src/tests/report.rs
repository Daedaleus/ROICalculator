use super::*;
use crate::testutil::{
    application, corrected_report, limit, measurement, report, roi, rows, times, values,
};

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
        evaluate(
            &measurement(),
            &all,
            &Corrections::default(),
            limit(0.0),
            &[]
        ),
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
    let error = evaluate(
        &measurement,
        &BTreeSet::new(),
        &Corrections::default(),
        limit(0.0),
        &applications,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "application 2, ROI 4: the table ends at row 60"
    );
}

#[test]
fn corrections_change_means_and_are_listed() {
    let report = corrected_report();
    assert_eq!(report.applications[0].mean_amplitude, 50.0);
    let corrected: Vec<_> = report
        .corrected()
        .map(|(application, roi, _)| (application.number.0, roi.0))
        .collect();
    assert_eq!(corrected, [(1, 3), (2, 1)]);
}

#[test]
fn only_responding_rois_have_times() {
    let report = crate::testutil::corrected_report();
    let first = &report.applications[0];
    let times = first.times_to_peak().unwrap();
    assert_eq!(
        (times.count, times.mean),
        (1, 10.0),
        "ROI 3 does not respond"
    );
    assert_eq!(first.durations().unwrap().count, 1);
    assert_eq!(report.applications[1].times_to_peak(), None);
}
