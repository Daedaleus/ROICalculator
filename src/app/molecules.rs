//! Combinations of a few atoms with one task. They only show the state and
//! return what the user changed.

use eframe::egui::{
    Button, Checkbox, ComboBox, DragValue, FontId, FontSelection, Margin, Popup,
    PopupCloseBehavior, Rect, RectAlign, Response, RichText, Role, Sense, Stroke, TextEdit, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};

use super::chart::Sparkline;
use super::state::Failure;
use super::update_check::UpdateStatus;
use super::{atoms, theme};
use crate::evaluation::{
    Application, ApplicationReport, Correction, ExclusionReason, Labels, Reference, Report,
    ResponseRule, RoiNumber, RoiResult,
};
use crate::i18n::{Language, Locale};
use crate::presets::{PresetField, Presets};
use crate::saved::ApplicationInput;
use crate::settings::{Appearance, FigureSettings};
use crate::{present, tr, update};

/// Buttons of which one is chosen; returns another one after a click.
fn segments<T: Copy + PartialEq>(
    ui: &mut Ui,
    title: String,
    options: impl IntoIterator<Item = T>,
    current: T,
    name: impl Fn(T) -> String,
) -> Option<T> {
    let mut chosen = None;
    ui.label(title);
    ui.horizontal(|ui| {
        for option in options {
            let button = Button::selectable(option == current, name(option));
            if ui.add(button).clicked() && option != current {
                chosen = Some(option);
            }
        }
    });
    chosen
}

pub fn language_choice(ui: &mut Ui, current: Language) -> Option<Language> {
    let options = std::iter::once(Language::System).chain(Locale::ALL.map(Language::Fixed));
    segments(
        ui,
        tr!("settings.language"),
        options,
        current,
        |language| match language {
            Language::System => tr!("settings.system"),
            Language::Fixed(locale) => locale.native_name().to_owned(),
        },
    )
}

pub fn appearance_choice(ui: &mut Ui, current: Appearance) -> Option<Appearance> {
    let title = tr!("settings.appearance");
    segments(
        ui,
        title,
        Appearance::ALL,
        current,
        |appearance| match appearance {
            Appearance::System => tr!("settings.system"),
            Appearance::Light => tr!("settings.light"),
            Appearance::Dark => tr!("settings.dark"),
        },
    )
}

/// Lines of a menu to choose, remember and forget own texts. Returns the
/// chosen one.
fn preset_lines(
    ui: &mut Ui,
    field: PresetField,
    current: &str,
    presets: &mut Presets,
) -> Option<String> {
    let mut chosen = None;
    let mut forgotten = None;
    for text in presets.of(field) {
        ui.horizontal(|ui| {
            let height = ui.spacing().interact_size.y;
            // Space for the button to forget it.
            let width = theme::MENU_WIDTH - 40.0;
            ui.allocate_ui(vec2(width, height), |ui| {
                let button = Button::selectable(text == current.trim(), text)
                    .min_size(vec2(width, height))
                    // Keeps the text on the left.
                    .right_text("")
                    .truncate();
                if ui.add(button).clicked() {
                    chosen = Some(text.clone());
                }
            });
            let forget = ui.button("×").on_hover_text(tr!("presets.forget"));
            if forget.clicked() {
                forgotten = Some(text.clone());
            }
        });
    }
    if let Some(text) = forgotten {
        presets.remove(field, &text);
    }
    if presets.can_add(field, current) {
        let remember = tr!("presets.remember", text = current.trim());
        if ui.add(Button::new(remember).truncate()).clicked() {
            presets.add(field, current);
        }
    } else if presets.of(field).is_empty() {
        atoms::weak_text(ui, tr!("presets.help"));
    }
    chosen
}

/// Menu with own texts of a field; returns whether another text was chosen.
fn preset_menu(
    button: &Response,
    field: PresetField,
    value: &mut String,
    presets: &mut Presets,
) -> bool {
    let menu = Popup::menu(button)
        .align(RectAlign::BOTTOM_END)
        .width(theme::MENU_WIDTH)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let chosen = menu.show(|ui| {
        let chosen = preset_lines(ui, field, value, presets);
        if chosen.is_some() {
            ui.close();
        }
        chosen
    });
    match chosen.and_then(|chosen| chosen.inner) {
        Some(text) if text != *value => {
            *value = text;
            true
        }
        _ => false,
    }
}

/// What the user states about the measurement; all of it is optional.
pub fn labels(ui: &mut Ui, current: &Labels, presets: &mut Presets) -> Option<Labels> {
    let mut labels = current.clone();
    let together = || tr!("input.labels_help");
    let statement = || tr!("input.statements_help");
    let fields = [
        (tr!("input.animal"), &mut labels.animal, together(), None),
        (tr!("input.slice"), &mut labels.slice, together(), None),
        (
            tr!("input.group"),
            &mut labels.group,
            statement(),
            Some(PresetField::Group),
        ),
        (
            tr!("input.sex"),
            &mut labels.sex,
            statement(),
            Some(PresetField::Sex),
        ),
        (
            tr!("input.experiment_type"),
            &mut labels.experiment_type,
            statement(),
            Some(PresetField::ExperimentType),
        ),
    ];
    let mut changed = false;
    ui.horizontal(|ui| {
        let count = fields.len() as f32;
        let gaps = (count - 1.0) * ui.spacing().item_spacing.x;
        let width = (ui.available_width() - gaps) / count;
        let width = width.min(theme::HEADER_FIELD_WIDTH);
        for (label, value, help, field) in fields {
            let (typed, menu) = atoms::header_input(ui, label, value, help, width, field.is_some());
            changed |= typed;
            if let (Some(menu), Some(field)) = (menu, field) {
                changed |= preset_menu(&menu, field, value, presets);
            }
        }
    });
    changed.then_some(labels)
}

/// Line of the list of ROIs.
pub struct RoiRow<'a> {
    pub number: RoiNumber,
    pub included: bool,
    pub focused: bool,
    pub sparkline: &'a Sparkline,
    pub note: String,
}

pub enum RoiRowEvent {
    Focus,
    /// Leave the ROI out or take it in again.
    Toggle,
}

pub fn roi_row(ui: &mut Ui, row: &RoiRow<'_>) -> Option<RoiRowEvent> {
    let colors = theme::palette(ui);
    let size = vec2(ui.available_width(), theme::ROI_ROW_HEIGHT);
    let (area, response) = ui.allocate_exact_size(size, Sense::click());
    let name = tr!("chart.roi", roi = row.number.0);
    response.widget_info(|| {
        let text = format!("{name}: {}", row.note);
        WidgetInfo::selected(Role::ListBoxOption, true, row.focused, text)
    });
    // Keeps the chosen one in sight, also when stepping from ROI to ROI.
    let last_id = ui.scope_id().with("focused");
    if row.focused && ui.data(|data| data.get_temp(last_id)) != Some(row.number.0) {
        ui.data_mut(|data| data.insert_temp(last_id, row.number.0));
        response.scroll_to_me(None);
    }

    let (ground, text) = if row.focused {
        (Some(colors.accent), colors.on_accent)
    } else if row.included {
        (None, colors.text)
    } else {
        (None, colors.weak_text)
    };
    let ground = ground.or(response.hovered().then_some(colors.hovered));
    if let Some(ground) = ground {
        ui.painter().rect_filled(area, theme::CORNER_RADIUS, ground);
    }

    let mut included = row.included;
    let box_area = Rect::from_min_size(area.min + vec2(8.0, 0.0), vec2(20.0, area.height()));
    let mut toggled = false;
    ui.scope_builder(UiBuilder::new().max_rect(box_area), |ui| {
        ui.centered_and_justified(|ui| {
            let include = tr!("input.include", roi = row.number.0);
            toggled = ui
                .add(Checkbox::without_text(&mut included))
                .on_hover_text(include)
                .changed();
        });
    });

    let mut number = theme::strong_body(row.number.0.to_string()).color(text);
    if !row.included {
        number = number.strikethrough();
    }
    let painter = ui.painter().clone();
    let middle = area.center().y;
    let number = eframe::egui::WidgetText::from(number).into_galley(
        ui,
        None,
        f32::INFINITY,
        FontSelection::Default,
    );
    let top = middle - number.size().y / 2.0;
    painter.galley(pos2(area.left() + 36.0, top), number, text);
    let line = if row.focused {
        colors.on_accent
    } else if row.included {
        colors.accent
    } else {
        colors.others
    };
    let curve = Rect::from_x_y_ranges(
        area.left() + 66.0..=area.right() - 84.0,
        area.top() + 4.0..=area.bottom() - 4.0,
    );
    row.sparkline.paint(&painter, curve, Stroke::new(1.5, line));
    painter.text(
        pos2(area.right() - 8.0, middle),
        eframe::egui::Align2::RIGHT_CENTER,
        &row.note,
        FontId::proportional(12.5),
        text,
    );

    if toggled {
        Some(RoiRowEvent::Toggle)
    } else {
        response.clicked().then_some(RoiRowEvent::Focus)
    }
}

/// Why a ROI was left out; returns the new reason after a change.
pub fn exclusion_reason(
    ui: &mut Ui,
    roi: RoiNumber,
    current: Option<&ExclusionReason>,
    presets: &mut Presets,
) -> Option<Option<ExclusionReason>> {
    let field = PresetField::ExclusionReason;
    let mut selected = current.cloned();
    let own_text = match current {
        Some(ExclusionReason::Other(text)) => text.clone(),
        _ => String::new(),
    };
    ui.label(tr!("exclusion.title"));
    ComboBox::from_id_salt(("reason", roi.0))
        .width(theme::REASON_WIDTH)
        .height(theme::MENU_HEIGHT)
        .truncate()
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .selected_text(present::exclusion_reason(current))
        .show_ui(ui, |ui| {
            ui.set_min_width(theme::MENU_WIDTH);
            let reasons = ExclusionReason::PRESETS.map(Some);
            for option in std::iter::once(None).chain(reasons) {
                let name = present::exclusion_reason(option.as_ref());
                if ui.selectable_value(&mut selected, option, name).clicked() {
                    ui.close();
                }
            }
            if let Some(text) = preset_lines(ui, field, &own_text, presets) {
                selected = Some(ExclusionReason::Other(text));
                ui.close();
            }
            if ui.button(tr!("exclusion.new")).clicked() {
                selected = Some(ExclusionReason::Other(String::new()));
                ui.close();
            }
        });
    if let Some(ExclusionReason::Other(text)) = &mut selected {
        // A remembered one needs no input, unless it is still being typed.
        let id = ui.make_persistent_id(("own reason", roi.0));
        let typing = ui.memory(|memory| memory.has_focus(id));
        let is_new = presets.can_add(field, text);
        if is_new || typing || text.trim().is_empty() {
            let input = TextEdit::singleline(text)
                .id(id)
                .hint_text(tr!("exclusion.other"))
                .margin(Margin::symmetric(8, 6))
                .desired_width(theme::REASON_WIDTH);
            ui.add(input);
            let remember = Button::new(tr!("presets.remember_short"));
            if ui
                .add_enabled(is_new, remember)
                .on_hover_text(tr!("presets.remember_help"))
                .clicked()
            {
                presets.add(field, text);
            }
        }
    }
    (selected.as_ref() != current).then_some(selected)
}

/// When a ROI does not react; returns the new rule after a change.
pub fn response_rule(ui: &mut Ui, current: ResponseRule) -> Option<ResponseRule> {
    let mut rule = current;
    let value = DragValue::new(&mut rule.limit)
        .range(0.0..=100.0)
        .speed(0.1)
        .max_decimals(1)
        .suffix(" %");
    let label = ui.label(tr!("input.response_limit"));
    ui.add(value)
        .labelled_by(label.id)
        .on_hover_text(tr!("input.response_limit_help"));
    let value = DragValue::new(&mut rule.noise_factor)
        .range(0.0..=50.0)
        .speed(0.1)
        .max_decimals(1)
        .suffix(" ×");
    let label = ui.label(tr!("input.noise_factor"));
    ui.add(value)
        .labelled_by(label.id)
        .on_hover_text(tr!("input.noise_factor_help"));
    ui.label(tr!("input.noise"));
    (rule != current).then_some(rule)
}

/// Which response the others are compared with; returns a new choice.
pub fn reference(ui: &mut Ui, report: &Report) -> Option<Reference> {
    let current = report.reference;
    let mut selected = current;
    ui.horizontal(|ui| {
        let label = ui.label(tr!("compared.reference"));
        let applications = report.applications.iter();
        let applications = applications.map(|a| Reference::Application(a.application.number));
        let choices = [Reference::First, Reference::Last, Reference::Largest];
        ComboBox::from_id_salt("reference")
            .selected_text(present::reference(current, report))
            .width(theme::REASON_WIDTH)
            .show_ui(ui, |ui| {
                for choice in choices.into_iter().chain(applications) {
                    let name = present::reference(choice, report);
                    ui.selectable_value(&mut selected, choice, name);
                }
            })
            .response
            .labelled_by(label.id);
    });
    (selected != current).then_some(selected)
}

pub enum ApplicationChange {
    Input(ApplicationInput),
    /// Rows should be set in the chart, or no longer.
    Place,
}

/// Name, treatment and rows of one application. `placing` tells whether its
/// rows are being set in the chart.
pub fn application_input(
    ui: &mut Ui,
    current: &ApplicationInput,
    placing: bool,
    presets: &mut Presets,
) -> Option<ApplicationChange> {
    let mut input = current.clone();
    let mut changed = false;
    ui.horizontal(|ui| {
        let width = ui.available_width() - ui.spacing().item_spacing.x;
        let (name, treatment) = (0.58 * width, 0.42 * width);
        let strong = FontId::new(theme::BODY_SIZE, theme::strong_family());
        let edit = TextEdit::singleline(&mut input.name).font(strong);
        let (field, menu) = atoms::input_with_menu(ui, &tr!("input.name"), edit, name);
        changed |= field.changed();
        changed |= preset_menu(&menu, PresetField::Application, &mut input.name, presets);
        let edit = TextEdit::singleline(&mut input.treatment);
        let label = tr!("input.treatment");
        let (field, menu) = atoms::input_with_menu(ui, &label, edit, treatment);
        changed |= field.changed();
        let value = &mut input.treatment;
        changed |= preset_menu(&menu, PresetField::Treatment, value, presets);
    });
    let mut place = false;
    ui.horizontal(|ui| {
        let width = theme::ROW_INPUT_WIDTH;
        atoms::weak_text(ui, tr!("input.rows"));
        changed |= atoms::text_input(ui, &tr!("input.start"), &mut input.start, width);
        atoms::weak_text(ui, tr!("input.to"));
        changed |= atoms::text_input(ui, &tr!("input.end"), &mut input.end, width);
        let button = Button::new(tr!("input.place")).selected(placing);
        place = ui
            .add(button)
            .on_hover_text(tr!("input.place_help"))
            .clicked();
    });
    if place {
        Some(ApplicationChange::Place)
    } else {
        changed.then_some(ApplicationChange::Input(input))
    }
}

/// Result of the focused ROI for one application; returns the new correction
/// after a click.
pub fn roi_result(
    ui: &mut Ui,
    application: &Application,
    result: &RoiResult,
) -> Option<Option<Correction>> {
    let colors = theme::palette(ui);
    let mut change = None;
    ui.horizontal(|ui| {
        let amplitude = tr!("chart.amplitude", amplitude = result.amplitude : {:.1});
        let text = theme::strong(amplitude, theme::TITLE_SIZE).color(colors.focused_text);
        ui.label(text)
            .on_hover_text(present::roi_result(application, result));
        if result.correction.is_some() {
            if ui.button(tr!("correction.automatic")).clicked() {
                change = Some(None);
            }
        } else if result.peak_row.is_some() && ui.button(tr!("correction.no_response")).clicked() {
            change = Some(Some(Correction::NoResponse));
        }
    });
    let details = RichText::new(present::roi_details(result)).color(colors.weak_text);
    ui.label(details).on_hover_text(format!(
        "{}\n{}",
        present::roi_result(application, result),
        present::threshold(result)
    ));
    // Also when empty, so that nothing below moves from ROI to ROI.
    atoms::weak_text(ui, present::roi_timing(result)).on_hover_text(tr!("results.timing_help"));
    change
}

/// Mean of all evaluated ROIs and how many of them react.
pub fn application_result(ui: &mut Ui, report: &ApplicationReport) {
    let (responding, rois) = (report.responding(), report.results.len());
    let share = responding as f32 / rois.max(1) as f32;
    let text = present::responding(report);
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 130.0).max(40.0);
        atoms::meter(ui, share, width);
        ui.small(text);
    });
    let accent = theme::palette(ui).accent;
    ui.label(theme::strong_body(present::mean_amplitude(report)).color(accent))
        .on_hover_text(present::application_result(report));
    atoms::weak_text(ui, present::mean_timing(report));
}

/// Why there is no result of an application; only a hint while nothing is
/// entered.
pub fn application_failure(ui: &mut Ui, input: &ApplicationInput, failure: &Failure) {
    if input.start.is_empty() && input.end.is_empty() {
        atoms::weak_text(ui, tr!("input.rows_missing"));
    } else {
        atoms::error_text(ui, failure.user_text());
    }
}

/// Look of the image; returns the new one after a change.
pub fn figure_settings(ui: &mut Ui, current: FigureSettings) -> Option<FigureSettings> {
    let mut settings = current;
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut settings.axes, tr!("figure.axes"));
        ui.checkbox(&mut settings.scale_bar, tr!("figure.scale_bar"));
        ui.add_enabled_ui(settings.scale_bar, |ui| {
            let scale = &mut settings.scale;
            ui.horizontal(|ui| {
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
    });
    (settings != current).then_some(settings)
}

/// Search for a newer version; returns whether it should start.
pub fn update(ui: &mut Ui, status: UpdateStatus) -> bool {
    let mut search = false;
    ui.horizontal_wrapped(|ui| {
        let button = Button::new(tr!("update.search"));
        search = ui
            .add_enabled(status != UpdateStatus::Searching, button)
            .on_hover_text(tr!("update.help"))
            .clicked();
        match status {
            UpdateStatus::Unknown => {}
            UpdateStatus::Searching => {
                ui.spinner();
            }
            UpdateStatus::UpToDate => {
                atoms::weak_text(ui, tr!("update.none"));
            }
            UpdateStatus::Available(version) => {
                let text = tr!("update.available", version = version);
                ui.hyperlink_to(text, update::RELEASE_PAGE);
            }
            UpdateStatus::Failed => atoms::error_text(ui, tr!("update.failed")),
        }
    });
    search
}
