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
    state.apply(Message::Exported(Ok(vec!["results.xlsx".into()])));
    assert!(state.failure().is_none());
    assert!(!state.exported().is_empty());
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
    let mut state = State::new(state.saved().clone(), 6.0);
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
fn rows_are_set_in_the_chart_once_per_choice() {
    let (first, second) = (ApplicationNumber(1), ApplicationNumber(2));
    let mut state = example::state();
    let start = |state: &State, index: usize| state.inputs()[index].start.clone();
    state.choose_placing(first);
    state.choose_placing(first);
    assert_eq!(state.placing(), None, "chosen again: cancelled");

    state.choose_placing(first);
    state.choose_placing(second);
    state.finish_placing(RowRange::new(200, 220).ok());
    assert_eq!(
        (start(&state, 0), start(&state, 1)),
        ("80".into(), "200".into())
    );
    assert_eq!(state.placing(), None);

    state.choose_placing(second);
    state.set_rows(second, RowRange::new(210, 220).unwrap());
    state.finish_placing(None);
    assert_eq!(start(&state, 1), "210", "rows of the drag stay");
}

#[test]
fn the_limit_applies_to_results_and_survives_a_reset() {
    let mut state = example::state();
    let example = state.loaded().unwrap().measurement.clone();
    state.set_response_limit(1000.0);
    assert!(state.report().is_none(), "results are outdated");
    state.reset();
    load(&mut state, example);
    state.evaluate();
    let report = state.report().unwrap();
    assert_eq!(report.response_limit, 1000.0);
    assert_eq!(report.applications[0].mean_amplitude, 0.0);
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
    state.inputs_mut()[0].treatment = "none".into();
    let own = ExclusionReason::Other("moved".into());
    state.set_reason(RoiNumber(1), Some(own));
    let mut storage = MemoryStorage::default();
    eframe::set_value(&mut storage, "evaluations", state.saved());
    let stored: Option<SavedEvaluations> = eframe::get_value(&storage, "evaluations");
    assert_eq!(stored.as_ref(), Some(state.saved()));
}

/// As version 0.2 stored it.
#[test]
fn evaluations_of_earlier_versions_are_read() {
    let stored = "(version:1,entries:[((13021042959621914974),(applications:[(name:\"A\",\
        start:\"42\",end:\"50\")],excluded:[(2)],corrections:[((1),(3),Peak(47))],\
        labels:(animal:\"M1\",slice:\"2\")))])";
    let mut storage = MemoryStorage::default();
    storage.0.insert("evaluations".into(), stored.into());
    let saved: SavedEvaluations = eframe::get_value(&storage, "evaluations").unwrap();
    let mut state = State::new(saved, 6.0);
    load(&mut state, measurement());
    let loaded = state.loaded().unwrap();
    assert!(loaded.restored);
    assert_eq!(loaded.excluded, [RoiNumber(2)].into());
    assert_eq!(loaded.details.labels.animal, "M1");
    assert!(loaded.details.labels.group.is_empty() && loaded.details.reasons.is_empty());
    assert_eq!(state.inputs()[0].name, "A");
    // Unchanged entries stay as they were, also for an earlier version.
    let mut storage = MemoryStorage::default();
    eframe::set_value(&mut storage, "evaluations", state.saved());
    assert_eq!(storage.0["evaluations"], stored);
}

#[test]
fn reasons_follow_the_choice_of_the_rois() {
    let mut state = example::state();
    let reasons = |state: &State| state.loaded().unwrap().details.reasons.len();
    let first = RoiNumber(1);
    assert_eq!(reasons(&state), 1);
    state.set_reason(first, None);
    assert_eq!(reasons(&state), 0);
    assert!(state.report().is_some(), "results do not depend on it");

    let reason = Some(ExclusionReason::NoClearResponse);
    state.set_reason(first, reason.clone());
    state.include_all(false);
    assert_eq!(reasons(&state), 1);
    state.toggle_roi(first);
    assert_eq!(reasons(&state), 0, "evaluated again");
    state.toggle_roi(first);
    state.set_reason(first, reason);
    state.include_all(true);
    assert_eq!(reasons(&state), 0);
}
