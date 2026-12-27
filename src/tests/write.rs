use calamine::{Data, Reader, Xlsx, open_workbook};

use super::*;
use crate::testutil::{corrected_report, report};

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
            "",
            "Application 2",
            "",
            "",
            ""
        ]
    );
    assert_eq!(results[1][2..6], RESULT_HEADERS);
    assert_eq!(results[1][6..10], RESULT_HEADERS);
    assert_eq!(
        results[2],
        [
            "experiment 1",
            "1",
            "10",
            "20",
            "100",
            "200",
            "10",
            "10",
            "0",
            "0"
        ]
    );
    assert_eq!(
        results[3],
        ["", "3", "10", "40", "300", "600", "10", "10", "0", "0"],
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
            "100*(H3-G3)/G3",
            "100*(D4-C4)/C4",
            "100*(H4-G4)/G4"
        ]
    );
    assert_eq!(
        formulas(&path, "Applications"),
        [
            "AVERAGE(Results!E3:E4)",
            "AVERAGE(Results!F3:F4)",
            "AVERAGE(Results!I3:I4)",
            "AVERAGE(Results!J3:J4)"
        ]
    );
}

#[test]
fn applications_sheet_shows_rows_and_excluded_rois() {
    let (_directory, path) = written(&report());
    let applications = rows(&path, "Applications");
    assert_eq!(applications[0], APPLICATIONS_HEADER);
    assert_eq!(
        applications[1],
        ["Substance A", "42", "50", "2-41", "42-50", "200", "400"]
    );
    assert_eq!(applications[4][..2], [RESPONSE_LIMIT_LABEL, "0"]);
    assert_eq!(applications[6][..2], ["Excluded ROIs", "2"]);

    let complete = Report {
        excluded: Vec::new(),
        ..report()
    };
    let (_directory, path) = written(&complete);
    assert_eq!(rows(&path, "Applications").len(), 5);
}

#[test]
fn areas_stay_empty_without_times() {
    let mut report = report();
    for application in &mut report.applications {
        application.mean_auc = None;
        for result in &mut application.results {
            result.area = None;
        }
    }
    let (_directory, path) = written(&report);
    assert_eq!(rows(&path, "Results")[2][5], "");
    assert_eq!(rows(&path, "Applications")[1][6], "");
}

#[test]
fn corrections_are_listed_below_the_applications() {
    let (_directory, path) = written(&corrected_report());
    let applications = rows(&path, "Applications");
    assert_eq!(applications[6][..2], ["Excluded ROIs", "2"]);
    assert_eq!(applications[8][..3], CORRECTIONS_HEADER);
    assert_eq!(applications[9][..3], ["Substance A", "3", NO_RESPONSE]);
    assert_eq!(applications[10][..3], ["Application 2", "1", "92"]);
    assert_eq!(rows(&path, "Results")[3][2..5], ["10", "10", "0"]);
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
