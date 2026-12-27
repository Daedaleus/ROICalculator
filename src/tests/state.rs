use super::*;
use crate::app::example;
use crate::testutil::measurement;

#[test]
fn changed_inputs_discard_the_results() {
    let mut state = example::state();
    assert!(state.report().is_some());
    state.set_application_count(3);
    assert_eq!(state.inputs().len(), 3);
    assert!(state.report().is_none());

    let mut state = example::state();
    state.apply(Message::Loaded(Ok(("other.xls".into(), measurement()))));
    assert!(state.report().is_none());
    assert!(state.loaded().unwrap().excluded.is_empty());
}

#[test]
fn invalid_input_names_the_application() {
    let mut state = example::state();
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
    let mut state = example::state();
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
    let mut state = example::state();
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
    let mut state = example::state();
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
    let mut state = example::state();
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
    let mut state = example::state();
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
    let mut state = example::state();
    state.reset();
    assert!(state.loaded().is_none() && state.report().is_none());
    assert_eq!(state.inputs().len(), 1);
}

fn load(state: &mut State, measurement: Measurement) {
    state.apply(Message::Loaded(Ok(("table.xls".into(), measurement))));
}

#[test]
fn evaluation_is_restored_with_its_measurement() {
    let mut state = example::state();
    let first = ApplicationNumber(1);
    let example = state.loaded().unwrap().measurement.clone();
    state.correct(first, Some(Correction::Peak(100)));

    // Another measurement in between and a new start of the program.
    load(&mut state, measurement());
    let loaded = state.loaded().unwrap();
    assert!(!loaded.restored && loaded.excluded.is_empty());
    assert_eq!(state.inputs().len(), 2, "same applications as before");
    state.set_application_count(1);
    let mut state = State::new(state.saved().clone());
    load(&mut state, example);

    let loaded = state.loaded().unwrap();
    assert!(loaded.restored);
    assert_eq!(loaded.excluded, [RoiNumber(1)].into());
    assert_eq!(state.inputs()[1].name, "Substance B");
    state.focus(Focus::Roi(RoiNumber(9)));
    assert_eq!(state.focused_results()[0].1.peak_row, Some(100));
}

#[test]
fn reset_keeps_the_evaluation_but_start_over_does_not() {
    let mut state = example::state();
    let example = state.loaded().unwrap().measurement.clone();
    state.reset();
    load(&mut state, example.clone());
    assert!(state.loaded().unwrap().restored);

    state.start_over();
    assert_eq!(state.inputs(), [ApplicationInput::default()]);
    state.reset();
    load(&mut state, example);
    assert!(!state.loaded().unwrap().restored);
}

#[test]
fn corrections_apply_to_the_focused_roi() {
    let mut state = example::state();
    let first = ApplicationNumber(1);
    let automatic = state.focused_results()[0].1;
    state.correct(first, Some(Correction::NoResponse));
    assert!(state.report().is_none(), "results are outdated");
    assert_eq!(state.focused_results()[0].1.amplitude, 0.0);
    state.evaluate();
    assert_eq!(state.report().unwrap().corrected().count(), 1);

    state.correct(first, None);
    assert_eq!(state.focused_results()[0].1, automatic);
}

#[test]
fn applications_are_placed_after_the_others() {
    let rows_of = |state: &State, number| {
        let mut rows = state.valid_rows();
        let found = rows.find(|(n, _)| *n == ApplicationNumber(number));
        found.map(|(_, rows)| (rows.start(), rows.end()))
    };
    let mut state = example::state();
    state.set_application_count(4);
    // The baseline starts after the application before.
    state.place(ApplicationNumber(3));
    assert_eq!(rows_of(&state, 3), Some((331, 391)));
    // No room left: at the end of the table.
    state.place(ApplicationNumber(4));
    assert_eq!(rows_of(&state, 4), Some((341, 401)));

    let mut state = State::default();
    load(&mut state, measurement());
    state.place(ApplicationNumber(1));
    assert_eq!(rows_of(&state, 1), Some((42, 100)));
}

/// Storage of eframe in memory; it writes another format than JSON.
#[derive(Default)]
struct MemoryStorage(std::collections::HashMap<String, String>);

impl eframe::Storage for MemoryStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

#[test]
fn evaluations_survive_the_storage() {
    let mut state = example::state();
    let peak = Some(Correction::Peak(100));
    state.correct(ApplicationNumber(1), peak);
    state.correct(ApplicationNumber(2), Some(Correction::NoResponse));
    let mut storage = MemoryStorage::default();
    eframe::set_value(&mut storage, "evaluations", state.saved());
    let stored: Option<SavedEvaluations> = eframe::get_value(&storage, "evaluations");
    assert_eq!(stored.as_ref(), Some(state.saved()));
}
