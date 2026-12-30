use super::layout::*;
use super::*;
use crate::evaluation::{ExclusionReason, Labels, RoiNumber};
use crate::testutil::{corrected_report, report, sheet_formulas as formulas, sheet_rows as rows};

fn written(report: &Report) -> (tempfile::TempDir, std::path::PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    write_report(
        report,
        &Details::default(),
        Path::new("folder/experiment 1.xls"),
        &path,
    )
    .unwrap();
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
            "AVERAGE('Results'!E3:E4)",
            "AVERAGE('Results'!F3:F4)",
            "AVERAGE('Results'!I3:I4)",
            "AVERAGE('Results'!J3:J4)"
        ]
    );
}

#[test]
fn applications_sheet_shows_rows_and_excluded_rois() {
    let (_directory, path) = written(&report());
    let applications = rows(&path, "Applications");
    assert_eq!(applications[0][..2], ["Measurement", "experiment 1"]);
    assert_eq!(applications[1][..8], APPLICATIONS_HEADER);
    assert_eq!(
        applications[2][..8],
        ["Substance A", "42", "50", "2-41", "42-50", "200", "400", ""]
    );
    assert_eq!(applications[5][..2], [RESPONSE_LIMIT_LABEL, "0"]);
    assert_eq!(applications[7][..2], ["Excluded ROIs", "2"]);

    let complete = Report {
        excluded: Vec::new(),
        ..report()
    };
    let (_directory, path) = written(&complete);
    assert_eq!(rows(&path, "Applications").len(), 6);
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
    assert_eq!(rows(&path, "Applications")[2][6], "");
}

#[test]
fn corrections_are_listed_below_the_applications() {
    let (_directory, path) = written(&corrected_report());
    let applications = rows(&path, "Applications");
    assert_eq!(applications[7][..2], ["Excluded ROIs", "2"]);
    assert_eq!(applications[9][..3], CORRECTIONS_HEADER);
    assert_eq!(applications[10][..3], ["Substance A", "3", NO_RESPONSE]);
    assert_eq!(applications[11][..3], ["Application 2", "1", "92"]);
    assert_eq!(rows(&path, "Results")[3][2..5], ["10", "10", "0"]);
}

#[test]
fn summary_shows_the_spread() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    let details = Details {
        labels: Labels {
            animal: "M1".into(),
            slice: "2".into(),
            ..Labels::default()
        },
        ..Details::default()
    };
    write_report(&report(), &details, Path::new("experiment 1.xls"), &path).unwrap();
    let applications = rows(&path, "Applications");
    assert_eq!(applications[0][2..6], ["Animal", "M1", "Slice", "2"]);
    let summary = rows(&path, "Summary");
    assert_eq!(summary[1][..4], ["Substance A", "Cells", "2", "200"]);
    assert_eq!(summary[4][9], "0", "nobody responds to the second one");
    assert_eq!(summary[10][..4], ["M1", "2", "2", "200"]);
}

#[test]
fn never_overwrites_the_input_file() {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("table.xlsx");
    std::fs::write(&input, "measured values").unwrap();
    let same = directory.path().join(".").join("table.xlsx");
    assert!(matches!(
        write_report(&report(), &Details::default(), &input, &same),
        Err(WriteError::OverwritesInput)
    ));
    assert_eq!(std::fs::read_to_string(&input).unwrap(), "measured values");
}

#[test]
fn reports_when_the_file_cannot_be_written() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing").join("results.xlsx");
    assert!(matches!(
        write_report(
            &report(),
            &Details::default(),
            Path::new("input.xlsx"),
            &path
        ),
        Err(WriteError::Io(_))
    ));
}

#[test]
fn statements_of_the_user_are_in_the_applications_sheet() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("results.xlsx");
    let mut report = corrected_report();
    report.applications[1].application.treatment = "MRS2211".into();
    let reason = ExclusionReason::ActivityOutside;
    let details = Details {
        labels: Labels {
            sex: "f".into(),
            group: "EAE".into(),
            experiment_type: "antagonist".into(),
            ..Labels::default()
        },
        reasons: [(RoiNumber(2), reason)].into(),
    };
    write_report(&report, &details, Path::new("experiment 1.xls"), &path).unwrap();
    let applications = rows(&path, "Applications");
    let expected = [
        "Sex",
        "f",
        "Group",
        "EAE",
        "Experiment type",
        "antagonist",
        VERSION_LABEL,
        env!("CARGO_PKG_VERSION"),
    ];
    assert_eq!(applications[0][6..], expected);
    assert_eq!(
        (&*applications[2][7], &*applications[3][7]),
        ("", "MRS2211")
    );
    assert_eq!(applications[7][..2], ["Excluded ROIs", "2"]);
    assert_eq!(applications[9][..3], CORRECTIONS_HEADER);
    assert_eq!(applications[13][..2], REASONS_HEADER);
    assert_eq!(
        applications[14][..2],
        ["activity outside the application", "2"]
    );
}

#[test]
fn times_are_in_the_rows_of_the_results() {
    let (_directory, path) = written(&corrected_report());
    let timing = rows(&path, TIMING_SHEET);
    assert_eq!(
        timing[0],
        [
            "Measurement",
            "ROIs",
            "Substance A",
            "",
            "Application 2",
            ""
        ]
    );
    assert_eq!(timing[1][2..4], TIMING_HEADERS);
    assert_eq!(timing[2], ["experiment 1", "1", "10", "8", "", ""]);
    assert_eq!(timing[3], ["", "3", "", "", "", ""], "no response");
}

#[test]
fn noise_and_reference_are_exported() {
    let mut report = corrected_report();
    report.applications[1].results[0].amplitude = 25.0;
    report.applications[0].results[0].noise = 0.5;
    report.applications[0].results[0].threshold = 7.0;
    report.reference = crate::evaluation::Reference::Largest;
    let (_directory, path) = written(&report);
    let noise = rows(&path, NOISE_SHEET);
    assert_eq!(noise[1][2..4], NOISE_HEADERS);
    assert_eq!(noise[2][..4], ["experiment 1", "1", "5", "7"]);
    let reference = rows(&path, REFERENCE_SHEET);
    assert_eq!(reference[0][2..], ["Substance A", "Application 2"]);
    assert_eq!(reference[2], ["experiment 1", "1", "100", "25"]);
    assert_eq!(reference[3], ["", "3", "", ""], "no response at all");
    let applications = rows(&path, APPLICATIONS_SHEET);
    let rule = applications
        .iter()
        .find(|row| row[0] == RESPONSE_LIMIT_LABEL);
    let expected = [
        NOISE_FACTOR_LABEL,
        "0",
        REFERENCE_LABEL,
        "largest response of each ROI",
    ];
    assert_eq!(rule.unwrap()[2..6], expected);
}

#[test]
fn amplitudes_are_compared_with_the_first_application() {
    let mut report = corrected_report();
    let second = report.applications[1].results[0];
    report.applications[1].results[0].amplitude = 25.0;
    let (_directory, path) = written(&report);
    let compared = rows(&path, COMPARED_SHEET);
    assert_eq!(compared[0], ["Measurement", "ROIs", "Application 2"]);
    assert_eq!(compared[1][2..], COMPARED_HEADERS);
    assert_eq!(compared[2], ["experiment 1", "1", "25"]);
    assert_eq!(compared[3], ["", "3", ""], "no response to the first one");

    report.applications[1].results[0] = second;
    report.applications.pop();
    let (_directory, path) = written(&report);
    let workbook = umya_spreadsheet::reader::xlsx::read(&path).unwrap();
    assert!(workbook.sheet_by_name(COMPARED_SHEET).is_err());
}
