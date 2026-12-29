//! Generated data for the screenshot and for tests.

use super::state::{Focus, State};
use super::worker::Message;
use crate::evaluation::{
    ApplicationNumber, ExclusionReason, FIRST_ROW, Labels, Measurement, Roi, RoiNumber, TimeAxis,
};
use crate::saved::ApplicationInput;

const ROWS: usize = 400;
const ROIS: usize = 12;
const APPLICATIONS: [(&str, usize, usize); 2] =
    [("Substance A", 80, 130), ("Substance B", 240, 290)];

/// Two evaluated applications, one ROI excluded and one highlighted.
pub fn state() -> State {
    let mut state = State::default();
    let file = "experiment.xls".into();
    state.apply(Message::Loaded(Ok((file, measurement()))));
    enter_applications(&mut state);
    state.set_labels(Labels {
        animal: "M1".to_owned(),
        slice: "2".to_owned(),
        group: "Control".to_owned(),
        ..Labels::default()
    });
    state.toggle_roi(RoiNumber(1));
    state.set_reason(RoiNumber(1), Some(ExclusionReason::AmbiguousPeak));
    state.focus(Focus::Roi(RoiNumber(9)));
    state
}

fn enter_applications(state: &mut State) {
    state.set_application_count(APPLICATIONS.len());
    for (number, (name, start, end)) in (1..).zip(APPLICATIONS) {
        let input = ApplicationInput {
            name: name.to_owned(),
            start: start.to_string(),
            end: end.to_string(),
            ..ApplicationInput::default()
        };
        state.set_input(ApplicationNumber(number), input);
    }
}

/// Six evaluated measurements of two groups, open to be compared.
pub fn overview() -> State {
    let mut state = State::default();
    let groups = ["Control", "Disease"];
    for number in 1..=6 {
        // Reactions differ from animal to animal and are weaker in one group.
        let strength = [1.0, 0.55, 1.2, 0.7, 0.85, 0.45][number - 1];
        let file = format!("experiment {number}.xls").into();
        state.apply(Message::Loaded(Ok((file, scaled_measurement(strength)))));
        enter_applications(&mut state);
        state.set_labels(Labels {
            animal: format!("M{number}"),
            slice: "1".to_owned(),
            group: groups[(number - 1) % 2].to_owned(),
            ..Labels::default()
        });
        state.close();
    }
    state.set_comparing(true);
    state
}

fn measurement() -> Measurement {
    scaled_measurement(1.0)
}

fn scaled_measurement(strength: f64) -> Measurement {
    let rois = (1..=ROIS)
        .map(|roi| {
            let values = (FIRST_ROW..FIRST_ROW + ROWS).map(|row| Some(value(roi, row, strength)));
            Roi::new(RoiNumber(roi), values.collect())
        })
        .collect();
    let times = TimeAxis::new((0..ROWS).map(|index| Some(index as f64)).collect());
    Measurement { rois, times }
}

/// Every application causes a fast rise and a slow decay.
fn value(roi: usize, row: usize, strength: f64) -> f64 {
    let rise: f64 = APPLICATIONS
        .iter()
        .filter(|(_, start, _)| row >= *start)
        .map(|(_, start, _)| {
            let since = (row - start) as f64;
            (since / 6.0).min(1.0) * (-since / 40.0).exp()
        })
        .sum();
    let noise = ((row * (roi * 7 + 3)) % 11) as f64 - 5.0;
    100.0 + 8.0 * roi as f64 + strength * rise * 15.0 * roi as f64 + noise * 0.6
}
