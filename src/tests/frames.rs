use super::*;

#[test]
fn parses_whole_numbers() {
    let frames = FrameRange::parse(" 50", "60 ").unwrap();
    assert_eq!((frames.start(), frames.end()), (50, 60));
}

#[test]
fn names_the_invalid_input() {
    assert_eq!(
        FrameRange::parse("a", "60"),
        Err(FrameRangeError::InvalidStart("a".into()))
    );
    assert_eq!(
        FrameRange::parse("50", ""),
        Err(FrameRangeError::InvalidEnd(String::new()))
    );
    assert_eq!(
        FrameRange::parse("-1", "60"),
        Err(FrameRangeError::InvalidStart("-1".into()))
    );
}

#[test]
fn rejects_empty_ranges() {
    for (start, end) in [(50, 50), (50, 40)] {
        assert_eq!(
            FrameRange::new(start, end),
            Err(FrameRangeError::Empty { start, end })
        );
    }
}
