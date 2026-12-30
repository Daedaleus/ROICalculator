use std::path::PathBuf;

use super::*;
use crate::testutil::{corrected_report, report, sheet_formulas, sheet_rows};
use crate::workbook::write_report;

const FIRST: &str = "folder/experiment 1.xls";
const SECOND: &str = "folder/experiment 2.xls";

/// File with the results of the first measurement.
fn collection() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    write_report(&report(), &Details::default(), Path::new(FIRST), &path).unwrap();
    (directory, path)
}

/// Changes the file like a user would do.
fn edit(path: &Path, change: impl FnOnce(&mut umya_spreadsheet::Workbook)) {
    let mut workbook = reader::xlsx::read(path).unwrap();
    change(&mut workbook);
    writer::xlsx::write(&workbook, path).unwrap();
}

#[test]
fn measurements_are_below_each_other() {
    let (directory, path) = collection();
    let before = sheet_rows(&path, "Results");
    append_report(
        &corrected_report(),
        &Details::default(),
        Path::new(SECOND),
        &path,
    )
    .unwrap();

    let results = sheet_rows(&path, "Results");
    assert_eq!(results[..4], before);
    assert_eq!(
        results[4][..6],
        ["experiment 2", "1", "10", "20", "100", "200"]
    );
    assert_eq!(results[5][..6], ["", "3", "10", "10", "0", "0"]);
    assert_eq!(results.len(), 6);
    assert_eq!(sheet_formulas(&path, "Results")[4], "100*(D5-C5)/C5");

    let applications = sheet_rows(&path, "Applications");
    let second = applications.iter().position(|row| row[1] == "experiment 2");
    assert_eq!(applications[second.unwrap() - 1][0], "", "empty row before");
    let formulas = sheet_formulas(&path, "Applications");
    assert_eq!(formulas[0], "AVERAGE('Results'!E3:E4)");
    assert_eq!(formulas[4], "AVERAGE('Results'!E5:E6)");

    let files = std::fs::read_dir(directory.path()).unwrap().count();
    assert_eq!(files, 2, "no temporary file is left");
}

#[test]
fn looks_like_an_exported_file() {
    let (_directory, path) = collection();
    append_report(
        &corrected_report(),
        &Details::default(),
        Path::new(SECOND),
        &path,
    )
    .unwrap();
    let workbook = reader::xlsx::read(&path).unwrap();
    let results = workbook.sheet_by_name("Results").unwrap();
    let format = |cell: &str| {
        let style = results.cell(cell).unwrap().style();
        let format = style.numbering_format().map(|f| f.format_code().to_owned());
        let color = style.background_color().map(|c| c.argb_str().to_string());
        (format, color)
    };
    assert_eq!(format("C5"), format("C3"));
    let (number_format, color) = format("D6");
    assert_eq!(number_format.as_deref(), Some(layout::NUMBER_FORMAT));
    assert_eq!(color.as_deref(), Some("FFFFE3C2"), "corrected by hand");
}

#[test]
fn additions_of_the_user_stay() {
    let (_directory, path) = collection();
    edit(&path, |workbook| {
        let results = workbook.sheet_by_name_mut("Results").unwrap();
        results.set_name("Mia's results");
        // Below the results and beside them.
        results.cell_mut("A7").set_value_string("checked");
        results.cell_mut("N30").set_value_string("note");
        workbook.remove_sheet_by_name("Applications").unwrap();
    });
    append_report(&report(), &Details::default(), Path::new(SECOND), &path).unwrap();
    let results = sheet_rows(&path, "Mia's results");
    assert_eq!(results[6][0], "checked");
    assert_eq!(results[7][0], "experiment 2");
    assert_eq!(results[29][13], "note");
    let formulas = sheet_formulas(&path, "Applications");
    assert_eq!(formulas[0], "AVERAGE('Mia''s results'!E8:E9)");
}

#[test]
fn a_measurement_is_added_only_once() {
    let (_directory, path) = collection();
    let content = std::fs::read(&path).unwrap();
    let error = append_report(&report(), &Details::default(), Path::new(FIRST), &path).unwrap_err();
    assert!(matches!(error, WriteError::AlreadyContained { .. }));
    assert_eq!(std::fs::read(&path).unwrap(), content);
}

#[test]
fn applications_have_to_be_the_same() {
    let rejected = |report: &Report| {
        let (_directory, path) = collection();
        let error =
            append_report(report, &Details::default(), Path::new(SECOND), &path).unwrap_err();
        matches!(error, WriteError::OtherColumns)
    };
    let mut renamed = report();
    renamed.applications[0].application.name = "Substance B".into();
    assert!(rejected(&renamed));
    let mut fewer = report();
    fewer.applications.pop();
    assert!(rejected(&fewer));

    let mut same = report();
    same.applications[0].application.name = " substance a ".into();
    let (_directory, path) = collection();
    append_report(&same, &Details::default(), Path::new(SECOND), &path).unwrap();
}

#[test]
fn other_files_are_refused() {
    let (directory, path) = collection();
    let error = append_report(&report(), &Details::default(), &path, &path).unwrap_err();
    assert!(matches!(error, WriteError::OverwritesInput));

    let text = directory.path().join("text.xlsx");
    std::fs::write(&text, "no Excel file").unwrap();
    let error =
        append_report(&report(), &Details::default(), Path::new(SECOND), &text).unwrap_err();
    assert!(matches!(error, WriteError::Extend(_)));
    assert_eq!(std::fs::read(&text).unwrap(), b"no Excel file");
}

#[test]
fn summary_covers_all_measurements() {
    let (_directory, path) = collection();
    let details = |animal: &str| Details {
        labels: Labels {
            animal: animal.into(),
            slice: "1".into(),
            ..Labels::default()
        },
        ..Details::default()
    };
    // The first animal is filled in later, in Excel.
    edit(&path, |workbook| {
        let applications = workbook.sheet_by_name_mut("Applications").unwrap();
        applications.cell_mut("D1").set_value_string("M1");
        let summary = workbook.sheet_by_name_mut("Summary").unwrap();
        summary.cell_mut("M2").set_value_string("note");
    });
    append_report(
        &corrected_report(),
        &details("M2"),
        Path::new(SECOND),
        &path,
    )
    .unwrap();

    let summary = sheet_rows(&path, "Summary");
    // Cells: 100, 300 and 100, 0; animals: 200 and 50.
    assert_eq!(summary[1][..4], ["Substance A", "Cells", "4", "125"]);
    assert_eq!(summary[1][9], "75");
    assert_eq!(summary[3][1..4], ["Animals", "2", "125"]);
    assert_eq!(summary[10][..4], ["M1", "experiment 1", "2", "200"]);
    assert_eq!(summary[11][..4], ["M2", "1", "2", "50"]);
    assert_eq!(summary[1][12], "note");
    let formulas = sheet_formulas(&path, "Summary");
    assert_eq!(formulas[0], "COUNT('Results'!E3:E4,'Results'!E5:E6)");
}

#[test]
fn summary_is_added_to_files_without_one() {
    let (_directory, path) = collection();
    edit(&path, |workbook| {
        workbook.remove_sheet_by_name("Summary").unwrap();
    });
    append_report(&report(), &Details::default(), Path::new(SECOND), &path).unwrap();
    assert_eq!(sheet_rows(&path, "Summary")[1][2], "4");
}

/// Every measurement keeps the version it was evaluated with; files of
/// versions that wrote none get none for their measurements.
#[test]
fn earlier_versions_stay_in_the_file() {
    const SHEET: &str = "Applications";
    const VERSION_CELL: &str = "N1";
    let versions = |path: &Path| -> Vec<String> {
        let rows = sheet_rows(path, SHEET).into_iter();
        let measurements = rows.filter(|row| row[0] == layout::MEASUREMENT_HEADER);
        measurements.map(|row| row[13].clone()).collect()
    };
    let current = env!("CARGO_PKG_VERSION");
    let (_directory, path) = collection();
    assert_eq!(versions(&path), [current]);
    edit(&path, |workbook| {
        let sheet = workbook.sheet_by_name_mut(SHEET).unwrap();
        sheet.cell_mut(VERSION_CELL).set_value_string("0.1.9");
    });
    append_report(&report(), &Details::default(), Path::new(SECOND), &path).unwrap();
    assert_eq!(versions(&path), ["0.1.9", current]);

    // As version 0.2 saved it: seven columns, nothing beside the slice.
    let (_directory, path) = collection();
    edit(&path, |workbook| {
        let sheet = workbook.sheet_by_name_mut(SHEET).unwrap();
        for column in 7..=14 {
            sheet.remove_cell((column, 1));
        }
        sheet.remove_cell((8, 2));
    });
    let results = sheet_rows(&path, "Results");
    let before = sheet_rows(&path, SHEET);
    append_report(&report(), &Details::default(), Path::new(SECOND), &path).unwrap();
    assert_eq!(versions(&path), ["", current]);
    assert_eq!(sheet_rows(&path, "Results")[..results.len()], results);
    let after = sheet_rows(&path, SHEET);
    for (before, after) in before.iter().zip(&after) {
        assert_eq!(before[..], after[..before.len()]);
        assert!(after[before.len()..].iter().all(String::is_empty));
    }
}

#[test]
fn times_are_added_to_files_without_them() {
    let (_directory, path) = collection();
    edit(&path, |workbook| {
        workbook.remove_sheet_by_name("Timing").unwrap();
        workbook.remove_sheet_by_name("Compared").unwrap();
        workbook.remove_sheet_by_name("Noise").unwrap();
        workbook.remove_sheet_by_name("Reference").unwrap();
    });
    append_report(&report(), &Details::default(), Path::new(SECOND), &path).unwrap();
    let timing = sheet_rows(&path, "Timing");
    assert_eq!(timing[0][2], "Substance A");
    assert!(timing[2].iter().all(String::is_empty), "unknown");
    assert_eq!(timing[4][..4], ["experiment 2", "1", "10", "8"]);
    let compared = sheet_rows(&path, "Compared");
    assert_eq!(compared[0][2], "Application 2");
    assert_eq!(compared[4], ["experiment 2", "1", "0"]);

    assert_eq!(
        sheet_rows(&path, "Reference")[4][..3],
        ["experiment 2", "1", "100"]
    );
    assert_eq!(sheet_rows(&path, "Noise")[4][..2], ["experiment 2", "1"]);

    let third = Path::new("experiment 3.xls");
    append_report(&report(), &Details::default(), third, &path).unwrap();
    assert_eq!(sheet_rows(&path, "Timing")[6][0], "experiment 3");
}
