//! Sections of the pages. They report what the user wants as [`Action`].

use std::path::PathBuf;

use eframe::egui::containers::menu::MenuButton;
use eframe::egui::{
    Button, Checkbox, Frame, Grid, Id, Margin, OpenUrl, Rect, RichText, ScrollArea, Ui, vec2,
};

use super::chart::{ChartEvent, Focused, View};
use super::dot_plot::{self, Axis, Dots, Line};
use super::molecules::{ApplicationChange, RoiRow, RoiRowEvent};
use super::preview::Preview;
use super::state::{Focus, Loaded, MAX_APPLICATIONS, State, Visible};
use super::update_check::UpdateStatus;
use super::{atoms, molecules, theme};
use crate::evaluation::{
    ApplicationNumber, Correction, ExclusionReason, Fingerprint, Labels, Reference, ResponseRule,
    RoiNumber, RowRange, Statistics,
};
use crate::i18n::Language;
use crate::overview::{self, Category, Comparison, Level, Measure, Selection};
use crate::presets::Presets;
use crate::saved::{ApplicationInput, SavedEvaluation, Source};
use crate::settings::{Appearance, FigureSettings, Settings};
use crate::{present, tr};

const GITHUB_LABEL: &str = "GitHub";
const TABLE_SPACING: [f32; 2] = [18.0, 8.0];

pub enum Action {
    SetLanguage(Language),
    SetAppearance(Appearance),
    SetRule(ResponseRule),
    SetReference(Reference),
    SearchUpdate,
    /// Asks for the file.
    ChooseFile,
    Open(PathBuf),
    /// Back to the start.
    Close,
    SetExporting(bool),
    /// Open or leave the page to compare all measurements.
    SetComparing(bool),
    /// Whether a measurement takes part.
    SetCompared(Fingerprint, bool),
    /// All measurements take part (`true`) or none.
    CompareAll(bool),
    /// Take a measurement out of the list of earlier evaluations.
    Forget(Fingerprint),
    Compare(Selection),
    SetLabels(Labels),
    /// Own texts were remembered or forgotten.
    SetPresets(Presets),
    ToggleRoi(RoiNumber),
    /// Take all ROIs in (`true`) or leave all out.
    IncludeAll(bool),
    /// Why a ROI was left out.
    SetReason(RoiNumber, Option<ExclusionReason>),
    Focus(Focus),
    Show(Visible),
    /// Of the focused ROI; `None` returns to the automatic peak.
    Correct(ApplicationNumber, Option<Correction>),
    SetInput(ApplicationNumber, ApplicationInput),
    SetApplicationCount(usize),
    SetRows(ApplicationNumber, RowRange),
    /// Set the rows in the chart next, or cancel this.
    ChoosePlacing(ApplicationNumber),
    /// `None` keeps the rows set while dragging.
    FinishPlacing(Option<RowRange>),
    StartOver,
    Undo,
    Redo,
    Export,
    /// Add the results to an earlier file.
    Append,
    SetFigure(FigureSettings),
    /// Image of the focused ROI (`true`) or of the mean.
    ShowSingle(bool),
    /// Save the image in the format with this file extension.
    SaveFigure(&'static str),
}

/// Language, colours and the search for a newer version.
pub fn settings(ui: &mut Ui, settings: &Settings, update: UpdateStatus) -> Option<Action> {
    let language = molecules::language_choice(ui, settings.language).map(Action::SetLanguage);
    let appearance =
        molecules::appearance_choice(ui, settings.appearance).map(Action::SetAppearance);
    ui.add_space(theme::SECTION_SPACING);
    let search = molecules::update(ui, update).then_some(Action::SearchUpdate);
    language.or(appearance).or(search)
}

/// The same as [`settings`] behind a button, on the dark header.
pub fn settings_menu(ui: &mut Ui, current: &Settings, update: UpdateStatus) -> Option<Action> {
    let colors = theme::palette(ui);
    let title = RichText::new(tr!("settings.title")).color(colors.header_text);
    let button = Button::new(title).fill(colors.header_field);
    let (_, content) = MenuButton::from_button(button).ui(ui, |ui| settings(ui, current, update));
    let action = content.and_then(|content| content.inner);
    let link = RichText::new(GITHUB_LABEL).color(colors.header_text);
    let link = ui.add(Button::new(link).fill(colors.header_field));
    if link.on_hover_text(tr!("app.project")).clicked() {
        let page = OpenUrl::new_tab(env!("CARGO_PKG_REPOSITORY"));
        ui.ctx().open_url(page);
    }
    action
}

/// Progress or error of the last job.
pub fn job_status(ui: &mut Ui, state: &State) {
    if state.is_busy() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(tr!("app.busy"));
        });
    }
    if let Some(failure) = state.failure() {
        atoms::error_text(ui, failure.user_text());
    }
}

/// Evaluations of earlier measurements.
pub fn recent(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut action = None;
    // The same in every row, also when a scroll bar appears.
    let width = ui.available_width() - 34.0;
    for (measurement, evaluation) in state.evaluations() {
        let Some(source) = &evaluation.source else {
            continue;
        };
        ui.horizontal(|ui| {
            if recent_row(ui, evaluation, source, width) {
                action = Some(Action::Open(source.file.clone()));
            }
            let forget = Button::new("×").frame_when_inactive(false);
            if ui
                .add(forget)
                .on_hover_text(tr!("overview.forget"))
                .clicked()
            {
                action = Some(Action::Forget(measurement));
            }
        });
    }
    action
}

fn recent_row(ui: &mut Ui, evaluation: &SavedEvaluation, source: &Source, width: f32) -> bool {
    let colors = theme::palette(ui);
    let name = source.file.file_name().unwrap_or_default();
    let used = source.rois.saturating_sub(evaluation.excluded.len());
    let (state, color) = if source.exported {
        (tr!("saved.exported"), colors.accent)
    } else {
        (tr!("saved.not_exported"), colors.focused_text)
    };
    let mut details = present::labels(&evaluation.labels);
    if !details.is_empty() {
        details.push_str(" · ");
    }
    details.push_str(&tr!("saved.rois", used = used, all = source.rois));
    let font = eframe::egui::TextStyle::Body.resolve(ui.style());
    let mut text = eframe::egui::text::LayoutJob::default();
    let mut add = |content: &str, font: eframe::egui::FontId, color| {
        let format = eframe::egui::TextFormat::simple(font, color);
        text.append(content, 0.0, format);
    };
    let strong = eframe::egui::FontId::new(theme::BODY_SIZE, theme::strong_family());
    add(&name.to_string_lossy(), strong, colors.text);
    add(&format!("\n{details} · "), font.clone(), colors.weak_text);
    add(&state, font, color);
    let button = Button::new(text)
        .wrap()
        .frame_when_inactive(false)
        .min_size([width, 0.0].into());
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(button)
            .on_hover_text(source.file.display().to_string())
            .clicked()
    })
    .inner
}

/// All ROIs with their signal and result, to choose from.
pub fn roi_list(ui: &mut Ui, state: &State, loaded: &Loaded) -> Option<Action> {
    let mut action = None;
    let all = loaded.measurement.rois.len();
    let used = all - loaded.excluded.len();
    ui.label(theme::strong_body(tr!(
        "input.rois",
        used = used,
        all = all
    )));
    ui.horizontal(|ui| {
        if ui.button(tr!("input.all_rois")).clicked() {
            action = Some(Action::IncludeAll(true));
        }
        if ui.button(tr!("input.no_rois")).clicked() {
            action = Some(Action::IncludeAll(false));
        }
    });
    let included = loaded.measurement.included(&loaded.excluded);
    let included: Vec<RoiNumber> = included.map(|roi| roi.number).collect();
    // Keeps the ROI in view when it was chosen with a key.
    let shown = Id::unique("roi in view");
    let moved = ui.data_mut(|data| {
        let before = data.get_temp(shown);
        data.insert_temp(shown, loaded.focused.0);
        before != Some(loaded.focused.0)
    });
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (roi, sparkline) in loaded.measurement.rois.iter().zip(&loaded.sparklines) {
            let row = RoiRow {
                number: roi.number,
                included: !loaded.excluded.contains(&roi.number),
                focused: loaded.focused == roi.number,
                sparkline,
                note: present::roi_note(roi.number, state.results().iter().flatten(), &included),
            };
            let top = ui.cursor().min;
            let event = molecules::roi_row(ui, &row);
            if row.focused && moved {
                let size = vec2(ui.available_width(), ui.cursor().top() - top.y);
                ui.scroll_to_rect(Rect::from_min_size(top, size), None);
            }
            match event {
                Some(RoiRowEvent::Toggle) => action = Some(Action::ToggleRoi(roi.number)),
                Some(RoiRowEvent::Focus) => {
                    action = Some(Action::Focus(Focus::Roi(roi.number)));
                }
                None => {}
            }
        }
    });
    action
}

/// Name of the focused ROI, steps to the next one, and whether it is used.
pub fn roi_header(
    ui: &mut Ui,
    state: &State,
    loaded: &Loaded,
    presets: &mut Presets,
) -> Option<Action> {
    let mut action = None;
    let roi = loaded.focused;
    ui.horizontal_wrapped(|ui| {
        let name = tr!("chart.roi", roi = roi.0);
        ui.label(theme::strong(name, theme::TITLE_SIZE));
        let steps = [
            ("←", tr!("chart.previous"), Focus::Previous),
            ("→", tr!("chart.next"), Focus::Next),
        ];
        for (text, help, focus) in steps {
            if ui.button(text).on_hover_text(help).clicked() {
                action = Some(Action::Focus(focus));
            }
        }
        if loaded.excluded.contains(&roi) {
            let current = loaded.details.reasons.get(&roi);
            if let Some(reason) = molecules::exclusion_reason(ui, roi, current, presets) {
                action = Some(Action::SetReason(roi, reason));
            }
            let button = atoms::primary_button(ui, tr!("input.use_again"));
            if ui.add(button).clicked() {
                action = Some(Action::ToggleRoi(roi));
            }
        } else if ui
            .button(tr!("input.leave_out"))
            .on_hover_text(tr!("input.leave_out_key"))
            .clicked()
        {
            action = Some(Action::ToggleRoi(roi));
        }
        let undo = ui.add_enabled(state.can_undo(), Button::new(tr!("history.undo")));
        if undo.on_hover_text(tr!("history.undo_help")).clicked() {
            action = Some(Action::Undo);
        }
        ui.add_space(theme::SECTION_SPACING);
        let mut visible = state.visible;
        ui.checkbox(&mut visible.others, tr!("chart.others"));
        ui.checkbox(&mut visible.mean, tr!("chart.mean"));
        if visible != state.visible {
            action = Some(Action::Show(visible));
        }
    });
    action
}

/// Signal over time.
pub fn signal(ui: &mut Ui, state: &State, loaded: &Loaded, height: f32) -> Option<Action> {
    let results = state.focused_results();
    let focused = loaded.focused_roi().map(|roi| Focused {
        roi,
        results: results.iter().map(|(_, result)| result).collect(),
        rows: results.iter().map(|(a, _)| a.rows).collect(),
    });
    let applications: Vec<_> = state.valid_rows().collect();
    let inputs = applications.iter().map(|(number, _)| {
        let input = &state.inputs()[number.0 - 1];
        present::input_name(*number, input)
    });
    let names: Vec<String> = inputs.collect();
    let view = View {
        applications: &applications,
        names: &names,
        last_row: loaded.measurement.last_row(),
        times: &loaded.measurement.times,
        focused,
        placing: state.placing(),
        visible: state.visible,
        height,
    };
    let event = loaded.chart.show(ui, &view);
    match state.placing() {
        Some(application) => {
            let input = &state.inputs()[application.0 - 1];
            let name = present::input_name(application, input);
            let accent = theme::palette(ui).accent;
            let text = tr!("chart.placing", application = name);
            ui.label(theme::strong_body(text).color(accent));
        }
        None => {
            atoms::weak_text(ui, tr!("chart.help")).on_hover_text(tr!("chart.help_view"));
        }
    }
    event.map(|event| match event {
        ChartEvent::Rows(application, rows) => Action::SetRows(application, rows),
        ChartEvent::Placed(rows) => Action::FinishPlacing(Some(rows)),
        ChartEvent::PlacingEnded => Action::FinishPlacing(None),
        ChartEvent::Peak(application, row) => {
            Action::Correct(application, Some(Correction::Peak(row)))
        }
    })
}

/// Inputs and results of every application side by side.
pub fn applications(ui: &mut Ui, state: &State, presets: &mut Presets) -> Option<Action> {
    let mut action = None;
    let focused = state.focused_results();
    let spacing = 2.0 * theme::SECTION_SPACING;
    let columns = ((ui.available_width() + spacing) / (theme::CARD_WIDTH + spacing)) as usize;
    let columns = columns.clamp(1, state.inputs().len().max(1));
    let cards: Vec<_> = (1..)
        .map(ApplicationNumber)
        .zip(state.inputs().iter().zip(state.results()))
        .collect();
    for line in cards.chunks(columns) {
        ui.scope(|ui| {
            let normal = ui.spacing().item_spacing.x;
            ui.spacing_mut().item_spacing.x = spacing;
            ui.columns(columns, |uis| {
                for (ui, (number, (input, result))) in uis.iter_mut().zip(line) {
                    ui.spacing_mut().item_spacing.x = normal;
                    ui.push_id(number.0, |ui| {
                        let placing = state.placing() == Some(*number);
                        match molecules::application_input(ui, input, placing, presets) {
                            Some(ApplicationChange::Input(input)) => {
                                action = Some(Action::SetInput(*number, input));
                            }
                            Some(ApplicationChange::Place) => {
                                action = Some(Action::ChoosePlacing(*number));
                            }
                            None => {}
                        }
                        let own = focused.iter().find(|(a, _)| a.number == *number);
                        if let Some((application, own)) = own
                            && let Some(new) = molecules::roi_result(ui, application, own)
                        {
                            action = Some(Action::Correct(*number, new));
                        }
                        match result {
                            Ok(report) => molecules::application_result(ui, report),
                            Err(failure) => molecules::application_failure(ui, input, failure),
                        }
                    });
                }
            });
        });
        ui.add_space(theme::SECTION_SPACING);
    }
    action
}

/// Number of applications and the rule for a response.
pub fn evaluation_settings(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut action = None;
    let count = state.inputs().len();
    ui.horizontal_wrapped(|ui| {
        let add = Button::new(tr!("input.add_application"));
        if ui.add_enabled(count < MAX_APPLICATIONS, add).clicked() {
            action = Some(Action::SetApplicationCount(count + 1));
        }
        let remove = Button::new(tr!("input.remove_application"));
        if ui.add_enabled(count > 1, remove).clicked() {
            action = Some(Action::SetApplicationCount(count - 1));
        }
        ui.add_space(theme::SECTION_SPACING);
        if let Some(rule) = molecules::response_rule(ui, state.rule()) {
            action = Some(Action::SetRule(rule));
        }
    });
    action
}

/// Overview of the results and buttons to save them as tables.
pub fn tables(ui: &mut Ui, state: &State, loaded: &Loaded) -> Option<Action> {
    let report = state.report()?;
    let mut action = None;
    ui.heading(tr!("results.tables"));
    atoms::weak_text(ui, tr!("results.export_help"));
    let size = [ui.available_width(), 38.0];
    let export = atoms::primary_button(ui, tr!("results.export"));
    if ui.add_sized(size, export).clicked() {
        action = Some(Action::Export);
    }
    let append = Button::new(tr!("results.append"));
    if ui
        .add_sized(size, append)
        .on_hover_text(tr!("results.append_help"))
        .clicked()
    {
        action = Some(Action::Append);
    }
    job_status(ui, state);
    for file in state.exported() {
        let accent = theme::palette(ui).accent;
        let text = tr!("results.exported", file = file.display());
        ui.label(RichText::new(text).color(accent));
    }
    ui.add_space(theme::SECTION_SPACING);

    ui.heading(tr!("results.title"));
    let highest = report.applications.iter().map(|a| a.mean_amplitude);
    let highest = highest.fold(1.0, f64::max);
    for application in &report.applications {
        ui.label(theme::strong_body(present::application_title(
            &application.application,
        )));
        let width = ui.available_width();
        atoms::meter(ui, (application.mean_amplitude / highest) as f32, width);
        ui.label(present::mean_amplitude(application))
            .on_hover_text(present::application_result(application));
        atoms::weak_text(ui, present::responding(application));
        ui.add_space(4.0);
    }
    ui.label(present::summary(report));
    for roi in &report.excluded {
        let reason = present::exclusion_reason(loaded.details.reasons.get(roi));
        let text = tr!("exclusion.of_roi", roi = roi.0, reason = reason);
        atoms::weak_text(ui, text);
    }
    action
}

/// Image for papers and talks as it will be saved.
pub fn figure(
    ui: &mut Ui,
    loaded: &Loaded,
    settings: FigureSettings,
    preview: &Preview,
) -> Option<Action> {
    let mut action = None;
    ui.heading(tr!("figure.title"));
    ui.horizontal_wrapped(|ui| {
        let roi = tr!("chart.roi", roi = loaded.focused.0);
        let options = [
            (true, roi, tr!("figure.single_help")),
            (false, tr!("figure.mean"), tr!("figure.mean_help")),
        ];
        for (single, name, help) in options {
            let button = Button::selectable(preview.single == single, name);
            if ui.add(button).on_hover_text(help).clicked() {
                action = Some(Action::ShowSingle(single));
            }
        }
        ui.add_space(theme::SECTION_SPACING);
        if let Some(settings) = molecules::figure_settings(ui, settings) {
            action = Some(Action::SetFigure(settings));
        }
    });
    preview.show(ui);
    ui.horizontal(|ui| {
        let png = atoms::primary_button(ui, tr!("figure.save_png"));
        if ui.add_enabled(preview.is_drawn(), png).clicked() {
            action = Some(Action::SaveFigure(crate::figure::PNG_EXTENSION));
        }
        let svg = Button::new(tr!("figure.save_svg"));
        if ui.add_enabled(preview.is_drawn(), svg).clicked() {
            action = Some(Action::SaveFigure(crate::figure::SVG_EXTENSION));
        }
    });
    atoms::weak_text(ui, tr!("figure.base_help"));
    action
}

/// Measurements that can be compared, to choose from.
pub fn compared_measurements(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut action = None;
    ui.label(theme::strong_body(tr!("overview.measurements")));
    ui.horizontal(|ui| {
        if ui.button(tr!("input.all_rois")).clicked() {
            action = Some(Action::CompareAll(true));
        }
        if ui.button(tr!("input.no_rois")).clicked() {
            action = Some(Action::CompareAll(false));
        }
    });
    ui.add_space(4.0);
    // The same in every row, also when a scroll bar appears.
    let height = ui.spacing().interact_size.y;
    let name_width = ui.available_width() - 72.0;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (measurement, evaluation) in state.evaluations() {
            let Some(source) = &evaluation.source else {
                continue;
            };
            let name = source.file.file_stem().unwrap_or_default();
            let name = name.to_string_lossy();
            let usable = evaluation.results.is_some();
            let mut compared = usable && !evaluation.not_compared;
            ui.horizontal(|ui| {
                let label = format!("{name}");
                let choice = ui.add_enabled(usable, Checkbox::without_text(&mut compared));
                let choice = choice.on_hover_text(tr!("overview.take_part"));
                if choice.changed() {
                    action = Some(Action::SetCompared(measurement, compared));
                }
                ui.allocate_ui(vec2(name_width, height), |ui| {
                    let open = Button::new(&label)
                        .min_size(vec2(name_width, height))
                        .right_text("")
                        .truncate()
                        .frame_when_inactive(false);
                    if ui
                        .add(open)
                        .on_hover_text(source.file.display().to_string())
                        .clicked()
                    {
                        action = Some(Action::Open(source.file.clone()));
                    }
                });
                let forget = Button::new("×").frame_when_inactive(false);
                if ui
                    .add(forget)
                    .on_hover_text(tr!("overview.forget"))
                    .clicked()
                {
                    action = Some(Action::Forget(measurement));
                }
            });
            let details = if usable {
                present::labels(&evaluation.labels)
            } else {
                tr!("overview.open_once")
            };
            if !details.is_empty() {
                // Below the name, not below the box.
                let margin = Margin {
                    left: 50,
                    bottom: 8,
                    ..Margin::ZERO
                };
                let details = |ui: &mut Ui| atoms::weak_text(ui, details);
                Frame::new().inner_margin(margin).show(ui, details);
            }
        }
    });
    action
}

/// What to compare, and the applications in all groups.
pub fn comparisons(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut selection = state.selection;
    ui.horizontal_wrapped(|ui| {
        for measure in Measure::ALL {
            let name = present::measure(measure);
            ui.selectable_value(&mut selection.measure, measure, name);
        }
        ui.add_space(theme::SECTION_SPACING);
        ui.label(tr!("overview.by"));
        for category in Category::ALL {
            let name = present::category(category);
            ui.selectable_value(&mut selection.category, category, name);
        }
        ui.add_space(theme::SECTION_SPACING);
        ui.label(tr!("overview.level"));
        for level in Level::ALL {
            ui.selectable_value(&mut selection.level, level, present::level(level));
        }
    });
    let evaluations = || state.evaluations().map(|(_, evaluation)| evaluation);
    let comparisons = overview::compare(evaluations(), state.selection);
    if comparisons.is_empty() {
        atoms::weak_text(ui, tr!("overview.none"));
    } else {
        let help = match state.selection.measure {
            Measure::Amplitude => tr!("overview.help"),
            Measure::OfFirst => tr!("overview.of_first_help"),
        };
        atoms::weak_text(ui, help);
    }
    if let Some((low, high)) = overview::different_limits(evaluations()) {
        let text = tr!("overview.different_limits", low = low, high = high);
        atoms::error_text(ui, text);
    }
    if overview::different_noise_factors(evaluations()) {
        atoms::error_text(ui, tr!("overview.different_noise_factors"));
    }
    // The same axis everywhere, so that the applications can be compared, too.
    let groups = comparisons.iter().flat_map(|comparison| &comparison.groups);
    let values = groups.flat_map(|group| group.values.iter().flatten());
    let axis = Axis::of(values.map(|value| value.amplitude));
    for comparison in &comparisons {
        ui.separator();
        self::comparison(ui, comparison, axis);
    }
    (selection != state.selection).then_some(Action::Compare(selection))
}

fn comparison(ui: &mut Ui, comparison: &Comparison, axis: Axis) {
    ui.heading(present::comparison_title(comparison));
    let dots = comparison.groups.iter().map(|group| Dots {
        name: present::group_name(group),
        values: group
            .values
            .iter()
            .flatten()
            .map(|value| {
                let text = tr!("chart.amplitude", amplitude = value.amplitude : {:.1});
                (value.amplitude, format!("{}: {text}", value.source))
            })
            .collect(),
    });
    let dots: Vec<Dots> = dots.collect();
    ScrollArea::horizontal()
        .id_salt((
            "plot",
            comparison.number,
            &comparison.name,
            &comparison.treatment,
        ))
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                dot_plot::show(ui, &dots, axis);
                ui.add_space(theme::SECTION_SPACING);
                comparison_table(ui, comparison);
            });
        });
}

fn statistics_headings(ui: &mut Ui, further: Option<String>) {
    let headings = [
        String::new(),
        "n".to_owned(),
        tr!("overview.mean"),
        "SEM".to_owned(),
        "SD".to_owned(),
    ];
    for heading in headings.into_iter().chain(further) {
        atoms::weak_text(ui, heading);
    }
    ui.end_row();
}

fn percent(value: Option<f64>) -> String {
    value.map_or_else(
        || "–".to_owned(),
        |value| tr!("chart.amplitude", amplitude = value : {:.1}),
    )
}

/// Everything about the values except their name.
fn statistics_cells(ui: &mut Ui, statistics: &Statistics) {
    ui.label(statistics.count.to_string());
    ui.label(theme::strong_body(percent(Some(statistics.mean))));
    ui.label(percent(statistics.error()));
    ui.label(percent(statistics.deviation));
}

fn comparison_table(ui: &mut Ui, comparison: &Comparison) {
    let id = (
        "table",
        comparison.number,
        &comparison.name,
        &comparison.treatment,
    );
    Grid::new(id).spacing(TABLE_SPACING).show(ui, |ui| {
        statistics_headings(ui, Some(tr!("overview.responding")));
        for group in &comparison.groups {
            let measurements = tr!("overview.count", count = group.measurements);
            ui.label(theme::strong_body(present::group_name(group)))
                .on_hover_text(measurements);
            if let Some(statistics) = group.statistics() {
                statistics_cells(ui, &statistics);
                ui.label(percent(group.responding()));
            } else {
                atoms::weak_text(ui, "–".to_owned());
                if group.values.is_none() {
                    atoms::weak_text(ui, tr!("overview.animal_missing"));
                }
            }
            ui.end_row();
        }
    });
}

/// Every cell in percent of its reference, if there is more than one
/// application.
pub fn compared(ui: &mut Ui, state: &State, loaded: &Loaded) -> Option<Action> {
    let report = state
        .report()
        .filter(|report| report.applications.len() > 1)?;
    let applications = report.applications.iter();
    let values: Vec<_> = applications
        .map(|a| report.percent_of_reference(a))
        .collect();
    let lines = report.rois.iter().enumerate().filter_map(|(index, roi)| {
        let values = values.iter().map(|values| values[index]);
        Some(Line {
            name: tr!("chart.roi", roi = roi.0),
            values: values.collect::<Option<_>>()?,
            focused: *roi == loaded.focused,
        })
    });
    let lines: Vec<Line> = lines.collect();
    ui.separator();
    ui.heading(tr!("compared.title"));
    let reference = molecules::reference(ui, report);
    let action = reference.map(Action::SetReference);
    atoms::weak_text(ui, tr!("compared.help"));
    let (used, all) = (lines.len(), report.rois.len());
    if used < all {
        let missing = all - used;
        let text = tr!("compared.missing", missing = missing, all = all);
        atoms::weak_text(ui, text);
    }
    if lines.is_empty() {
        return action;
    }
    let names = report.applications.iter();
    let names = names.map(|a| present::application_title(&a.application));
    let names: Vec<String> = names.collect();
    let axis = Axis::of(lines.iter().flat_map(|line| line.values.iter().copied()));
    ScrollArea::horizontal().id_salt("compared").show(ui, |ui| {
        ui.horizontal_top(|ui| {
            dot_plot::show_lines(ui, &names, &lines, axis);
            ui.add_space(theme::SECTION_SPACING);
            Grid::new("compared").spacing(TABLE_SPACING).show(ui, |ui| {
                statistics_headings(ui, None);
                // The reference is 100 % for every cell.
                let reference = report.reference.index(names.len());
                for (index, (name, values)) in names.iter().zip(&values).enumerate() {
                    if reference == Some(index) {
                        continue;
                    }
                    let values: Vec<f64> = values.iter().flatten().copied().collect();
                    if let Some(statistics) = Statistics::of(&values) {
                        ui.label(theme::strong_body(name));
                        statistics_cells(ui, &statistics);
                        ui.end_row();
                    }
                }
            });
        });
    });
    action
}
