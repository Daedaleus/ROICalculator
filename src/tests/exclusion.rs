use super::*;

#[test]
fn titles_for_exported_files() {
    let titles = ExclusionReason::PRESETS.map(|reason| reason.title().unwrap().to_owned());
    let expected = [
        "ambiguous peak",
        "no clear response",
        "activity outside the application",
    ];
    assert_eq!(titles, expected);
    let own = |text: &str| ExclusionReason::Other(text.into());
    assert_eq!(own(" moved ").title(), Some("moved"));
    assert_eq!(own("  ").title(), None);
}
