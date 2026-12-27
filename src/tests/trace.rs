use super::*;
use crate::testutil::{measurement, report};

fn trace(measurement: &Measurement) -> Trace {
    Trace::mean(measurement, &report()).unwrap()
}

#[test]
fn mean_and_error_of_the_evaluated_rois() {
    let trace = trace(&measurement());
    assert_eq!(trace.rois, 2, "ROI 2 is left out");
    assert_eq!(trace.points.len(), 99);
    let peak = trace.points.iter().find(|p| p.row == 47).unwrap();
    // 100 % and 300 %.
    assert_eq!((peak.mean, peak.error), (200.0, Some(100.0)));
    let quiet = trace.points[0];
    assert_eq!((quiet.row, quiet.position, quiet.mean), (2, 0.0, 0.0));
}

#[test]
fn positions_are_seconds_since_the_start() {
    let trace = trace(&measurement());
    assert_eq!(trace.axis, TraceAxis::Seconds);
    let span = |name: &str, start, end| TraceSpan {
        name: name.into(),
        start,
        end,
    };
    assert_eq!(
        trace.spans,
        [
            span("Substance A", 80.0, 96.0),
            span("Application 2", 176.0, 186.0)
        ]
    );
}

#[test]
fn rows_replace_missing_times() {
    let mut measurement = measurement();
    measurement.times = Default::default();
    let trace = trace(&measurement);
    assert_eq!(trace.axis, TraceAxis::Rows);
    assert_eq!(trace.points[0].position, 2.0);
    assert_eq!(trace.spans[0].start, 42.0);
}

#[test]
fn needs_an_application() {
    let mut report = report();
    report.applications.clear();
    assert_eq!(Trace::mean(&measurement(), &report), None);
}

#[test]
fn a_single_roi_may_be_one_that_was_left_out() {
    let trace = Trace::single(&measurement(), &report(), RoiNumber(2)).unwrap();
    assert_eq!((trace.rois, trace.single), (1, Some(RoiNumber(2))));
    let peak = trace.points.iter().find(|p| p.row == 47).unwrap();
    assert_eq!((peak.mean, peak.error), (200.0, None));
    assert_eq!(Trace::single(&measurement(), &report(), RoiNumber(9)), None);
}
