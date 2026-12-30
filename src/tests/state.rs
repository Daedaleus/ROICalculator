use super::*;
use crate::app::example;
use crate::testutil::limit;
use crate::testutil::measurement;

fn edit(state: &mut State, number: usize, change: impl FnOnce(&mut ApplicationInput)) {
    let mut input = state.inputs()[number - 1].clone();
    change(&mut input);
    state.set_input(ApplicationNumber(number), input);
}

#[test]
fn results_follow_every_change() {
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
    edit(&mut state, 2, |input| input.end = "x".into());
    assert!(matches!(
        state.results(),
        [Ok(_), Err(Failure::RowRange(ApplicationNumber(2), _))]
    ));
    state.set_exporting(true);
    assert_eq!(state.page(), Page::Review, "nothing to export yet");
    assert!(state.report().is_none());
    assert_eq!(state.valid_rows().count(), 1);
}

#[test]
fn rois_can_be_left_out_and_taken_in_again() {
    let mut state = example::state();
    let roi = RoiNumber(5);
    state.toggle_roi(roi);
    assert!(state.report().unwrap().excluded.contains(&roi));

    state.toggle_roi(roi);
    assert!(state.report().unwrap().rois.contains(&roi));
}

#[test]
fn all_rois_can_be_left_out_and_taken_in() {
    let mut state = example::state();
    state.include_all(false);
    assert!(matches!(
        state.results()[0],
        Err(Failure::Evaluation(EvaluationError::NoRois))
    ));
    state.include_all(true);
    assert!(state.report().unwrap().excluded.is_empty());
}

#[test]
fn focus_goes_round_and_keeps_the_results() {
    let mut state = example::state();
    let focused = |state: &State| state.loaded().unwrap().focused.0;
    state.focus(Focus::Roi(RoiNumber(1)));
    for (focus, expected) in [
        (Focus::Previous, 12),
        (Focus::Next, 1),
        (Focus::Next, 2),
        (Focus::Previous, 1),
        (Focus::Previous, 12),
    ] {
        state.focus(focus);
        assert_eq!(focused(&state), expected);
    }
    assert!(state.report().is_some());
}

#[test]
fn focused_results_need_complete_rows() {
    let mut state = example::state();
    // Excluded, but can be looked at.
    state.focus(Focus::Roi(RoiNumber(1)));
    assert_eq!(state.focused_results().len(), 2);
    edit(&mut state, 1, |input| input.end.clear());
    let results = state.focused_results();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0.number, ApplicationNumber(2));
}

#[test]
fn nothing_happens_without_a_table() {
    let state = State::default();
    assert!(state.report().is_none() && state.failure().is_none());
    assert!(state.results().is_empty());
    assert_eq!(state.page(), Page::Start);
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
fn exported_until_something_changes() {
    let mut state = example::state();
    let exported = |state: &mut State| {
        state.saved();
        let mut recent = state.recent();
        recent.next().is_some_and(|(_, source)| source.exported)
    };
    assert!(!exported(&mut state));
    state.apply(Message::Exported(Ok(vec!["results.xlsx".into()])));
    assert!(exported(&mut state));
    state.set_reason(RoiNumber(1), None);
    assert!(!exported(&mut state));
}

#[test]
fn a_preview_does_not_end_another_job() {
    let mut state = example::state();
    state.begin_job();
    state.apply(Message::Previewed(Err(Failure::NoSignal)));
    assert!(state.is_busy() && state.failure().is_none());
}

#[test]
fn close_returns_to_the_start_and_keeps_the_applications() {
    let mut state = example::state();
    state.close();
    assert!(state.loaded().is_none() && state.report().is_none());
    assert_eq!(state.page(), Page::Start);
    assert_eq!(state.inputs().len(), 2);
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
    let mut state = State::new(state.saved().clone(), Settings::default().rule());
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
    state.close();
    load(&mut state, example.clone());
    assert!(state.loaded().unwrap().restored);

    state.start_over();
    assert_eq!(state.inputs(), [ApplicationInput::default()]);
    state.close();
    load(&mut state, example);
    assert!(!state.loaded().unwrap().restored);
}

#[test]
fn corrections_apply_to_the_focused_roi() {
    let mut state = example::state();
    let first = ApplicationNumber(1);
    let automatic = state.focused_results()[0].1;
    state.correct(first, Some(Correction::NoResponse));
    assert_eq!(state.focused_results()[0].1.amplitude, 0.0);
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
    state.set_rule(limit(1000.0));
    state.close();
    load(&mut state, example);
    let report = state.report().unwrap();
    assert_eq!(report.rule, limit(1000.0));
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
    edit(&mut state, 1, |input| input.treatment = "none".into());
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
    let mut state = State::new(saved, Settings::default().rule());
    // Unchanged entries stay as they were, also for an earlier version.
    let mut unchanged = MemoryStorage::default();
    eframe::set_value(&mut unchanged, "evaluations", state.saved());
    assert_eq!(unchanged.0["evaluations"], stored);

    load(&mut state, measurement());
    let loaded = state.loaded().unwrap();
    assert!(loaded.restored);
    assert_eq!(loaded.excluded, [RoiNumber(2)].into());
    assert_eq!(loaded.details.labels.animal, "M1");
    assert!(loaded.details.labels.group.is_empty() && loaded.details.reasons.is_empty());
    assert_eq!(state.inputs()[0].name, "A");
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

#[test]
fn results_are_kept_to_compare_them() {
    let mut state = example::state();
    let mean = state.report().unwrap().applications[0].mean_amplitude;
    state.close();
    let (measurement, evaluation) = state.evaluations().next().unwrap();
    let results = evaluation.results.clone().unwrap();
    let cells = &results.amplitudes[0];
    assert_eq!((results.amplitudes.len(), cells.len()), (2, 11));
    let kept = cells.iter().sum::<f64>() / cells.len() as f64;
    assert!((kept - mean).abs() < 0.01);

    // The choice stays when the measurement is evaluated again.
    state.set_compared(measurement, false);
    let file = "experiment.xls".into();
    let loaded = example::state().loaded().unwrap().measurement.clone();
    state.apply(Message::Loaded(Ok((file, loaded))));
    state.set_application_count(3);
    state.close();
    let (_, evaluation) = state.evaluations().next().unwrap();
    assert!(evaluation.not_compared);
    assert_eq!(evaluation.results, None, "incomplete");
}

#[test]
fn a_forgotten_measurement_does_not_come_back() {
    let mut state = example::overview();
    let (measurement, _) = state.evaluations().next().unwrap();
    let before = state.evaluations().count();
    state.forget(measurement);
    assert_eq!(state.evaluations().count(), before - 1);

    // The open one stays away until it is loaded again.
    let file: PathBuf = "experiment.xls".into();
    let measurement = example::state().loaded().unwrap().measurement.clone();
    let open = measurement.fingerprint();
    let load = |state: &mut State| {
        let loaded = (file.clone(), measurement.clone());
        state.apply(Message::Loaded(Ok(loaded)));
        state.set_application_count(3);
    };
    load(&mut state);
    state.forget(open);
    state.close();
    assert!(state.evaluations().all(|(entry, _)| entry != open));
    load(&mut state);
    state.close();
    assert!(state.evaluations().any(|(entry, _)| entry == open));
}

#[test]
fn noise_factor_and_reference_belong_to_the_measurement() {
    let mut state = example::state();
    let example = state.loaded().unwrap().measurement.clone();
    let rule = |noise_factor| ResponseRule {
        noise_factor,
        ..Settings::default().rule()
    };
    state.set_rule(rule(4.0));
    state.set_reference(Reference::Largest);
    load(&mut state, measurement());
    assert_eq!(state.rule(), rule(4.0), "also for the next measurement");
    state.set_rule(rule(7.0));
    state.set_reference(Reference::Last);

    load(&mut state, example);
    assert_eq!(state.rule(), rule(4.0));
    assert_eq!(state.report().unwrap().reference, Reference::Largest);
    assert_eq!(
        state.default_rule(),
        rule(7.0),
        "opening does not change it"
    );
    state.start_over();
    assert_eq!(state.rule(), rule(7.0));
    assert_eq!(state.reference(), Reference::First);
}

#[test]
fn a_removed_application_is_no_reference() {
    let mut state = example::state();
    state.set_reference(Reference::Application(ApplicationNumber(2)));
    state.set_application_count(1);
    assert_eq!(state.reference(), Reference::First);
}

#[test]
fn results_lost_by_the_new_rule_are_counted() {
    let mut state = example::state();
    let example = state.loaded().unwrap().measurement.clone();
    assert_eq!(state.no_longer_responses(), None, "a new evaluation");
    state.set_rule(limit(0.0));
    let all: usize = state
        .report()
        .unwrap()
        .applications
        .iter()
        .map(|a| a.results.len())
        .sum();

    // As version 0.7 stored it.
    let fingerprint = example.fingerprint();
    let mut saved = state.saved().clone();
    let mut evaluation = saved.get(fingerprint).unwrap().clone();
    evaluation.noise_factor = None;
    evaluation.results.as_mut().unwrap().noise_factor = None;
    saved.store(fingerprint, evaluation);

    let mut state = State::new(saved, limit(0.0));
    load(&mut state, example);
    assert_eq!(state.no_longer_responses(), Some((0, all)));
    state.set_rule(limit(1000.0));
    assert_eq!(state.no_longer_responses(), Some((all, all)));
    state.include_all(true);
    assert_eq!(state.no_longer_responses(), None, "other ROIs");
}
