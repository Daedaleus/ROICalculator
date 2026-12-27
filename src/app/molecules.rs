//! Combinations of a few atoms with one task. They only show the state and
//! return what the user changed.

use eframe::egui::{
    Button, Checkbox, ComboBox, DragValue, FontId, FontSelection, Rect, RichText, Role, Sense,
    Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

use super::chart::Sparkline;
use super::state::Failure;
use super::{atoms, theme};
use crate::evaluation::{
    Application, ApplicationReport, Correction, ExclusionReason, Labels, RoiNumber, RoiResult,
};
use crate::i18n::{Language, Locale};
use crate::saved::ApplicationInput;
use crate::settings::{Appearance, FigureSettings};
use crate::{present, tr};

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

/// What the user states about the measurement; all of it is optional.
pub fn labels(ui: &mut Ui, current: &Labels) -> Option<Labels> {
    let mut labels = current.clone();
    let together = || tr!("input.labels_help");
    let statement = || tr!("input.statements_help");
    let fields = [
        (tr!("input.animal"), &mut labels.animal, together()),
        (tr!("input.slice"), &mut labels.slice, together()),
        (tr!("input.group"), &mut labels.group, statement()),
        (tr!("input.sex"), &mut labels.sex, statement()),
        (
            tr!("input.experiment_type"),
            &mut labels.experiment_type,
            statement(),
        ),
    ];
    let mut changed = false;
    ui.horizontal(|ui| {
        let count = fields.len() as f32;
        let gaps = (count - 1.0) * ui.spacing().item_spacing.x;
        let width = (ui.available_width() - gaps) / count;
        let width = width.min(theme::HEADER_FIELD_WIDTH);
        for (label, value, help) in fields {
            changed |= atoms::header_input(ui, label, value, help, width);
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
) -> Option<Option<ExclusionReason>> {
    let mut selected = current.cloned();
    let own_text = match current {
        Some(ExclusionReason::Other(text)) => text.clone(),
        _ => String::new(),
    };
    ui.label(tr!("exclusion.title"));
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
        atoms::text_input(ui, &tr!("exclusion.other"), text, theme::REASON_WIDTH);
    }
    (selected.as_ref() != current).then_some(selected)
}

/// Limit below which a ROI does not react; returns the new one after a change.
pub fn response_limit(ui: &mut Ui, current: f64) -> Option<f64> {
    let mut limit = current;
    let value = DragValue::new(&mut limit)
        .range(0.0..=100.0)
        .speed(0.1)
        .max_decimals(1)
        .suffix(" %");
    let label = ui.label(tr!("input.response_limit"));
    ui.add(value)
        .labelled_by(label.id)
        .on_hover_text(tr!("input.response_limit_help"));
    (limit != current).then_some(limit)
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
) -> Option<ApplicationChange> {
    let mut input = current.clone();
    let mut changed = false;
    ui.horizontal(|ui| {
        let width = ui.available_width() - ui.spacing().item_spacing.x;
        let (name, treatment) = (0.58 * width, 0.42 * width);
        let label = tr!("input.name");
        changed |= atoms::strong_input(ui, &label, &mut input.name, name);
        let label = tr!("input.treatment");
        changed |= atoms::text_input(ui, &label, &mut input.treatment, treatment);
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
    ui.label(details)
        .on_hover_text(present::roi_result(application, result));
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
