use std::sync::mpsc::channel;

use eframe::egui::{Context, RawInput, Rect, pos2, vec2};

use super::*;
use crate::app::example;
use crate::app::state::Focus;
use crate::app::worker::Message;
use crate::evaluation::{ApplicationNumber, RowRange};

/// Draws a page a few times without a screen.
fn draw(state: &State, dark: bool, width: f32) -> Vec<egui::epaint::ClippedShape> {
    let ctx = Context::default();
    theme::install(&ctx);
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let (sender, shapes) = channel();
    for _ in 0..3 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 700.0))),
            ..RawInput::default()
        };
        let output = ctx.run_ui(input, |ui| {
            let action = show(ui, state, &Settings::default(), &Preview::default());
            assert!(action.is_none(), "nothing was clicked");
        });
        sender.send(output.shapes.clone()).unwrap();
        output.drop_without_applying_deltas();
    }
    shapes.try_iter().last().unwrap()
}

#[test]
fn every_page_can_be_drawn() {
    let review = example::state();
    let mut export = example::state();
    export.set_exporting(true);
    assert_eq!(export.page(), Page::Export);
    let mut start = example::state();
    start.close();
    assert_eq!(start.page(), Page::Start);
    assert_eq!(start.recent().count(), 1);
    let mut incomplete = example::state();
    incomplete.set_application_count(3);
    for state in [&review, &export, &start, &incomplete, &State::default()] {
        for dark in [false, true] {
            for width in [theme::MIN_WINDOW_SIZE[0], 1600.0] {
                assert!(draw(state, dark, width).len() > 5);
            }
        }
    }
}

/// Clicks at this position and returns what the page reports.
fn click(state: &State, position: egui::Pos2) -> Option<Action> {
    let ctx = Context::default();
    theme::install(&ctx);
    let button = |pressed| egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let frames = [
        vec![],
        vec![egui::Event::PointerMoved(position)],
        vec![button(true)],
        vec![button(false)],
    ];
    let mut action = None;
    for events in frames {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 860.0))),
            events,
            ..RawInput::default()
        };
        let output = ctx.run_ui(input, |ui| {
            let new = show(ui, state, &Settings::default(), &Preview::default());
            action = action.take().or(new);
        });
        output.drop_without_applying_deltas();
    }
    action
}

/// The box to leave a ROI out lies on the row that chooses it.
#[test]
fn rows_of_the_list_choose_and_leave_out() {
    let state = example::state();
    let below_the_buttons = |x: f32| pos2(x, 330.0);
    let action = click(&state, below_the_buttons(120.0));
    let Some(Action::Focus(Focus::Roi(chosen))) = action else {
        panic!("the row chooses its ROI");
    };
    let action = click(&state, below_the_buttons(28.0));
    assert!(matches!(action, Some(Action::ToggleRoi(roi)) if roi == chosen));
}

/// Texts in the upper part of the window with their visible areas.
fn texts_above(shapes: Vec<egui::epaint::ClippedShape>, bottom: f32) -> Vec<(String, Rect)> {
    let texts = shapes.into_iter().filter_map(|shape| match shape.shape {
        egui::Shape::Text(text) => {
            let area = text.galley.rect.translate(text.pos.to_vec2());
            let area = area.intersect(shape.clip_rect);
            Some((text.galley.text().to_owned(), area))
        }
        _ => None,
    });
    texts
        .filter(|(text, area)| !text.is_empty() && area.is_positive() && area.top() < bottom)
        .collect()
}

#[test]
fn nothing_overlaps_in_the_header() {
    let example = example::state();
    let measurement = example.loaded().unwrap().measurement.clone();
    let mut state = State::default();
    let file = "260101-A long name with date, substance and treatment 10-04.xls";
    state.apply(Message::Loaded(Ok((file.into(), measurement))));
    for exporting in [false, true] {
        if exporting {
            state.set_rows(ApplicationNumber(1), RowRange::new(80, 130).unwrap());
        }
        state.set_exporting(exporting);
        for width in [
            theme::MIN_WINDOW_SIZE[0],
            900.0,
            1100.0,
            1280.0,
            1366.0,
            1920.0,
        ] {
            let texts = texts_above(draw(&state, false, width), 85.0);
            assert!(texts.len() > 4, "{texts:?}");
            for (index, (text, area)) in texts.iter().enumerate() {
                assert!(area.right() <= width, "{width}: {text} is cut off");
                for (other, other_area) in &texts[..index] {
                    let common = area.shrink(1.0).intersect(*other_area);
                    assert!(!common.is_positive(), "{width}: {text} on {other}");
                }
            }
        }
    }
}
