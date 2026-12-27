use super::*;

#[test]
fn parses_whole_numbers() {
    let rows = RowRange::parse(" 50", "60 ").unwrap();
    assert_eq!((rows.start(), rows.end()), (50, 60));
}

#[test]
fn baseline_ends_before_the_start_and_the_end_row_counts() {
    let rows = RowRange::new(60, 120).unwrap();
    assert_eq!(rows.baseline(), 20..=59);
    assert_eq!(rows.baseline().count(), BASELINE_ROWS);
    assert_eq!(rows.peak(), 60..=120);
}

#[test]
fn names_the_invalid_input() {
    assert_eq!(
        RowRange::parse("a", "60"),
        Err(RowRangeError::InvalidStart("a".into()))
    );
    assert_eq!(
        RowRange::parse("50", ""),
        Err(RowRangeError::InvalidEnd(String::new()))
    );
    assert_eq!(
        RowRange::parse("-1", "60"),
        Err(RowRangeError::InvalidStart("-1".into()))
    );
}

#[test]
fn end_must_not_be_before_the_start() {
    assert!(RowRange::new(50, 50).is_ok());
    assert_eq!(
        RowRange::new(50, 49),
        Err(RowRangeError::EndBeforeStart { start: 50, end: 49 })
    );
}

#[test]
fn needs_enough_rows_for_the_baseline() {
    let rows = RowRange::new(42, 50).unwrap();
    assert_eq!(*rows.baseline().start(), FIRST_ROW);
    assert_eq!(
        RowRange::new(41, 50),
        Err(RowRangeError::BaselineTooShort { start: 41 })
    );
}
