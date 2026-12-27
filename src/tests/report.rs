use super::*;
use crate::testutil::{frames, report, roi, values};

#[test]
fn evaluates_every_roi_for_every_application() {
    let report = report();
    assert_eq!(report.roi_count, 2);
    let [first, second] = report.applications.as_slice() else {
        panic!("two applications expected");
    };
    assert_eq!(first.number, ApplicationNumber(1));
    assert_eq!(first.frames, frames(40, 50));
    let amplitudes: Vec<f64> = first.results.iter().map(|r| r.amplitude).collect();
    assert_eq!(amplitudes, [100.0, 300.0]);
    assert_eq!(first.mean_amplitude, 200.0);
    assert_eq!(second.number, ApplicationNumber(2));
}

/// Results of the Python predecessor RoiCalc for the same values.
#[test]
fn matches_the_python_predecessor() {
    let measured = |factor: usize| {
        let values: Vec<f64> = (0..200)
            .map(|frame| 50.0 + (frame * factor % 23) as f64 * 1.5)
            .collect();
        roi(&values)
    };
    let report = evaluate(
        &[measured(7), measured(11)],
        &[frames(45, 60), frames(120, 131)],
    )
    .unwrap();
    let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a} instead of {b}");
    let expected = [
        (25.06054363877645, [(66.6125, 83.0), (66.125, 83.0)]),
        (21.7916327423088, [(66.65, 83.0), (65.9375, 78.5)]),
    ];
    for (application, (mean_amplitude, results)) in report.applications.iter().zip(expected) {
        close(application.mean_amplitude, mean_amplitude);
        for (result, (baseline, peak)) in application.results.iter().zip(results) {
            close(result.baseline, baseline);
            close(result.peak, peak);
        }
    }
}

#[test]
fn needs_rois() {
    assert_eq!(
        evaluate(&[], &[frames(50, 60)]),
        Err(EvaluationError::NoRois)
    );
}

#[test]
fn error_names_application_and_roi() {
    let rois = [roi(&values(100, &[])), roi(&values(60, &[]))];
    let error = evaluate(&rois, &[frames(40, 50), frames(60, 70)]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "application 2, ROI 2: range needs 73 values, the table has 60"
    );
}
