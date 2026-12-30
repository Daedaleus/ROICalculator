use super::*;
use crate::testutil::report;

/// Amplitudes of two ROIs for three applications.
fn compared(reference: Reference) -> Vec<Vec<Option<f64>>> {
    let mut report = report();
    report.applications.push(report.applications[1].clone());
    let amplitudes = [[10.0, 0.0], [40.0, 20.0], [20.0, 5.0]];
    for (application, amplitudes) in report.applications.iter_mut().zip(amplitudes) {
        for (result, amplitude) in application.results.iter_mut().zip(amplitudes) {
            result.amplitude = amplitude;
        }
    }
    report.reference = reference;
    let applications = report.applications.iter();
    applications
        .map(|application| report.percent_of_reference(application))
        .collect()
}

#[test]
fn a_cell_without_a_response_to_the_reference_is_missing() {
    let first = [
        [Some(100.0), None],
        [Some(400.0), None],
        [Some(200.0), None],
    ];
    assert_eq!(compared(Reference::First), first);
}

#[test]
fn every_reference_is_100_percent() {
    let last = [
        [Some(50.0), Some(0.0)],
        [Some(200.0), Some(400.0)],
        [Some(100.0), Some(100.0)],
    ];
    assert_eq!(compared(Reference::Last), last);
    let second = [
        [Some(25.0), Some(0.0)],
        [Some(100.0), Some(100.0)],
        [Some(50.0), Some(25.0)],
    ];
    let chosen = Reference::Application(ApplicationNumber(2));
    assert_eq!(compared(chosen), second);
    assert_eq!(compared(Reference::Largest), second);
}

#[test]
fn a_removed_application_is_replaced_by_the_first() {
    let removed = Reference::Application(ApplicationNumber(4));
    assert_eq!(removed.index(3), Some(0));
    assert_eq!(compared(removed), compared(Reference::First));
}
