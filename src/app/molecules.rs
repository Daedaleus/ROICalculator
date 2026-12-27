//! Combinations of a few atoms with one task.

use eframe::egui::{Button, CollapsingHeader, ComboBox, DragValue, Grid, ScrollArea, Ui};

use super::state::{Focus, Loaded};
use super::{atoms, theme};
use crate::evaluation::{
    Application, ApplicationNumber, Correction, ExclusionReason, Labels, RoiNumber, RoiResult,
};
use crate::i18n::{Language, Locale};
use crate::saved::ApplicationInput;
use crate::settings::FigureSettings;
use crate::{present, tr};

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

pub enum ApplicationChange {
    Edited,
    /// Rows should be set in the chart, or no longer.
    Place,
}

/// Name, treatment, start and end of one application. `placing` tells whether its rows are
/// being set in the chart; `None` without a chart.
pub fn application(
    ui: &mut Ui,
    number: ApplicationNumber,
    input: &mut ApplicationInput,
    placing: Option<bool>,
) -> Option<ApplicationChange> {
    let name_label = tr!("input.name", application = number.0);
    let name = atoms::text_input(ui, name_label, &mut input.name, theme::NAME_INPUT_WIDTH);
    let treatment = atoms::text_input(
        ui,
        tr!("input.treatment"),
        &mut input.treatment,
        theme::LABEL_INPUT_WIDTH,
    );
    let row_width = theme::ROW_INPUT_WIDTH;
    let start = atoms::text_input(ui, tr!("input.start"), &mut input.start, row_width);
    let end = atoms::text_input(ui, tr!("input.end"), &mut input.end, row_width);
    let place = placing.is_some_and(|active| {
        let button = Button::new(tr!("input.place")).selected(active);
        ui.add(button).clicked()
    });
    ui.end_row();
    if place {
        Some(ApplicationChange::Place)
    } else {
        (name || treatment || start || end).then_some(ApplicationChange::Edited)
    }
}

/// What the user states about the measurement; all of it is optional.
pub fn labels(ui: &mut Ui, labels: &mut Labels) {
    let width = theme::LABEL_INPUT_WIDTH;
    ui.horizontal(|ui| {
        atoms::text_input(ui, tr!("input.animal"), &mut labels.animal, width);
        atoms::text_input(ui, tr!("input.slice"), &mut labels.slice, width);
    })
    .response
    .on_hover_text(tr!("input.labels_help"));
    ui.horizontal_wrapped(|ui| {
        let experiment_type = &mut labels.experiment_type;
        atoms::text_input(ui, tr!("input.group"), &mut labels.group, width);
        atoms::text_input(ui, tr!("input.sex"), &mut labels.sex, width);
        atoms::text_input(ui, tr!("input.experiment_type"), experiment_type, width);
    })
    .response
    .on_hover_text(tr!("input.statements_help"));
}

/// Limit below which a ROI does not react; returns the new one after a change.
pub fn response_limit(ui: &mut Ui, current: f64) -> Option<f64> {
    let mut limit = current;
    let value = DragValue::new(&mut limit)
        .range(0.0..=100.0)
        .speed(0.1)
        .max_decimals(1)
        .suffix(" %");
    ui.horizontal(|ui| {
        ui.label(tr!("input.response_limit"));
        ui.add(value)
            .on_hover_text(tr!("input.response_limit_help"));
    });
    (limit != current).then_some(limit)
}

/// Result of the focused ROI for one application with its correction; returns
/// the new correction after a click.
pub fn roi_result(
    ui: &mut Ui,
    application: &Application,
    result: &RoiResult,
) -> Option<Option<Correction>> {
    ui.horizontal(|ui| {
        ui.label(present::roi_result(application, result));
        let no_response = Some(Correction::NoResponse);
        if result.peak_row.is_some() && ui.small_button(tr!("correction.no_response")).clicked() {
            return Some(no_response);
        }
        let automatic =
            result.correction.is_some() && ui.small_button(tr!("correction.automatic")).clicked();
        automatic.then_some(None)
    })
    .inner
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

/// Why each excluded ROI was left out; returns the new reason after a change.
pub fn exclusion_reasons(
    ui: &mut Ui,
    loaded: &Loaded,
) -> Option<(RoiNumber, Option<ExclusionReason>)> {
    if loaded.excluded.is_empty() {
        return None;
    }
    let mut change = None;
    CollapsingHeader::new(tr!("exclusion.title", count = loaded.excluded.len()))
        .id_salt("exclusion")
        .default_open(true)
        .show(ui, |ui| {
            // All ROIs of a measurement may be left out.
            ScrollArea::vertical()
                .id_salt("exclusion_rows")
                .max_height(theme::REASONS_HEIGHT)
                .show(ui, |ui| {
                    Grid::new("exclusion_grid").show(ui, |ui| {
                        for roi in &loaded.excluded {
                            let current = loaded.details.reasons.get(roi);
                            ui.label(tr!("chart.roi", roi = roi.0));
                            if let Some(reason) = exclusion_reason(ui, *roi, current) {
                                change = Some((*roi, reason));
                            }
                            ui.end_row();
                        }
                    });
                });
        });
    change
}

fn exclusion_reason(
    ui: &mut Ui,
    roi: RoiNumber,
    current: Option<&ExclusionReason>,
) -> Option<Option<ExclusionReason>> {
    let mut selected = current.cloned();
    let own_text = match current {
        Some(ExclusionReason::Other(text)) => text.clone(),
        _ => String::new(),
    };
    ComboBox::from_id_salt(("reason", roi.0))
        .width(theme::REASON_WIDTH)
        .selected_text(present::exclusion_reason(current))
        .show_ui(ui, |ui| {
            let own_text = ExclusionReason::Other(own_text);
            let reasons = ExclusionReason::PRESETS.into_iter().chain([own_text]);
            for option in std::iter::once(None).chain(reasons.map(Some)) {
                let name = present::exclusion_reason(option.as_ref());
                ui.selectable_value(&mut selected, option, name);
            }
        });
    if let Some(ExclusionReason::Other(text)) = &mut selected {
        atoms::text_input(ui, String::new(), text, theme::REASON_WIDTH);
    }
    (selected.as_ref() != current).then_some(selected)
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

pub enum FigureChange {
    Settings(FigureSettings),
    /// Of the focused ROI, or of the mean.
    Save(Option<RoiNumber>),
}

/// Look of the image and buttons to save it.
pub fn figure(
    ui: &mut Ui,
    current: FigureSettings,
    focused: Option<RoiNumber>,
) -> Option<FigureChange> {
    let mut settings = current;
    let mut save = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(tr!("figure.title"));
        if ui
            .button(tr!("figure.mean"))
            .on_hover_text(tr!("figure.mean_help"))
            .clicked()
        {
            save = Some(FigureChange::Save(None));
        }
        let single = match focused {
            Some(roi) => tr!("chart.roi", roi = roi.0),
            None => tr!("figure.single"),
        };
        if ui
            .add_enabled(focused.is_some(), Button::new(single))
            .on_hover_text(tr!("figure.single_help"))
            .on_disabled_hover_text(tr!("figure.single_help"))
            .clicked()
        {
            save = Some(FigureChange::Save(focused));
        }
        ui.checkbox(&mut settings.axes, tr!("figure.axes"));
        ui.checkbox(&mut settings.scale_bar, tr!("figure.scale_bar"));
        ui.add_enabled_ui(settings.scale_bar, |ui| {
            let scale = &mut settings.scale;
            ui.add(
                DragValue::new(&mut scale.minutes)
                    .range(0.1..=120.0)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(" min"),
            );
            ui.add(
                DragValue::new(&mut scale.percent)
                    .range(1.0..=1000.0)
                    .speed(1.0)
                    .max_decimals(0)
                    .suffix(" %"),
            );
        });
    });
    save.or((settings != current).then_some(FigureChange::Settings(settings)))
}
