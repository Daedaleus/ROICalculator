use super::*;
use crate::app::example;
use crate::app::state::{Focus, State};
use crate::evaluation::{ApplicationNumber, Correction, RowRange};

fn step(state: &mut State, change: impl FnOnce(&mut State)) {
    change(state);
    state.track();
    state.end_step();
}

fn rows(state: &State) -> Vec<usize> {
    state.valid_rows().map(|(_, rows)| rows.start()).collect()
}

#[test]
fn every_change_can_be_undone() {
    let mut state = example::state();
    state.track();
    state.end_step();
    let original = state.report().unwrap().clone();
    let changes: [fn(&mut State); 7] = [
        |state| state.set_rule(crate::testutil::limit(20.0)),
        |state| state.set_reference(crate::evaluation::Reference::Last),
        |state| state.include_all(false),
        |state| state.set_application_count(1),
        |state| state.set_rows(ApplicationNumber(1), RowRange::new(90, 120).unwrap()),
        |state| state.correct(ApplicationNumber(1), Some(Correction::NoResponse)),
        State::start_over,
    ];
    let start = rows(&state);
    assert!(start.len() == 2);
    for change in changes {
        step(&mut state, change);
        assert_ne!(state.report(), Some(&original));
        state.undo();
        assert_eq!(state.report(), Some(&original));
        state.redo();
        assert_ne!(state.report(), Some(&original));
        state.undo();
    }
    assert_eq!(rows(&state), start);
}

#[test]
fn dragging_is_one_step() {
    let mut state = example::state();
    step(&mut state, |_| {});
    let before = rows(&state);
    let depth = state.can_undo();
    for start in 81..90 {
        state.set_rows(ApplicationNumber(1), RowRange::new(start, 130).unwrap());
        state.track();
    }
    state.end_step();
    state.undo();
    assert_eq!(rows(&state), before);
    assert_eq!(state.can_undo(), depth);
}

#[test]
fn a_new_change_replaces_what_was_undone() {
    let mut state = example::state();
    step(&mut state, |_| {});
    step(&mut state, |state| state.toggle_roi(RoiNumber(3)));
    state.undo();
    step(&mut state, |state| state.toggle_roi(RoiNumber(4)));
    state.redo();
    let excluded = &state.loaded().unwrap().excluded;
    assert!(!excluded.contains(&RoiNumber(3)) && excluded.contains(&RoiNumber(4)));
}

#[test]
fn looking_at_rois_is_no_change() {
    let mut state = State::default();
    step(&mut state, State::undo);
    let mut state = example::state();
    step(&mut state, |_| {});
    let before = state.can_undo();
    step(&mut state, |state| state.focus(Focus::Next));
    assert_eq!(state.can_undo(), before);
}
