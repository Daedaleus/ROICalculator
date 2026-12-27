use super::*;
use crate::testutil::{biff2_cell, biff2_file, roi, values, write_table};

fn read_written(sheet: &str, rois: &[Vec<f64>]) -> Result<Measurement, ReadError> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("table.xlsx");
    write_table(&path, sheet, rois);
    read_measurement(&path)
}

#[test]
fn reads_one_roi_per_column_from_the_input_sheet() {
    let first = values(50, &[(2, 1.0)]);
    let second = values(50, &[(50, 2.0)]);
    let measurement = read_written("Input", &[first.clone(), second.clone()]).unwrap();
    assert_eq!(measurement.rois, [roi(1, &first), roi(2, &second)]);
    assert_eq!(measurement.times.at(2), Some(1.0));
    assert_eq!(measurement.times.at(50), Some(49.0));
}

#[test]
fn reads_the_first_sheet_without_an_input_sheet() {
    let data = values(50, &[]);
    let measurement = read_written("Sheet1", std::slice::from_ref(&data)).unwrap();
    assert_eq!(measurement.rois, [roi(1, &data)]);
}

#[test]
fn table_without_rois_is_an_error() {
    assert!(matches!(read_written("Input", &[]), Err(ReadError::NoRois)));
    assert!(matches!(
        measurement_from_range(&Range::empty()),
        Err(ReadError::NoRois)
    ));
}

#[test]
fn positions_do_not_depend_on_the_first_used_cell() {
    // The range starts at C3: there are no headings and no value in row 2.
    let mut range = Range::new((2, 2), (4, 2));
    range.set_value((2, 2), Data::Int(1));
    range.set_value((3, 2), Data::String("x".into()));
    range.set_value((4, 2), Data::Float(3.5));
    assert_eq!(
        measurement_from_range(&range).unwrap().rois,
        [Roi::new(
            RoiNumber(1),
            vec![None, Some(1.0), None, Some(3.5)]
        )]
    );
}

#[test]
fn columns_without_numbers_are_no_rois_but_count() {
    let mut range = Range::new((0, 2), (1, 4));
    range.set_value((1, 2), Data::Int(1));
    range.set_value((1, 3), Data::String("remark".into()));
    range.set_value((1, 4), Data::Int(3));
    assert_eq!(
        measurement_from_range(&range).unwrap().rois,
        [roi(1, &[1.0]), roi(3, &[3.0])]
    );
}

#[test]
fn missing_or_damaged_file_is_an_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("table.xlsx");
    assert!(matches!(read_measurement(&path), Err(ReadError::Io(_))));
    std::fs::write(&path, "no Excel file").unwrap();
    assert!(matches!(read_measurement(&path), Err(ReadError::Excel(_))));
}

#[test]
fn reads_very_old_xls_files() {
    const NUMBER: u16 = 0x0003;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("table.xls");
    // The first row holds the headings.
    let cells = [(0, 9.0), (1, 1.0), (2, 2.0)]
        .map(|(row, value): (u16, f64)| biff2_cell(NUMBER, row, 2, &value.to_le_bytes()));
    let mut content = biff2_file(&cells);
    std::fs::write(&path, &content).unwrap();
    assert_eq!(read_measurement(&path).unwrap().rois, [roi(1, &[1.0, 2.0])]);

    content.pop();
    std::fs::write(&path, &content).unwrap();
    let error = read_measurement(&path).unwrap_err();
    assert!(crate::present::read_error(&error).contains("damaged"));
}
