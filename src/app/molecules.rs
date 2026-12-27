//! Combinations of a few atoms with one task.

use eframe::egui::{ComboBox, Ui};

use super::state::{ApplicationInput, Focus, Loaded};
use super::{atoms, theme};
use crate::evaluation::{ApplicationNumber, RoiNumber};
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

/// Name, start and end of one application; returns whether one of them changed.
pub fn application(ui: &mut Ui, number: ApplicationNumber, input: &mut ApplicationInput) -> bool {
    let name_label = tr!("input.name", application = number.0);
    let name = atoms::text_input(ui, name_label, &mut input.name, theme::NAME_INPUT_WIDTH);
    let row_width = theme::ROW_INPUT_WIDTH;
    let start = atoms::text_input(ui, tr!("input.start"), &mut input.start, row_width);
    let end = atoms::text_input(ui, tr!("input.end"), &mut input.end, row_width);
    ui.end_row();
    name || start || end
}

/// Change of the ROIs to evaluate.
pub enum RoiChange {
    Toggle(RoiNumber),
    /// Take all in (`true`) or leave all out.
    All(bool),
}

/// One checkbox per ROI and buttons for all of them.
pub fn roi_choice(ui: &mut Ui, loaded: &Loaded) -> Option<RoiChange> {
    let mut change = None;
    ui.horizontal(|ui| {
        ui.label(tr!("input.rois"));
        if ui.button(tr!("input.all_rois")).clicked() {
            change = Some(RoiChange::All(true));
        }
        if ui.button(tr!("input.no_rois")).clicked() {
            change = Some(RoiChange::All(false));
        }
    });
    ui.horizontal_wrapped(|ui| {
        for roi in &loaded.measurement.rois {
            let mut included = !loaded.excluded.contains(&roi.number);
            if ui
                .checkbox(&mut included, roi.number.0.to_string())
                .changed()
            {
                change = Some(RoiChange::Toggle(roi.number));
            }
        }
    });
    change
}

/// Choice of the ROI that stands out in the chart, also step by step.
pub fn focus_choice(ui: &mut Ui, loaded: &Loaded) -> Option<Focus> {
    let name = |number: RoiNumber| tr!("chart.roi", roi = number.0);
    let mut choice = None;
    ui.horizontal(|ui| {
        ui.label(tr!("chart.focus"));
        if ui.button("◀").clicked() {
            choice = Some(Focus::Previous);
        }
        let selected = loaded.focused.map_or_else(|| tr!("chart.no_focus"), name);
        ComboBox::from_id_salt("focus")
            .selected_text(selected)
            .show_ui(ui, |ui| {
                let off = loaded.focused.is_none();
                if ui.selectable_label(off, tr!("chart.no_focus")).clicked() {
                    choice = Some(Focus::Off);
                }
                for roi in &loaded.measurement.rois {
                    let current = loaded.focused == Some(roi.number);
                    if ui.selectable_label(current, name(roi.number)).clicked() {
                        choice = Some(Focus::Roi(roi.number));
                    }
                }
            });
        if ui.button("▶").clicked() {
            choice = Some(Focus::Next);
        }
    });
    choice
}
