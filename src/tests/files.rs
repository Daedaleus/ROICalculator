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

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn measurements_are_added_to_both_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    assert_eq!(export(FIRST, &path).unwrap(), [path.clone(), table.clone()]);
    let first = read(&table);
    assert_eq!(add(SECOND, &path).unwrap(), [path.clone(), table.clone()]);
    assert_eq!(
        names(directory.path()),
        ["all.xlsx", "all_long.csv"],
        "no temporary files are left"
    );
    let both = read(&table);
    let added = both.strip_prefix(&first).expect("first one is unchanged");
    let rows = first.split_once('\n').unwrap().1;
    assert_eq!(added, rows.replace("experiment 1", "experiment 2"));

    // Refused because of the Excel file: the text file stays as well.
    assert!(add(SECOND, &path).is_err());
    assert_eq!(read(&table), both);
}

#[test]
fn a_missing_text_file_starts_with_the_added_measurement() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    export(FIRST, &path).unwrap();
    std::fs::remove_file(&table).unwrap();
    add(SECOND, &path).unwrap();
    assert!(csv::contains_only(&read(&table), "experiment 2"));
}

#[test]
fn a_measurement_with_its_own_text_file_stays_there() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    export(FIRST, &path).unwrap();
    let first = read(&table);
    let own = directory.path().join("all_experiment 2_long.csv");
    std::fs::write(&own, first.replace("experiment 1", "experiment 2")).unwrap();
    assert_eq!(add(SECOND, &path).unwrap(), [path, own]);
    assert_eq!(read(&table), first);
}

#[test]
fn nothing_is_added_to_other_text_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    let table = directory.path().join("all_long.csv");
    export(FIRST, &path).unwrap();
    let workbook = std::fs::read(&path).unwrap();
    for other in [&b"my own table"[..], b"\xff\xfe"] {
        std::fs::write(&table, other).unwrap();
        assert!(matches!(
            add(SECOND, &path),
            Err(WriteError::OtherTable { .. })
        ));
        assert_eq!(std::fs::read(&table).unwrap(), other);
        assert_eq!(std::fs::read(&path).unwrap(), workbook);
    }
}

#[test]
fn an_export_replaces_both_files() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("all.xlsx");
    export(FIRST, &path).unwrap();
    export(SECOND, &path).unwrap();
    let content = std::fs::read_to_string(directory.path().join("all_long.csv")).unwrap();
    assert!(csv::contains_only(&content, "experiment 2"));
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
