//! Sections of the page. They report what the user wants as [`Action`].

use eframe::egui::{Button, Slider, Ui};

use super::state::{MAX_APPLICATIONS, State};
use super::{atoms, molecules};
use crate::evaluation::ApplicationNumber;
use crate::i18n::Language;
use crate::{present, tr};

const GITHUB_LABEL: &str = "GitHub";

pub enum Action {
    SetLanguage(Language),
    LoadFile,
    Reset,
    Evaluate,
    Export,
}

/// Link to the project and choice of the language.
pub fn header(ui: &mut Ui, language: Language) -> Option<Action> {
    let choice = ui
        .horizontal(|ui| {
            ui.hyperlink_to(GITHUB_LABEL, env!("CARGO_PKG_REPOSITORY"));
            molecules::language_choice(ui, language)
        })
        .inner;
    atoms::section_separator(ui);
    choice.map(Action::SetLanguage)
}

/// File and frame ranges of the applications.
pub fn form(ui: &mut Ui, state: &mut State) -> Option<Action> {
    let mut action = None;
    match state.file() {
        Some(file) => ui.label(file.display().to_string()),
        None => ui.label(tr!("file.none")),
    };
    ui.horizontal(|ui| {
        if ui.button(tr!("file.load")).clicked() {
            action = Some(Action::LoadFile);
        }
        if ui.button(tr!("input.reset")).clicked() {
            action = Some(Action::Reset);
        }
    });

    let mut count = state.inputs().len();
    let slider = Slider::new(&mut count, 1..=MAX_APPLICATIONS).text(tr!("input.application_count"));
    if ui.add(slider).changed() {
        state.set_application_count(count);
    }
    atoms::section_separator(ui);

    let mut changed = false;
    for (index, input) in state.inputs_mut().iter_mut().enumerate() {
        changed |= molecules::frame_range(ui, ApplicationNumber(index + 1), input);
    }
    if changed {
        state.discard_results();
    }
    atoms::section_separator(ui);

    let evaluate = Button::new(tr!("input.evaluate"));
    if ui.add_enabled(state.file().is_some(), evaluate).clicked() {
        action = Some(Action::Evaluate);
    }
    action
}

/// Progress, error or results of the last job.
pub fn results(ui: &mut Ui, state: &State) -> Option<Action> {
    if state.is_busy() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(tr!("app.busy"));
        });
    }
    if let Some(failure) = state.failure() {
        atoms::error_text(ui, failure.user_text());
    }
    let report = state.report()?;
    ui.label(present::summary(report));
    for application in &report.applications {
        ui.label(present::application_result(application));
    }
    let export = ui.button(tr!("results.export")).clicked();
    if let Some(file) = state.exported() {
        ui.label(tr!("results.exported", file = file.display()));
    }
    export.then_some(Action::Export)
}
