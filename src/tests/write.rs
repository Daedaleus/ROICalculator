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

#[test]
fn writes_results_and_applications() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    write_report(&report(), Path::new("input.xlsx"), &path).unwrap();

    let results = rows(&path, "Results");
    assert_eq!(results[0], RESULTS_HEADER);
    assert_eq!(results.len(), 1 + 2 * 2, "ROIs times applications");
    assert_eq!(results[1], ["1", "1", "10", "20", "100", "200", "100"]);
    assert_eq!(results[2][..2], ["1", "2"], "ordered by ROI");
    assert_eq!(results[3], ["2", "1", "10", "40", "100", "400", "300"]);

    let applications = rows(&path, "Applications");
    assert_eq!(applications[0], APPLICATIONS_HEADER);
    assert_eq!(applications[1], ["1", "40", "50", "200"]);
    assert_eq!(applications.len(), 3);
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
