use super::*;
use crate::testutil::report;

#[test]
fn changed_inputs_discard_the_results() {
    let mut state = State::example();
    assert!(state.report().is_some());
    state.set_application_count(3);
    assert_eq!(state.inputs().len(), 3);
    assert!(state.report().is_none());

    state.apply(Message::Evaluated(Ok(report())));
    state.set_file("other.xlsx".into());
    assert!(state.report().is_none());
}

#[test]
fn invalid_input_names_the_application() {
    let mut state = State::example();
    state.inputs_mut()[1].end = "x".into();
    assert!(matches!(
        state.frame_ranges(),
        Err(Failure::FrameRange(ApplicationNumber(2), _))
    ));
}

#[test]
fn failed_export_keeps_the_report() {
    let mut state = State::example();
    state.begin_job();
    assert!(state.is_busy());
    state.apply(Message::Exported(Err(Failure::Write(
        WriteError::OverwritesInput,
    ))));
    assert!(!state.is_busy());
    assert!(state.failure().is_some());
    assert!(state.report().is_some());

    state.begin_job();
    state.apply(Message::Exported(Ok("results.xlsx".into())));
    assert!(state.failure().is_none());
    assert!(state.exported().is_some());
}

#[test]
fn reset_restores_the_start() {
    let mut state = State::example();
    state.reset();
    assert!(state.file().is_none() && state.report().is_none());
    assert_eq!(state.inputs().len(), 1);
}
