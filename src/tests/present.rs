use super::*;
use crate::evaluation::RoiNumber;
use crate::testutil::report;

#[test]
fn report_texts() {
    let report = report();
    assert_eq!(summary(&report), "Ausgewertete ROIs: 2");
    assert_eq!(
        application_result(&report.applications[0]),
        "Applikation 1 (40–50): mittlere Amplitude 200.00"
    );
}

#[test]
fn frame_range_errors_name_the_application() {
    let text = |error| frame_range_error(ApplicationNumber(3), &error);
    assert_eq!(
        text(FrameRangeError::InvalidStart("x".into())),
        "Applikation 3: Der Start muss eine ganze Zahl sein."
    );
    assert_eq!(
        text(FrameRangeError::InvalidEnd("x".into())),
        "Applikation 3: Das Ende muss eine ganze Zahl sein."
    );
    assert_eq!(
        text(FrameRangeError::Empty { start: 2, end: 1 }),
        "Applikation 3: Das Ende muss nach dem Start liegen."
    );
}

#[test]
fn evaluation_errors_name_application_and_roi() {
    let text = |source| {
        evaluation_error(&EvaluationError::Roi {
            application: ApplicationNumber(1),
            roi: RoiNumber(4),
            source,
        })
    };
    assert_eq!(
        text(RoiError::BaselineTooShort { start: 3 }),
        "Applikation 1, ROI 4: Vor dem Start müssen mindestens 40 Frames für die Baseline liegen."
    );
    let beyond = RoiError::BeyondData {
        needed: 90,
        available: 80,
    };
    assert!(text(beyond).contains("80 Werte"));
    assert!(text(RoiError::MissingValue { index: 1 }).contains("fehlt ein Wert"));
    assert!(text(RoiError::ZeroBaseline).contains("Baseline ist 0"));
    assert!(evaluation_error(&EvaluationError::NoRois).contains("keine ROIs"));
}

#[test]
fn file_errors() {
    let cause = || std::io::Error::other("disk full");
    assert!(read_error(&ReadError::NoSheet).contains("keine ROIs"));
    assert!(read_error(&ReadError::Excel(cause().into())).contains("disk full"));
    assert!(read_error(&ReadError::Io(cause())).contains("disk full"));
    assert!(write_error(&WriteError::OverwritesInput).contains("nicht überschreiben"));
    assert!(write_error(&WriteError::Io(cause())).contains("disk full"));
    let excel = rust_xlsxwriter::XlsxError::ParameterError("bad".into());
    assert!(write_error(&WriteError::Excel(excel)).contains("bad"));
}
