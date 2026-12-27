//! Combinations of a few atoms with one task.

use eframe::egui::{ComboBox, Ui};

use super::atoms;
use super::state::FrameInput;
use crate::evaluation::ApplicationNumber;
use crate::i18n::{Language, Locale};
use crate::tr;

/// Choice of the interface language; returns the new one after a change.
pub fn language_choice(ui: &mut Ui, current: Language) -> Option<Language> {
    let mut selected = current;
    let options = std::iter::once(Language::System).chain(Locale::ALL.map(Language::Fixed));
    ComboBox::from_label(tr!("settings.language"))
        .selected_text(language_name(current))
        .show_ui(ui, |ui| {
            for option in options {
                ui.selectable_value(&mut selected, option, language_name(option));
            }
        });
    (selected != current).then_some(selected)
}

fn language_name(language: Language) -> String {
    match language {
        Language::System => tr!("settings.language_system"),
        Language::Fixed(locale) => locale.native_name().to_owned(),
    }
}

/// Start and end of one application; returns whether one of them changed.
pub fn frame_range(ui: &mut Ui, number: ApplicationNumber, input: &mut FrameInput) -> bool {
    ui.horizontal(|ui| {
        let start_label = tr!("input.start", application = number.0);
        let end_label = tr!("input.end", application = number.0);
        let start_changed = atoms::frame_input(ui, start_label, &mut input.start);
        let end_changed = atoms::frame_input(ui, end_label, &mut input.end);
        start_changed || end_changed
    })
    .inner
}
