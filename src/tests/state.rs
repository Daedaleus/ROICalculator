use super::*;
use crate::testutil::measurement;

#[test]
fn changed_inputs_discard_the_results() {
    let mut state = State::example();
    assert!(state.report().is_some());
    state.set_application_count(3);
    assert_eq!(state.inputs().len(), 3);
    assert!(state.report().is_none());

    let mut state = State::example();
    state.apply(Message::Loaded(Ok(("other.xls".into(), measurement()))));
    assert!(state.report().is_none());
    assert!(state.loaded().unwrap().excluded.is_empty());
}

#[test]
fn invalid_input_names_the_application() {
    let mut state = State::example();
    state.inputs_mut()[1].end = "x".into();
    state.evaluate();
    assert!(matches!(
        state.failure(),
        Some(Failure::RowRange(ApplicationNumber(2), _))
    ));
    assert!(state.report().is_none());
    assert_eq!(state.valid_rows().count(), 1);
}

#[test]
fn rois_can_be_left_out_and_taken_in_again() {
    let mut state = State::example();
    let roi = RoiNumber(5);
    state.toggle_roi(roi);
    assert!(state.report().is_none(), "results are outdated");
    state.evaluate();
    assert!(state.report().unwrap().excluded.contains(&roi));

    state.toggle_roi(roi);
    state.evaluate();
    assert!(state.report().unwrap().rois.contains(&roi));
}

#[test]
fn all_rois_can_be_left_out_and_taken_in() {
    let mut state = State::example();
    state.include_all(false);
    state.evaluate();
    assert!(matches!(
        state.failure(),
        Some(Failure::Evaluation(EvaluationError::NoRois))
    ));
    state.include_all(true);
    state.evaluate();
    assert!(state.report().unwrap().excluded.is_empty());
}

#[test]
fn focus_goes_round_and_keeps_the_results() {
    let mut state = State::example();
    let focused = |state: &State| state.loaded().unwrap().focused.map(|roi| roi.0);
    state.focus(Focus::Off);
    assert_eq!(focused(&state), None);
    assert!(state.focused_results().is_empty());
    for (focus, expected) in [
        (Focus::Previous, 12),
        (Focus::Next, 1),
        (Focus::Next, 2),
        (Focus::Previous, 1),
        (Focus::Previous, 12),
    ] {
        state.focus(focus);
        assert_eq!(focused(&state), Some(expected));
    }
    assert!(state.report().is_some());
}

#[test]
fn focused_results_need_complete_rows() {
    let mut state = State::example();
    // Excluded, but can be looked at.
    state.focus(Focus::Roi(RoiNumber(1)));
    assert_eq!(state.focused_results().len(), 2);
    state.inputs_mut()[0].end.clear();
    let results = state.focused_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0.number, ApplicationNumber(2));
}

#[test]
fn nothing_happens_without_a_table() {
    let mut state = State::default();
    state.evaluate();
    assert!(state.report().is_none() && state.failure().is_none());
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
    assert!(state.loaded().is_none() && state.report().is_none());
    assert_eq!(state.inputs().len(), 1);
}
