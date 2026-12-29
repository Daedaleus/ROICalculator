use super::*;
use crate::evaluation::{Correction, ExclusionReason, RoiNumber};
use crate::testutil::report;

#[test]
fn report_texts() {
    let report = report();
    assert_eq!(
        summary(&report),
        "Ausgewertete ROIs: 2, ausgelassen: 1, von Hand korrigierte Peaks: 0"
    );
    assert_eq!(
        application_result(&report.applications[0]),
        "Substance A (Zeilen 42–50): mittlere Amplitude 200.0 % ± 100.0 (SEM), \
         mittlere AUC 400 % · s, 2 von 2 ROIs reagieren"
    );
    assert!(application_result(&report.applications[1]).starts_with("Applikation 2 (Zeilen"));
}

#[test]
fn roi_result_names_the_row_of_the_peak() {
    let report = report();
    let application = &report.applications[0];
    let mut result = application.results[0];
    let text = "Substance A: Peak 20.0 in Zeile 47, Base 10.0, Amplitude 100.0 %";
    assert_eq!(
        roi_result(&application.application, &result),
        format!("{text}, AUC 200 % · s (Fläche 20, Zeilen 45–49)")
    );
    result.area = None;
    assert_eq!(roi_result(&application.application, &result), text);

    result.peak_row = None;
    result.correction = Some(Correction::NoResponse);
    assert_eq!(
        roi_result(&application.application, &result),
        "Substance A: keine Reaktion, Base 10.0 (von Hand)"
    );
}

#[test]
fn row_range_errors_name_the_application() {
    let text = |error| row_range_error(ApplicationNumber(3), &error);
    assert_eq!(
        text(RowRangeError::InvalidStart("x".into())),
        "Applikation 3: Der Start muss eine Zeilennummer sein."
    );
    assert!(text(RowRangeError::InvalidEnd("x".into())).contains("Das Ende muss"));
    assert!(text(RowRangeError::EndBeforeStart { start: 2, end: 1 }).contains("nicht vor dem"));
    let too_short = text(RowRangeError::BaselineTooShort { start: 3 });
    assert!(too_short.contains("Zeile 42") && too_short.contains("40 Zeilen"));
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
        text(RoiError::BeyondData { last_row: 80 }),
        "Applikation 1, ROI 4: Die Tabelle endet schon in Zeile 80."
    );
    assert!(text(RoiError::MissingValue { row: 7 }).contains("Zeile 7"));
    assert!(text(RoiError::ZeroBaseline).contains("Base ist 0"));
    assert!(evaluation_error(&EvaluationError::NoRois).contains("keine ROI ausgewählt"));
}

#[test]
fn file_errors() {
    let cause = || std::io::Error::other("disk full");
    assert!(read_error(&ReadError::NoSheet).contains("keine ROIs"));
    assert!(read_error(&ReadError::Excel(cause().into())).contains("disk full"));
    assert!(read_error(&ReadError::Io(cause())).contains("disk full"));
    assert!(write_error(&WriteError::OtherColumns).contains("dieselben Applikationen"));
    let path = "all_long.csv".into();
    assert!(write_error(&WriteError::OtherTable { path }).contains("all_long.csv"));
    let measurement = "experiment 1".to_owned();
    let contained = WriteError::AlreadyContained { measurement };
    assert!(write_error(&contained).contains("experiment 1"));
    let unreadable = umya_spreadsheet::XlsxError::Io(cause());
    assert!(write_error(&WriteError::Extend(unreadable)).contains("disk full"));
    assert!(write_error(&WriteError::OverwritesInput).contains("nicht überschreiben"));
    assert!(write_error(&WriteError::Io(cause())).contains("disk full"));
    assert!(figure_error(&FigureError::UnknownFormat).contains(".svg"));
    assert!(figure_error(&FigureError::ScaleBarSize).contains("Maßstabsbalken"));
    assert!(figure_error(&FigureError::Draw("no size".into())).contains("no size"));
    assert!(figure_error(&FigureError::Io(cause())).contains("disk full"));
    let excel = rust_xlsxwriter::XlsxError::ParameterError("bad".into());
    assert!(write_error(&WriteError::Excel(excel)).contains("bad"));
}

#[test]
fn exclusion_reasons_have_different_names() {
    let own = ["moved", " "].map(|text| ExclusionReason::Other(text.into()));
    let reasons = ExclusionReason::PRESETS.into_iter().chain(own);
    let names = std::iter::once(None).chain(reasons.map(Some));
    let names: std::collections::BTreeSet<String> = names
        .map(|reason| exclusion_reason(reason.as_ref()))
        .collect();
    assert_eq!(names.len(), 6);
    assert!(names.contains("moved") && names.contains("Eigener Text"));
    assert!(names.contains("Peak nicht eindeutig"));
}

#[test]
fn times_are_named_only_with_a_response() {
    let report = report();
    let [first, second] = &report.applications[..] else {
        panic!("two applications");
    };
    assert_eq!(roi_timing(&first.results[0]), "Peak nach 10 s, Dauer 8 s");
    assert_eq!(mean_timing(first), "Im Mittel: Peak nach 10 s, Dauer 8 s");
    assert_eq!(roi_timing(&second.results[0]), "");
    assert_eq!(mean_timing(second), "");
}
