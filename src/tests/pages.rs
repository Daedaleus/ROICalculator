use std::sync::mpsc::channel;

use eframe::egui::{Context, RawInput, Rect, pos2, vec2};

use super::*;
use crate::app::example;
use crate::app::history::Gesture;
use crate::app::state::Focus;
use crate::app::worker::Message;
use crate::evaluation::{ApplicationNumber, ExclusionReason, RoiNumber, RowRange};
use crate::presets::PresetField;

/// Draws a page a few times without a screen.
fn draw(state: &State, dark: bool, width: f32) -> Vec<egui::epaint::ClippedShape> {
    draw_sized(state, dark, vec2(width, 700.0))
}

fn draw_sized(state: &State, dark: bool, size: egui::Vec2) -> Vec<egui::epaint::ClippedShape> {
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
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
            ..RawInput::default()
        };
        let output = ctx.run_ui(input, |ui| {
            let action = show(
                ui,
                state,
                &Settings::default(),
                &Preview::default(),
                UpdateStatus::default(),
            );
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
    let overview = example::overview();
    assert_eq!(overview.page(), Page::Overview);
    let mut empty = State::default();
    empty.set_comparing(true);
    let pages = [
        &review,
        &export,
        &start,
        &incomplete,
        &overview,
        &empty,
        &State::default(),
    ];
    for state in pages {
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
            let new = show(
                ui,
                state,
                &Settings::default(),
                &Preview::default(),
                UpdateStatus::default(),
            );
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

/// Window with a state that reacts to clicks.
struct Window {
    ctx: Context,
    gesture: Gesture,
    state: State,
    settings: Settings,
}

impl Window {
    fn new(state: State) -> Self {
        let ctx = Context::default();
        theme::install(&ctx);
        Self {
            ctx,
            gesture: Gesture::default(),
            state,
            settings: Settings::default(),
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<egui::epaint::ClippedShape> {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 860.0))),
            events,
            ..RawInput::default()
        };
        let mut action = None;
        let output = self.ctx.run_ui(input, |ui| {
            let new = show(
                ui,
                &self.state,
                &self.settings,
                &Preview::default(),
                UpdateStatus::default(),
            );
            action = action.take().or(new);
        });
        let shapes = output.shapes.clone();
        output.drop_without_applying_deltas();
        match action {
            Some(Action::SetPresets(presets)) => self.settings.presets = presets,
            Some(Action::SetLabels(labels)) => self.state.set_labels(labels),
            Some(Action::SetReason(roi, reason)) => self.state.set_reason(roi, reason),
            Some(Action::SetInput(application, input)) => {
                self.state.set_input(application, input);
            }
            Some(Action::Compare(selection)) => self.state.selection = selection,
            Some(Action::SetComparing(comparing)) => self.state.set_comparing(comparing),
            Some(Action::SetCompared(measurement, compared)) => {
                self.state.set_compared(measurement, compared);
            }
            Some(Action::CompareAll(compared)) => self.state.set_all_compared(compared),
            Some(Action::Forget(measurement)) => self.state.forget(measurement),
            Some(Action::Undo) => self.state.undo(),
            Some(Action::Redo) => self.state.redo(),
            Some(Action::Focus(focus)) => self.state.focus(focus),
            Some(Action::ToggleRoi(roi)) => self.state.toggle_roi(roi),
            Some(_) => panic!("another action"),
            None => {}
        }
        self.state.track();
        if self.gesture.has_ended(&self.ctx) {
            self.state.end_step();
        }
        shapes
    }

    fn click(&mut self, position: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.frame(vec![egui::Event::PointerMoved(position)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
    }

    /// Settled, after menus have opened or closed.
    fn shapes(&mut self) -> Vec<egui::epaint::ClippedShape> {
        self.frame(vec![]);
        self.frame(vec![]);
        self.frame(vec![])
    }

    /// Clicks the last drawn text like this; menus are drawn last.
    fn click_text(&mut self, wanted: &str) {
        let texts = texts_above(self.shapes(), f32::INFINITY);
        let found = texts.iter().rev().find(|(text, _)| text == wanted);
        let (_, area) = found.unwrap_or_else(|| panic!("{wanted} is missing in {texts:?}"));
        self.click(area.center());
    }

    /// Opens the menu of a field: its arrow is the next one right of a text.
    fn open_menu(&mut self, text: &str) {
        let shapes = self.shapes();
        let arrows: Vec<_> = shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Path(path) if path.closed && path.points.len() == 3 => {
                    Some(path.visual_bounding_rect().center())
                }
                _ => None,
            })
            .collect();
        let texts = texts_above(shapes, f32::INFINITY);
        let (_, field) = texts.iter().find(|(found, _)| found == text).unwrap();
        let arrow = arrows
            .into_iter()
            .filter(|arrow| (arrow.y - field.center().y).abs() < 12.0 && arrow.x > field.left())
            .min_by(|a, b| a.x.total_cmp(&b.x));
        self.click(arrow.expect("the field has a menu"));
    }

    fn press(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn labels(&self) -> &crate::evaluation::Labels {
        &self.state.loaded().unwrap().details.labels
    }
}

#[test]
fn own_texts_are_remembered_chosen_and_forgotten() {
    let mut window = Window::new(example::state());
    window.open_menu("Gruppe");
    window.click_text("„Control“ merken");
    assert_eq!(window.settings.presets.of(PresetField::Group), ["Control"]);

    let mut labels = window.labels().clone();
    labels.group.clear();
    window.state.set_labels(labels);
    window.click_text("Control");
    assert_eq!(window.labels().group, "Control");

    window.open_menu("Gruppe");
    window.click_text("×");
    assert!(window.settings.presets.is_empty());
    assert_eq!(window.labels().group, "Control", "what is entered stays");
}

#[test]
fn treatments_are_chosen_for_one_application() {
    let mut window = Window::new(example::state());
    window
        .settings
        .presets
        .add(PresetField::Treatment, "MRS2211");
    window.open_menu("Behandlung");
    window.click_text("MRS2211");
    let treatments: Vec<_> = window.state.inputs().iter().map(|i| &i.treatment).collect();
    assert_eq!(treatments, ["MRS2211", ""]);
}

#[test]
fn own_reasons_are_chosen_like_the_others() {
    let mut state = example::state();
    let roi = RoiNumber(1);
    state.focus(Focus::Roi(roi));
    let mut window = Window::new(state);
    window
        .settings
        .presets
        .add(PresetField::ExclusionReason, "cell moved");
    window.click_text("Peak nicht eindeutig");
    window.click_text("cell moved");
    let reason = |window: &Window| {
        let reasons = &window.state.loaded().unwrap().details.reasons;
        reasons.get(&roi).cloned()
    };
    let own = |text: &str| Some(ExclusionReason::Other(text.to_owned()));
    assert_eq!(reason(&window), own("cell moved"));

    window.click_text("cell moved");
    window.click_text("Eigenen Grund schreiben …");
    assert_eq!(reason(&window), own(""));
    window.state.set_reason(roi, own("drift"));
    window.click_text("Merken");
    let reasons = window.settings.presets.of(PresetField::ExclusionReason);
    assert_eq!(reasons, ["cell moved", "drift"]);
}

#[test]
fn rois_are_reviewed_with_the_keyboard() {
    use egui::{Key, Modifiers};
    let mut window = Window::new(example::state());
    let focused = |window: &Window| window.state.loaded().unwrap().focused.0;
    let left_out = |window: &Window| {
        let loaded = window.state.loaded().unwrap();
        loaded.excluded.contains(&loaded.focused)
    };
    window.state.focus(Focus::Roi(RoiNumber(5)));
    window.press(Key::ArrowDown, Modifiers::NONE);
    window.press(Key::ArrowRight, Modifiers::NONE);
    window.press(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(focused(&window), 6);
    window.press(Key::Space, Modifiers::NONE);
    assert!(left_out(&window));

    window.press(Key::ArrowDown, Modifiers::NONE);
    window.press(Key::Z, Modifiers::COMMAND);
    assert_eq!(focused(&window), 6, "shows what has changed");
    assert!(!left_out(&window));
    window.press(Key::Y, Modifiers::COMMAND);
    assert!(left_out(&window));
    window.click_text("Rückgängig");
    assert!(!left_out(&window));
    window.press(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert!(left_out(&window));
}

#[test]
fn typing_in_a_field_is_one_step() {
    use egui::{Event, Key, Modifiers};
    let mut window = Window::new(example::state());
    window.click_text("Control");
    for letter in ["a", " ", "b"] {
        window.frame(vec![Event::Text(letter.into())]);
        window.press(Key::ArrowRight, Modifiers::NONE);
    }
    assert_ne!(window.labels().group, "Control");
    let roi = window.state.loaded().unwrap().focused;
    // Outside of the field.
    window.click(pos2(1270.0, 850.0));
    window.press(Key::Z, Modifiers::COMMAND);
    assert_eq!(window.labels().group, "Control");
    assert_eq!(window.state.loaded().unwrap().focused, roi);
    // The step before is the preparation of the example.
    window.press(Key::Z, Modifiers::COMMAND);
    assert!(!window.state.can_undo());
}

#[test]
fn the_list_follows_the_keyboard() {
    let mut measurement = crate::testutil::measurement();
    let values = crate::testutil::values(100, &[]);
    measurement.rois = (1..=60).map(|n| crate::testutil::roi(n, &values)).collect();
    let mut state = State::default();
    state.apply(Message::Loaded(Ok(("many.xls".into(), measurement))));
    let mut window = Window::new(state);
    let shows = |window: &mut Window, number: &str| {
        let texts = texts_above(window.shapes(), 860.0);
        texts.iter().any(|(text, _)| text == number)
    };
    assert!(!shows(&mut window, "60"));
    window.press(egui::Key::ArrowUp, egui::Modifiers::NONE);
    // The list moves for a moment.
    for _ in 0..20 {
        window.shapes();
    }
    assert!(shows(&mut window, "60"));
}

#[test]
fn measurements_are_compared_on_their_own_page() {
    let mut state = example::overview();
    state.set_comparing(false);
    let mut window = Window::new(state);
    window.click_text("Alle Messungen vergleichen");
    let shows = |window: &mut Window, wanted: &str| {
        let texts = texts_above(window.shapes(), f32::INFINITY);
        texts.iter().any(|(text, _)| text == wanted)
    };
    assert!(shows(&mut window, "36"), "three measurements with 12 cells");
    window.click_text("Tiere");
    assert!(shows(&mut window, "3") && !shows(&mut window, "36"));

    let (measurement, _) = window.state.evaluations().next().unwrap();
    window.state.set_compared(measurement, false);
    assert!(shows(&mut window, "2"));
    window.click_text("← Messungen");
    assert_eq!(window.state.page(), Page::Start);
}

#[test]
fn applications_are_compared_below_the_results() {
    let shows = |state: State| {
        let texts = texts_above(draw_high(&state), f32::INFINITY);
        let title = "Im Vergleich zur ersten Applikation";
        texts.iter().any(|(text, _)| text == title)
    };
    assert!(shows(example::state()));
    let mut single = example::state();
    single.set_application_count(1);
    assert!(!shows(single));
}

/// Draws the page without having to scroll.
fn draw_high(state: &State) -> Vec<egui::epaint::ClippedShape> {
    draw_sized(state, false, vec2(1280.0, 1600.0))
}

#[test]
fn measurements_are_taken_out_of_the_comparison_and_the_list() {
    let mut window = Window::new(example::overview());
    let compared = |window: &Window| {
        let evaluations = window.state.evaluations();
        evaluations.filter(|(_, saved)| !saved.not_compared).count()
    };
    assert_eq!(compared(&window), 6);
    window.click_text("Keine");
    assert_eq!(compared(&window), 0);
    window.click_text("Alle");
    assert_eq!(compared(&window), 6);

    window.click_text("×");
    assert_eq!(window.state.evaluations().count(), 5);

    // Also in the list of the start page.
    window.state.set_comparing(false);
    window.click_text("×");
    assert_eq!(window.state.evaluations().count(), 4);
}
