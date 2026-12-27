//! Generated data for the screenshot and for tests.

use super::state::{Focus, State};
use super::worker::Message;
use crate::evaluation::{ExclusionReason, FIRST_ROW, Measurement, Roi, RoiNumber, TimeAxis};

const ROWS: usize = 400;
const ROIS: usize = 12;
const APPLICATIONS: [(&str, usize, usize); 2] =
    [("Substance A", 80, 130), ("Substance B", 240, 290)];

/// Two evaluated applications, one ROI excluded and one highlighted.
pub fn state() -> State {
    let mut state = State::default();
    let file = "experiment.xls".into();
    state.apply(Message::Loaded(Ok((file, measurement()))));
    state.set_application_count(APPLICATIONS.len());
    for (input, (name, start, end)) in state.inputs_mut().iter_mut().zip(APPLICATIONS) {
        input.name = name.to_owned();
        input.start = start.to_string();
        input.end = end.to_string();
    }
    if let Some(labels) = state.labels_mut() {
        labels.animal = "M1".to_owned();
        labels.slice = "2".to_owned();
        labels.group = "Control".to_owned();
    }
    state.toggle_roi(RoiNumber(1));
    state.set_reason(RoiNumber(1), Some(ExclusionReason::AmbiguousPeak));
    state.focus(Focus::Roi(RoiNumber(9)));
    state.evaluate();
    state
}

fn measurement() -> Measurement {
    let rois = (1..=ROIS)
        .map(|roi| {
            let values = (FIRST_ROW..FIRST_ROW + ROWS).map(|row| Some(value(roi, row)));
            Roi::new(RoiNumber(roi), values.collect())
        })
        .collect();
    let times = TimeAxis::new((0..ROWS).map(|index| Some(index as f64)).collect());
    Measurement { rois, times }
}

/// Every application causes a fast rise and a slow decay.
fn value(roi: usize, row: usize) -> f64 {
    let rise: f64 = APPLICATIONS
        .iter()
        .filter(|(_, start, _)| row >= *start)
        .map(|(_, start, _)| {
            let since = (row - start) as f64;
            (since / 6.0).min(1.0) * (-since / 40.0).exp()
        })
        .sum();
    let noise = ((row * (roi * 7 + 3)) % 11) as f64 - 5.0;
    100.0 + 8.0 * roi as f64 + rise * 15.0 * roi as f64 + noise * 0.6
}
