use super::*;
use crate::testutil::report;
use crate::workbook::{append_report, write_report};

const FIRST: &str = "experiment 1.xls";
const SECOND: &str = "experiment 2.xls";

fn export(input: &str, path: &Path) -> Result<Vec<PathBuf>, WriteError> {
    write_report(&report(), &Details::default(), Path::new(input), path)
}

fn add(input: &str, path: &Path) -> Result<Vec<PathBuf>, WriteError> {
    append_report(&report(), &Details::default(), Path::new(input), path)
}

fn names(directory: &Path) -> Vec<String> {
    let files = std::fs::read_dir(directory).unwrap();
    let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.collect();
    names.sort();
    names
}

#[test]
fn every_measurement_gets_its_text_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    assert_eq!(export(FIRST, &path).unwrap(), [path.clone(), table.clone()]);
    let first = std::fs::read(&table).unwrap();
    let added = directory.path().join("all_experiment 2_long.csv");
    assert_eq!(add(SECOND, &path).unwrap(), [path, added.clone()]);
    assert_eq!(
        names(directory.path()),
        ["all.xlsx", "all_experiment 2_long.csv", "all_long.csv"],
        "no temporary files are left"
    );
    assert_eq!(std::fs::read(&table).unwrap(), first);
    let content = std::fs::read_to_string(added).unwrap();
    assert!(csv::is_same_measurement(&content, "experiment 2"));
}

#[test]
fn an_export_replaces_both_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    export(FIRST, &path).unwrap();
    export(SECOND, &path).unwrap();
    let content = std::fs::read_to_string(directory.path().join("all_long.csv")).unwrap();
    assert!(csv::is_same_measurement(&content, "experiment 2"));
}

#[test]
fn other_text_files_stay() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    let refused = |input: &str| matches!(export(input, &path), Err(WriteError::OtherTable { .. }));

    std::fs::write(&table, "my own table").unwrap();
    assert!(refused(FIRST));
    assert_eq!(std::fs::read(&table).unwrap(), b"my own table");
    assert!(!path.exists());

    // The dialog asks only if the Excel file exists.
    std::fs::remove_file(&table).unwrap();
    export(FIRST, &path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(refused(SECOND));
    export(FIRST, &path).unwrap();
}

#[test]
fn nothing_changes_if_one_file_cannot_be_saved() {
    let directory = tempfile::tempdir().unwrap();
    let kept = directory.path().join("kept.csv");
    let new = directory.path().join("new.csv");
    std::fs::write(&kept, "before").unwrap();
    // A directory cannot be replaced by a file.
    let blocked = directory.path().join("blocked.xlsx");
    std::fs::create_dir_all(blocked.join("inside")).unwrap();
    let content = || b"after".to_vec();
    let files = [
        (kept.as_path(), content()),
        (new.as_path(), content()),
        (blocked.as_path(), content()),
    ];
    assert!(save_together(&files).is_err());
    assert_eq!(std::fs::read(&kept).unwrap(), b"before");
    assert_eq!(names(directory.path()), ["blocked.xlsx", "kept.csv"]);
}
