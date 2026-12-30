use super::*;
use crate::evaluation::{Corrections, ExclusionReason, Labels, Measurement, TimeAxis, evaluate};
use crate::testutil::{application, corrected_report, limit, report, roi, rows, values};

fn details() -> Details {
    Details {
        labels: Labels {
            animal: "M1".into(),
            slice: "2".into(),
            sex: "f".into(),
            group: "EAE".into(),
            experiment_type: "antagonist".into(),
        },
        reasons: [(RoiNumber(2), ExclusionReason::AmbiguousPeak)].into(),
    }
}

fn lines(table: &str) -> Vec<Vec<&str>> {
    let lines = table.lines();
    lines.map(|line| line.split(',').collect()).collect()
}

/// Scripts of users depend on it.
#[test]
fn file_format() {
    let mut report = corrected_report();
    report.applications[1].application.treatment = "MRS2211".into();
    let start = "experiment 1,M1,2,f,EAE,antagonist";
    let expected = [
        "measurement,animal,slice,sex,group,experiment_type,application,application_order,treatment,start_row,end_row,roi,f0,peak,peak_row,amplitude_percent,auc_percent_s,response,corrected_by_hand,response_limit_percent,excluded,exclusion_reason,time_to_peak_s,duration_s,percent_of_first,noise_percent,response_threshold_percent,noise_factor,reference,reference_application,percent_of_reference".to_owned(),
        format!("{start},Substance A,1,NA,42,50,1,10,20,47,100,200,TRUE,FALSE,0,FALSE,NA,10,8,100,0,0,0,first application,Substance A,100"),
        format!("{start},Substance A,1,NA,42,50,2,10,30,47,200,400,TRUE,FALSE,0,TRUE,ambiguous peak,10,8,100,0,0,0,first application,Substance A,100"),
        format!("{start},Substance A,1,NA,42,50,3,10,10,NA,0,0,FALSE,TRUE,0,FALSE,NA,NA,NA,NA,0,0,0,first application,NA,NA"),
        format!("{start},Application 2,2,MRS2211,90,95,1,10,10,92,0,0,FALSE,TRUE,0,FALSE,NA,NA,NA,0,0,0,0,first application,Substance A,0"),
        format!("{start},Application 2,2,MRS2211,90,95,2,10,10,90,0,0,FALSE,FALSE,0,TRUE,ambiguous peak,NA,NA,0,0,0,0,first application,Substance A,0"),
        format!("{start},Application 2,2,MRS2211,90,95,3,10,10,90,0,0,FALSE,FALSE,0,FALSE,NA,NA,NA,NA,0,0,0,first application,NA,NA"),
    ];
    let table = long_table(&report, "experiment 1", &details());
    assert_eq!(table.lines().collect::<Vec<_>>(), expected);
    assert!(table.ends_with('\n') && !table.contains('\r'));
}

#[test]
fn missing_values_are_not_zero() {
    // ROI 2 ends before the application and cannot be evaluated.
    let measurement = Measurement {
        rois: vec![
            roi(1, &values(100, &[(47, 20.0)])),
            roi(2, &values(45, &[])),
        ],
        times: TimeAxis::default(),
    };
    let applications = [application(1, "A", rows(42, 50))];
    let excluded = [RoiNumber(2)].into();
    let corrections = Corrections::default();
    let report = evaluate(
        &measurement,
        &excluded,
        &corrections,
        limit(6.0),
        &applications,
    )
    .unwrap();
    let table = long_table(&report, "x", &Details::default());
    let lines = lines(&table);
    assert_eq!(lines[1][1..6], ["NA"; 5], "no labels");
    assert_eq!(lines[1][16], "NA", "no area without times");
    assert_eq!(lines[2][12..19], ["NA"; 7]);
    assert_eq!(
        lines[2][19..],
        [
            "6",
            "TRUE",
            "NA",
            "NA",
            "NA",
            "NA",
            "NA",
            "NA",
            "0",
            "first application",
            "NA",
            "NA"
        ]
    );
}

#[test]
fn numbers_keep_all_digits() {
    let mut report = report();
    let value = 100.0 / 3.0;
    report.applications[0].results[0].amplitude = value;
    let table = long_table(&report, "x", &Details::default());
    assert_eq!(lines(&table)[1][15].parse::<f64>().unwrap(), value);
}

#[test]
fn reasons_belong_to_excluded_rois_only() {
    let mut details = details();
    let reason = ExclusionReason::Other("moved".into());
    details.reasons.insert(RoiNumber(1), reason);
    let table = long_table(&report(), "x", &details);
    assert_eq!(lines(&table)[1][20..22], ["FALSE", "NA"]);
}

#[test]
fn special_characters_are_quoted() {
    assert_eq!(text(" plain "), "plain");
    assert_eq!(text("a, b"), "\"a, b\"");
    assert_eq!(text("5 \"min\""), "\"5 \"\"min\"\"\"");
    assert_eq!(text("a\nb"), "\"a\nb\"");
    assert_eq!(text("Mikroglia µ"), "Mikroglia µ");
}

#[test]
fn names_match_the_excel_file() {
    assert_eq!(file_name("name.xlsx", None), "name_long.csv");
    assert_eq!(file_name("name.v2.XLSX", None), "name.v2_long.csv");
    assert_eq!(file_name("name.v2", None), "name.v2_long.csv");
    let added = file_name("all.xlsx", Some("experiment 2"));
    assert_eq!(added, "all_experiment 2_long.csv");
}

#[test]
fn files_of_this_program_are_recognised() {
    let table = long_table(&report(), "a, b", &Details::default());
    assert!(is_long_table(&table));
    assert!(contains_only(&table, "a, b"));
    assert!(!contains_only(&table, "a"));
    // Files of earlier versions have fewer columns.
    for header in FORMER_HEADERS {
        assert!(HEADER.starts_with(header), "new columns only at the end");
        let earlier = table.replace(HEADER, header);
        assert!(is_long_table(&earlier) && contains_only(&earlier, "a, b"));
    }
    assert!(!is_long_table("measurement,value\n") && !contains_only("", "a"));
}

#[test]
fn rows_of_earlier_versions_get_the_new_columns() {
    let former = FORMER_HEADERS[0];
    let missing = ",NA".repeat(6);
    let content = format!("{former}\r\n\"a\nb\",1\r\nexperiment 1,2\r\nc,3");
    let table = format!("{HEADER}\nexperiment 1,4\n");
    assert_eq!(
        extended(&content, "experiment 1", &table).unwrap(),
        format!("{HEADER}\n\"a\nb\",1{missing}\nc,3{missing}\nexperiment 1,4\n")
    );
    assert_eq!(extended("a,b\n1,2\n", "experiment 1", &table), None);
}

#[test]
fn a_file_with_several_measurements_is_not_one_of_them() {
    let table = long_table(&report(), "experiment 1", &details());
    assert!(contains_only(&table, "experiment 1"));
    let other = long_table(&report(), "experiment 2", &details());
    let both = extended(&table, "experiment 2", &other).unwrap();
    assert!(!contains_only(&both, "experiment 1"));
    assert!(!contains_only(&both, "experiment 2"));
}
