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

#[test]
fn edges_move_only_as_far_as_possible() {
    let rows = RowRange::new(60, 80).unwrap();
    let edges = |rows: RowRange| (rows.start(), rows.end());
    assert_eq!(edges(rows.with_start(70)), (70, 80));
    assert_eq!(edges(rows.with_start(0)), (RowRange::MIN_START, 80));
    assert_eq!(edges(rows.with_start(90)), (80, 80));
    assert_eq!(edges(rows.with_end(75, 100)), (60, 75));
    assert_eq!(edges(rows.with_end(50, 100)), (60, 60));
    assert_eq!(edges(rows.with_end(101, 100)), (60, 100));
}

#[test]
fn range_between_two_rows_stays_inside_of_the_table() {
    let between = |a, b, last| RowRange::between(a, b, last).map(|r| (r.start(), r.end()));
    assert_eq!(between(80, 60, 100), Some((60, 80)));
    assert_eq!(between(0, 300, 100), Some((RowRange::MIN_START, 100)));
    assert_eq!(between(10, 20, 30), None, "no row with a complete baseline");
}
