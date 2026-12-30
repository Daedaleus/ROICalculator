//! The three pages: open a measurement, review its ROIs, save the results.

use eframe::egui::{
    self, Align, Button, CentralPanel, Color32, Frame, Key, Label, Layout, Margin, Modifiers,
    Panel, Popup, RichText, ScrollArea, Ui,
};

use super::organisms::{self, Action};
use super::preview::Preview;
use super::state::{Focus, Loaded, Page, State};
use super::update_check::UpdateStatus;
use super::{atoms, molecules, theme};
use crate::settings::Settings;
use crate::tr;

pub fn show(
    ui: &mut Ui,
    state: &State,
    settings: &Settings,
    preview: &Preview,
    update: UpdateStatus,
) -> Option<Action> {
    // While a job runs, its inputs must not change.
    if state.is_busy() {
        ui.disable();
    }
    let action = match (state.page(), state.loaded()) {
        (Page::Review, Some(loaded)) => review(ui, state, loaded, settings, update),
        (Page::Export, Some(loaded)) => export(ui, state, loaded, settings, preview, update),
        (Page::Overview, _) => overview(ui, state, settings, update),
        _ => start(ui, state, settings, update),
    };
    if ui.input(|input| !input.raw.hovered_files.is_empty()) {
        drop_hint(ui);
    }
    action
}

/// Covers the page while a file is held over it.
fn drop_hint(ui: &Ui) {
    let colors = theme::palette(ui);
    let area = ui.ctx().content_rect();
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop"));
    let painter = ui.ctx().layer_painter(layer);
    painter.rect_filled(area, 0.0, colors.header.gamma_multiply(0.92));
    painter.text(
        area.center(),
        egui::Align2::CENTER_CENTER,
        tr!("file.drop_now"),
        egui::FontId::new(theme::DISPLAY_SIZE, theme::strong_family()),
        colors.header_text,
    );
}

fn panel_frame(fill: Color32) -> Frame {
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::same(theme::PAGE_MARGIN))
}

fn header_frame(fill: Color32) -> Frame {
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(theme::PAGE_MARGIN, 12))
}

fn start(ui: &mut Ui, state: &State, settings: &Settings, update: UpdateStatus) -> Option<Action> {
    let colors = theme::palette(ui);
    let mut action = None;
    Panel::right("recent")
        .exact_size(theme::START_LIST_WIDTH.min(0.48 * ui.available_width()))
        .resizable(false)
        .show_separator_line(false)
        .frame(panel_frame(colors.page))
        .show(ui, |ui| {
            Panel::bottom("settings")
                .resizable(false)
                .show_separator_line(false)
                .frame(Frame::NONE)
                .show(ui, |ui| {
                    ui.add_space(theme::SECTION_SPACING);
                    action = organisms::settings(ui, settings, update);
                    ui.add_space(theme::SECTION_SPACING);
                    ui.hyperlink_to(tr!("app.project"), env!("CARGO_PKG_REPOSITORY"));
                });
            CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
                ui.heading(tr!("saved.title"));
                if state.recent().next().is_none() {
                    atoms::weak_text(ui, tr!("saved.none"));
                    return;
                }
                atoms::weak_text(ui, tr!("saved.help"));
                if ui.button(tr!("overview.open")).clicked() {
                    action = Some(Action::SetComparing(true));
                }
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    action = organisms::recent(ui, state).or(action.take());
                });
            });
        });
    CentralPanel::default()
        .frame(panel_frame(colors.header).inner_margin(Margin::same(44)))
        .show(ui, |ui| {
            let title = concat!("ROI Calculator ", env!("CARGO_PKG_VERSION"));
            ui.label(RichText::new(title).color(colors.header_weak_text));
            ui.add_space(0.22 * ui.available_height());
            let title = theme::strong(tr!("file.drop"), theme::DISPLAY_SIZE);
            ui.label(title.color(colors.header_text));
            ui.add_space(theme::SECTION_SPACING);
            let text = theme::strong(tr!("file.choose"), 16.0).color(theme::LIGHT.header);
            let button = Button::new(text).fill(colors.header_text);
            if ui.add_sized([160.0, 42.0], button).clicked() {
                action = Some(Action::ChooseFile);
            }
            let formats = RichText::new(tr!("file.formats"));
            ui.label(formats.color(colors.header_weak_text));
            ui.add_space(theme::SECTION_SPACING);
            let layout = RichText::new(tr!("file.layout"));
            ui.label(layout.color(colors.header_weak_text));
            ui.add_space(theme::SECTION_SPACING);
            if state.is_busy() || state.failure().is_some() {
                Frame::new()
                    .fill(colors.page)
                    .corner_radius(theme::CORNER_RADIUS)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| organisms::job_status(ui, state));
            }
        });
    action
}

/// Button to the page before.
fn back(ui: &mut Ui, text: String) -> bool {
    let colors = theme::palette(ui);
    let text = RichText::new(format!("← {text}")).color(colors.header_text);
    ui.add(Button::new(text).fill(colors.header_field))
        .clicked()
}

/// Shortened if the line has no space for all of it.
fn file_name(ui: &mut Ui, loaded: &Loaded) {
    let name = loaded.file.file_name().unwrap_or_default();
    let name = theme::strong(name.to_string_lossy(), 18.0);
    let name = Label::new(name.color(theme::palette(ui).header_text)).truncate();
    ui.add(name)
        .on_hover_text(loaded.file.display().to_string());
}

/// Keys to go through the ROIs without the mouse. Fields and menus keep theirs.
fn shortcut(ui: &Ui, loaded: &Loaded) -> Option<Action> {
    let ctx = ui.ctx();
    let in_use = ctx.memory(|memory| memory.focused().is_some());
    if in_use || !ui.is_enabled() || Popup::is_any_open(ctx) {
        return None;
    }
    let redo = Modifiers::COMMAND | Modifiers::SHIFT;
    // The first one that fits counts: the longer one with Z before the other.
    let keys = [
        (redo, Key::Z, Action::Redo),
        (Modifiers::COMMAND, Key::Z, Action::Undo),
        (Modifiers::COMMAND, Key::Y, Action::Redo),
        (
            Modifiers::NONE,
            Key::ArrowUp,
            Action::Focus(Focus::Previous),
        ),
        (
            Modifiers::NONE,
            Key::ArrowLeft,
            Action::Focus(Focus::Previous),
        ),
        (Modifiers::NONE, Key::ArrowDown, Action::Focus(Focus::Next)),
        (Modifiers::NONE, Key::ArrowRight, Action::Focus(Focus::Next)),
        (
            Modifiers::NONE,
            Key::Space,
            Action::ToggleRoi(loaded.focused),
        ),
    ];
    ctx.input_mut(|input| {
        let mut keys = keys.into_iter();
        keys.find(|(modifiers, key, _)| input.consume_key(*modifiers, *key))
            .map(|(_, _, action)| action)
    })
}

fn review(
    ui: &mut Ui,
    state: &State,
    loaded: &Loaded,
    settings: &Settings,
    update: UpdateStatus,
) -> Option<Action> {
    let colors = theme::palette(ui);
    let mut action = shortcut(ui, loaded);
    let mut presets = settings.presets.clone();
    Panel::top("header")
        .resizable(false)
        .show_separator_line(false)
        .frame(header_frame(colors.header))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let text = theme::strong_body(tr!("results.open")).color(theme::LIGHT.header);
                    let export = Button::new(text).fill(colors.header_text);
                    if ui
                        .add_enabled(state.report().is_some(), export)
                        .on_disabled_hover_text(tr!("results.incomplete"))
                        .clicked()
                    {
                        action = Some(Action::SetExporting(true));
                    }
                    // From right to left, too.
                    action = organisms::settings_menu(ui, settings, update).or(action.take());
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        if back(ui, tr!("file.others")) {
                            action = Some(Action::Close);
                        }
                        file_name(ui, loaded);
                    });
                });
            });
            // On a line of their own: the name of the file may be long.
            if let Some(labels) = molecules::labels(ui, &loaded.details.labels, &mut presets) {
                action = Some(Action::SetLabels(labels));
            }
        });
    Panel::left("rois")
        .exact_size(theme::ROI_LIST_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(panel_frame(colors.side).inner_margin(Margin::symmetric(10, 16)))
        .show(ui, |ui| {
            action = organisms::roi_list(ui, state, loaded).or(action.take());
        });
    CentralPanel::default()
        .frame(panel_frame(colors.page))
        .show(ui, |ui| {
            let height = ui.available_height();
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if loaded.restored {
                    ui.horizontal(|ui| {
                        atoms::weak_text(ui, tr!("saved.restored"));
                        if ui.small_button(tr!("saved.discard")).clicked() {
                            action = Some(Action::StartOver);
                        }
                    });
                }
                if let Some((lost, all)) = state.no_longer_responses().filter(|(n, _)| *n > 0) {
                    let text = tr!("saved.no_longer_responses", lost = lost, all = all);
                    atoms::weak_text(ui, text).on_hover_text(tr!("input.noise_factor_help"));
                }
                organisms::job_status(ui, state);
                action = organisms::roi_header(ui, state, loaded, &mut presets).or(action.take());
                let (low, high) = theme::CHART_HEIGHT.into_inner();
                let chart = (height - theme::BELOW_CHART).clamp(low, high);
                action = organisms::signal(ui, state, loaded, chart).or(action.take());
                ui.separator();
                action = organisms::applications(ui, state, &mut presets).or(action.take());
                action = organisms::evaluation_settings(ui, state).or(action.take());
                action = organisms::compared(ui, state, loaded).or(action.take());
            });
        });
    if presets != settings.presets {
        action = Some(Action::SetPresets(presets));
    }
    action
}

fn export(
    ui: &mut Ui,
    state: &State,
    loaded: &Loaded,
    settings: &Settings,
    preview: &Preview,
    update: UpdateStatus,
) -> Option<Action> {
    let colors = theme::palette(ui);
    let mut action = None;
    Panel::top("header")
        .resizable(false)
        .show_separator_line(false)
        .frame(header_frame(colors.header))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    action = organisms::settings_menu(ui, settings, update);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        if back(ui, tr!("results.back")) {
                            action = Some(Action::SetExporting(false));
                        }
                        file_name(ui, loaded);
                    });
                });
            });
        });
    Panel::left("tables")
        .exact_size(theme::TABLES_WIDTH.min(0.48 * ui.available_width()))
        .resizable(false)
        .show_separator_line(false)
        .frame(panel_frame(colors.side))
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                action = organisms::tables(ui, state, loaded).or(action.take());
            });
        });
    CentralPanel::default()
        .frame(panel_frame(colors.page))
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                action = organisms::figure(ui, loaded, settings.figure, preview).or(action.take());
            });
        });
    action
}

fn overview(
    ui: &mut Ui,
    state: &State,
    settings: &Settings,
    update: UpdateStatus,
) -> Option<Action> {
    let colors = theme::palette(ui);
    let mut action = None;
    Panel::top("header")
        .resizable(false)
        .show_separator_line(false)
        .frame(header_frame(colors.header))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    action = organisms::settings_menu(ui, settings, update);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        if back(ui, tr!("file.others")) {
                            action = Some(Action::SetComparing(false));
                        }
                        let title = theme::strong(tr!("overview.title"), 18.0);
                        ui.label(title.color(colors.header_text));
                    });
                });
            });
        });
    Panel::left("measurements")
        .exact_size(theme::ROI_LIST_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(panel_frame(colors.side).inner_margin(Margin::symmetric(10, 16)))
        .show(ui, |ui| {
            action = organisms::compared_measurements(ui, state).or(action.take());
        });
    CentralPanel::default()
        .frame(panel_frame(colors.page))
        .show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                organisms::job_status(ui, state);
                action = organisms::comparisons(ui, state).or(action.take());
            });
        });
    action
}

#[cfg(test)]
#[path = "../tests/pages.rs"]
mod tests;
