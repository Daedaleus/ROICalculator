use super::*;
use crate::testutil::{roi, values, write_table};

fn read_written(sheet: &str, rois: &[Vec<f64>]) -> Result<Vec<Roi>, ReadError> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("table.xlsx");
    write_table(&path, sheet, rois);
    read_rois(&path)
}

#[test]
fn reads_one_roi_per_column_from_the_input_sheet() {
    let first = values(50, &[(0, 1.0)]);
    let second = values(50, &[(49, 2.0)]);
    let rois = read_written("Input", &[first.clone(), second.clone()]).unwrap();
    assert_eq!(rois, [roi(&first), roi(&second)]);
}

#[test]
fn reads_the_first_sheet_without_an_input_sheet() {
    let data = values(50, &[]);
    let rois = read_written("Sheet1", std::slice::from_ref(&data)).unwrap();
    assert_eq!(rois, [roi(&data)]);
}

#[test]
fn table_without_rois_is_an_error() {
    assert!(matches!(read_written("Input", &[]), Err(ReadError::NoRois)));
    assert!(matches!(
        rois_from_range(&Range::empty()),
        Err(ReadError::NoRois)
    ));
}

#[test]
fn positions_do_not_depend_on_the_first_used_cell() {
    // The range starts at C5, the column B and row 4 do not exist.
    let mut range = Range::new((4, 2), (6, 2));
    range.set_value((4, 2), Data::Int(1));
    range.set_value((5, 2), Data::String("x".into()));
    range.set_value((6, 2), Data::Float(3.5));
    assert_eq!(
        rois_from_range(&range).unwrap(),
        [Roi::new(vec![Some(1.0), None, Some(3.5)])]
    );
}

#[test]
fn missing_or_damaged_file_is_an_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("table.xlsx");
    assert!(matches!(read_rois(&path), Err(ReadError::Excel(_))));
    std::fs::write(&path, "no Excel file").unwrap();
    assert!(matches!(read_rois(&path), Err(ReadError::Excel(_))));
}
