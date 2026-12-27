use super::*;
use crate::testutil::{biff2_cell, biff2_file};

#[test]
fn recognises_the_format() {
    assert!(is_biff2(&biff2_file(&[])));
    assert!(!is_biff2(b"PK\x03\x04"));
    assert!(!is_biff2(&[]));
}

#[test]
fn reads_numbers_at_their_position() {
    const LABEL: u16 = 0x0004;
    let content = biff2_file(&[
        biff2_cell(LABEL, 0, 0, b"\x04Time"),
        biff2_cell(record::NUMBER, 5, 2, &1.5_f64.to_le_bytes()),
        biff2_cell(record::INTEGER, 4, 3, &7_u16.to_le_bytes()),
        biff2_cell(record::FORMULA, 6, 2, &2.5_f64.to_le_bytes()),
        biff2_cell(record::FORMULA, 6, 3, &[0, 0, 0, 0, 0, 0, 0xFF, 0xFF]),
    ]);
    let range = read_numbers(&content).unwrap();
    assert_eq!(range.get_value((5, 2)), Some(&Data::Float(1.5)));
    assert_eq!(range.get_value((4, 3)), Some(&Data::Float(7.0)));
    assert_eq!(range.get_value((6, 2)), Some(&Data::Float(2.5)));
    assert_eq!(range.get_value((6, 3)), Some(&Data::Empty));
    assert_eq!(range.end(), Some((6, 3)));
}

#[test]
fn incomplete_files_are_an_error() {
    let content = biff2_file(&[biff2_cell(record::NUMBER, 5, 2, &1.5_f64.to_le_bytes())]);
    for length in 0..content.len() {
        assert!(read_numbers(&content[..length]).is_err(), "{length}");
    }
    let short_cell = biff2_file(&[biff2_cell(record::NUMBER, 5, 2, &[1, 2])]);
    assert!(matches!(
        read_numbers(&short_cell),
        Err(Biff2Error::Damaged { position: 8 })
    ));
}
