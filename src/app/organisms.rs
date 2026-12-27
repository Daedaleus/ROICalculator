//! Sections of the page. They report what the user wants as [`Action`].

use eframe::egui::{Button, Grid, Slider, Ui};

use super::chart::{ChartEvent, Focused};
use super::molecules::{ApplicationChange, FigureChange, RoiChange};
use super::state::{Focus, Loaded, MAX_APPLICATIONS, State};
use super::{atoms, molecules};
use crate::evaluation::{ApplicationNumber, Correction, ExclusionReason, RoiNumber, RowRange};
use crate::i18n::Language;
use crate::settings::FigureSettings;
use crate::{present, tr};

const GITHUB_LABEL: &str = "GitHub";

pub enum Action {
    SetLanguage(Language),
    SetResponseLimit(f64),
    LoadFile,
    Reset,
    ChangeRois(RoiChange),
    /// Why a ROI was left out.
    SetReason(RoiNumber, Option<ExclusionReason>),
    Focus(Focus),
    /// Of the focused ROI; `None` returns to the automatic peak.
    Correct(ApplicationNumber, Option<Correction>),
    SetRows(ApplicationNumber, RowRange),
    /// Set the rows in the chart next, or cancel this.
    ChoosePlacing(ApplicationNumber),
    /// `None` keeps the rows set while dragging.
    FinishPlacing(Option<RowRange>),
    StartOver,
    Evaluate,
    Export,
    /// Add the results to an earlier file.
    Append,
    SetFigure(FigureSettings),
    /// Save an image of one ROI, or of the mean.
    SaveFigure(Option<RoiNumber>),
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

/// File, ROIs and applications.
pub fn form(ui: &mut Ui, state: &mut State, response_limit: f64) -> Option<Action> {
    let mut action = None;
    match state.loaded() {
        Some(loaded) => ui.label(loaded.file.display().to_string()),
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
    if let Some(labels) = state.labels_mut() {
        molecules::labels(ui, labels);
    }
    if let Some(loaded) = state.loaded() {
        if loaded.restored {
            ui.horizontal(|ui| {
                ui.label(tr!("saved.restored"));
                if ui.small_button(tr!("saved.discard")).clicked() {
                    action = Some(Action::StartOver);
                }
            });
        }
        atoms::section_separator(ui);
        action = signal(ui, state, loaded).or(action);
    }
    atoms::section_separator(ui);

    let mut count = state.inputs().len();
    let slider = Slider::new(&mut count, 1..=MAX_APPLICATIONS).text(tr!("input.application_count"));
    if ui.add(slider).changed() {
        state.set_application_count(count);
    }
    let has_chart = state.loaded().is_some();
    let current = state.placing();
    let mut edited = false;
    Grid::new("applications").show(ui, |ui| {
        for (input, number) in state.inputs_mut().iter_mut().zip(1..) {
            let number = ApplicationNumber(number);
            let placing = has_chart.then_some(current == Some(number));
            match molecules::application(ui, number, input, placing) {
                Some(ApplicationChange::Edited) => edited = true,
                Some(ApplicationChange::Place) => action = Some(Action::ChoosePlacing(number)),
                None => {}
            }
        }
    });
    if edited {
        state.discard_results();
    }
    atoms::section_separator(ui);

    if let Some(limit) = molecules::response_limit(ui, response_limit) {
        action = Some(Action::SetResponseLimit(limit));
    }
    let evaluate = Button::new(tr!("input.evaluate"));
    if ui.add_enabled(state.loaded().is_some(), evaluate).clicked() {
        action = Some(Action::Evaluate);
    }
    action
}

/// Choice of the ROIs and their signal over time.
fn signal(ui: &mut Ui, state: &State, loaded: &Loaded) -> Option<Action> {
    let change = molecules::roi_choice(ui, loaded).map(Action::ChangeRois);
    let reason = molecules::exclusion_reasons(ui, loaded)
        .map(|(roi, reason)| Action::SetReason(roi, reason));
    let focus = molecules::focus_choice(ui, loaded).map(Action::Focus);
    let results = state.focused_results();
    let focused = loaded.focused_roi().map(|roi| Focused {
        roi,
        results: results.iter().map(|(_, result)| result).collect(),
    });
    let applications: Vec<_> = state.valid_rows().collect();
    let last_row = loaded.measurement.last_row();
    let chart = loaded
        .chart
        .show(
            ui,
            &applications,
            last_row,
            focused.as_ref(),
            state.placing(),
        )
        .map(|event| match event {
            ChartEvent::Rows(application, rows) => Action::SetRows(application, rows),
            ChartEvent::Placed(rows) => Action::FinishPlacing(Some(rows)),
            ChartEvent::PlacingEnded => Action::FinishPlacing(None),
            ChartEvent::Peak(application, row) => {
                Action::Correct(application, Some(Correction::Peak(row)))
            }
        });
    let mut correction = None;
    for (application, result) in &results {
        if let Some(new) = molecules::roi_result(ui, application, result) {
            correction = Some(Action::Correct(application.number, new));
        }
    }
    match state.placing() {
        Some(application) => ui.strong(tr!("chart.placing", application = application.0)),
        None => ui.small(tr!("chart.help")),
    };
    change.or(reason).or(focus).or(chart).or(correction)
}

/// Progress, error or results of the last job.
pub fn results(ui: &mut Ui, state: &State, figure: FigureSettings) -> Option<Action> {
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
    let action = ui
        .horizontal(|ui| {
            let export = ui
                .button(tr!("results.export"))
                .on_hover_text(tr!("results.export_help"))
                .clicked();
            let append = ui
                .button(tr!("results.append"))
                .on_hover_text(tr!("results.append_help"))
                .clicked();
            if append {
                Some(Action::Append)
            } else {
                export.then_some(Action::Export)
            }
        })
        .inner;
    let focused = state.loaded().and_then(|loaded| loaded.focused);
    let figure = molecules::figure(ui, figure, focused).map(|change| match change {
        FigureChange::Settings(settings) => Action::SetFigure(settings),
        FigureChange::Save(roi) => Action::SaveFigure(roi),
    });
    for file in state.exported() {
        ui.label(tr!("results.exported", file = file.display()));
    }
    action.or(figure)
}
