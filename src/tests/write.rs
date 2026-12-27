use calamine::{Data, Reader, Xlsx, open_workbook};

use super::*;
use crate::testutil::report;

fn rows(path: &Path, sheet: &str) -> Vec<Vec<String>> {
    let mut workbook: Xlsx<_> = open_workbook(path).unwrap();
    let range = workbook.worksheet_range(sheet).unwrap();
    range
        .rows()
        .map(|row| row.iter().map(Data::to_string).collect())
        .collect()
}

fn formulas(path: &Path, sheet: &str) -> Vec<String> {
    let mut workbook: Xlsx<_> = open_workbook(path).unwrap();
    let range = workbook.worksheet_formula(sheet).unwrap();
    range
        .used_cells()
        .map(|(_, _, text)| text.clone())
        .collect()
}

fn written(report: &Report) -> (tempfile::TempDir, std::path::PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    write_report(report, Path::new("folder/experiment 1.xls"), &path).unwrap();
    (directory, path)
}

#[test]
fn applications_are_side_by_side_with_one_row_per_roi() {
    let (_directory, path) = written(&report());
    let results = rows(&path, "Results");
    assert_eq!(
        results[0],
        [
            "Measurement",
            "ROIs",
            "Substance A",
            "",
            "",
            "Application 2",
            "",
            ""
        ]
    );
    assert_eq!(results[1][2..5], RESULT_HEADERS);
    assert_eq!(results[1][5..8], RESULT_HEADERS);
    assert_eq!(
        results[2],
        ["experiment 1", "1", "10", "20", "100", "10", "10", "0"]
    );
    assert_eq!(
        results[3],
        ["", "3", "10", "40", "300", "10", "10", "0"],
        "ROI 2 is excluded"
    );
    assert_eq!(results.len(), 4);
}

#[test]
fn amplitudes_are_formulas() {
    let (_directory, path) = written(&report());
    assert_eq!(
        formulas(&path, "Results"),
        [
            "100*(D3-C3)/C3",
            "100*(G3-F3)/F3",
            "100*(D4-C4)/C4",
            "100*(G4-F4)/F4"
        ]
    );
    assert_eq!(
        formulas(&path, "Applications"),
        ["AVERAGE(Results!E3:E4)", "AVERAGE(Results!H3:H4)"]
    );
}

#[test]
fn applications_sheet_shows_rows_and_excluded_rois() {
    let (_directory, path) = written(&report());
    let applications = rows(&path, "Applications");
    assert_eq!(applications[0], APPLICATIONS_HEADER);
    assert_eq!(
        applications[1],
        ["Substance A", "42", "50", "2-41", "42-50", "200"]
    );
    assert_eq!(applications[4][..2], ["Excluded ROIs", "2"]);

    let complete = Report {
        excluded: Vec::new(),
        ..report()
    };
    let (_directory, path) = written(&complete);
    assert_eq!(rows(&path, "Applications").len(), 3);
}

#[test]
fn never_overwrites_the_input_file() {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("table.xlsx");
    std::fs::write(&input, "measured values").unwrap();
    let same = directory.path().join(".").join("table.xlsx");
    assert!(matches!(
        write_report(&report(), &input, &same),
        Err(WriteError::OverwritesInput)
    ));
    assert_eq!(std::fs::read_to_string(&input).unwrap(), "measured values");
}

#[test]
fn reports_when_the_file_cannot_be_written() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing").join("results.xlsx");
    assert!(matches!(
        write_report(&report(), Path::new("input.xlsx"), &path),
        Err(WriteError::Io(_))
    ));
}
