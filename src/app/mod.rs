//! Interface: only display and wiring, built after Atomic Design.
//!
//! - `theme`: design tokens (sizes, fonts, colours of the light and dark mode)
//! - `atoms`, `molecules`, `organisms`, `pages`: building blocks, small to large
//! - `chart`: signal over time with the evaluated ranges
//! - `dot_plot`: values of several groups side by side
//! - `example`: generated data for the screenshot
//! - `history`: steps to undo and redo
//! - `preview`: image for papers before it is saved
//! - `state`: inputs and results shown on the page
//! - `update_check`: search for a newer version on request
//! - `worker`: background thread for reading and writing files
//! - `screenshot`: image of the interface for the README

mod atoms;
mod chart;
mod dot_plot;
mod example;
mod history;
mod molecules;
mod organisms;
mod pages;
mod preview;
mod screenshot;
mod state;
mod theme;
mod update_check;
mod worker;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use eframe::egui;
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
use native_dialog::DialogBuilder;

use crate::saved::SavedEvaluations;
use crate::settings::{Appearance, Settings};
use crate::{figure, workbook};
use crate::{i18n, tr};
use history::Gesture;
use organisms::Action;
use preview::Preview;
use screenshot::Screenshot;
use state::{Failure, Page, State};
use update_check::UpdateCheck;
use worker::{Job, Message, Results, Worker};

/// Also names the directory of the stored settings.
const APP_ID: &str = "roicalc";
const SETTINGS_KEY: &str = "settings";
const EVALUATIONS_KEY: &str = "evaluations";
/// Added to the name of the measurement table.
const EXPORT_SUFFIX: &str = "-results";
const FIGURE_SUFFIX: &str = "-graph";
const SCREENSHOT_STORAGE: &str = "roicalc-screenshot.ron";
const ICON: &[u8] = include_bytes!("../../assets/icon.png");

/// Opens the window; with `screenshot` only to save images of it in this
/// directory.
///
/// Uses only DirectX 12 on Windows, and OpenGL only if that fails: preparing
/// both takes longer. The variable `WGPU_BACKEND` overrides the choice. Vulkan is
/// not even built in there (see `Cargo.toml`).
pub fn run(screenshot: Option<PathBuf>) -> eframe::Result {
    if !cfg!(windows) || wgpu::Backends::from_env().is_some() {
        return open_window(screenshot, WgpuConfiguration::default(), &Cell::new(false));
    }
    let mut preferred = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut preferred.wgpu_setup {
        setup.instance_descriptor.backends = wgpu::Backends::DX12;
    }
    let started = Cell::new(false);
    match open_window(screenshot.clone(), preferred, &started) {
        Err(eframe::Error::Wgpu(error)) if !started.get() => {
            log::warn!("DirectX 12 is not available, trying OpenGL: {error}");
            open_window(screenshot, WgpuConfiguration::default(), &started)
        }
        result => result,
    }
}

/// Returns when the window is closed; `started` tells whether it was open.
fn open_window(
    screenshot: Option<PathBuf>,
    graphics: WgpuConfiguration,
    started: &Cell<bool>,
) -> eframe::Result {
    let title = format!("{} {}", tr!("app.title"), env!("CARGO_PKG_VERSION"));
    let icon = eframe::icon_data::from_png_bytes(ICON).expect("the icon is a valid PNG file");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size(theme::WINDOW_SIZE)
            .with_min_inner_size(theme::MIN_WINDOW_SIZE)
            .with_title(title),
        persist_window: screenshot.is_none(),
        // Otherwise the image would get the window size of the last session.
        persistence_path: screenshot
            .is_some()
            .then(|| std::env::temp_dir().join(SCREENSHOT_STORAGE)),
        wgpu_options: graphics,
        ..Default::default()
    };
    eframe::run_native(
        APP_ID,
        options,
        Box::new(|cc| {
            started.set(true);
            Ok(Box::new(match screenshot {
                Some(path) => RoiCalculator::for_screenshot(cc, path),
                None => RoiCalculator::new(cc),
            }))
        }),
    )
}

struct RoiCalculator {
    settings: Settings,
    state: State,
    preview: Preview,
    worker: Worker,
    update: UpdateCheck,
    gesture: Gesture,
    screenshot: Option<Screenshot>,
}

impl RoiCalculator {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings: Settings = cc
            .storage
            .and_then(|storage| eframe::get_value::<Settings>(storage, SETTINGS_KEY))
            .unwrap_or_default()
            .migrated();
        let saved: SavedEvaluations = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, EVALUATIONS_KEY))
            .unwrap_or_default();
        i18n::set(settings.language.resolve());
        theme::install(&cc.egui_ctx);
        cc.egui_ctx.set_theme(theme_preference(settings.appearance));
        let response_limit = settings.response_limit;
        Self {
            settings,
            state: State::new(saved, response_limit),
            preview: Preview::default(),
            worker: Worker::start(cc.egui_ctx.clone()),
            update: UpdateCheck::default(),
            gesture: Gesture::default(),
            screenshot: None,
        }
    }

    /// English interface with generated example data; stores nothing.
    fn for_screenshot(cc: &eframe::CreationContext<'_>, path: PathBuf) -> Self {
        i18n::set(i18n::Locale::English);
        theme::install(&cc.egui_ctx);
        Self {
            settings: Settings::default(),
            state: example::state(),
            preview: Preview::new(true),
            worker: Worker::start(cc.egui_ctx.clone()),
            update: UpdateCheck::default(),
            gesture: Gesture::default(),
            screenshot: Some(Screenshot::new(path)),
        }
    }

    fn handle(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::SetLanguage(language) => {
                self.settings.language = language;
                i18n::set(language.resolve());
            }
            Action::SetAppearance(appearance) => {
                self.settings.appearance = appearance;
                ctx.set_theme(theme_preference(appearance));
            }
            Action::SetResponseLimit(limit) => {
                self.settings.response_limit = limit;
                self.state.set_response_limit(limit);
            }
            Action::SearchUpdate => self.update.start(ctx.clone()),
            Action::ChooseFile => self.choose_input(),
            Action::Open(path) => self.submit(Job::Load(path)),
            Action::Close => self.state.close(),
            Action::SetExporting(exporting) => {
                self.preview.clear();
                self.state.set_exporting(exporting);
            }
            Action::SetComparing(comparing) => self.state.set_comparing(comparing),
            Action::SetCompared(measurement, compared) => {
                self.state.set_compared(measurement, compared);
            }
            Action::CompareAll(compared) => self.state.set_all_compared(compared),
            Action::Forget(measurement) => self.state.forget(measurement),
            Action::Compare(selection) => self.state.selection = selection,
            Action::SetPresets(presets) => self.settings.presets = presets,
            Action::SetLabels(labels) => self.state.set_labels(labels),
            Action::ToggleRoi(roi) => self.state.toggle_roi(roi),
            Action::IncludeAll(included) => self.state.include_all(included),
            Action::SetReason(roi, reason) => self.state.set_reason(roi, reason),
            Action::Focus(focus) => self.state.focus(focus),
            Action::Show(visible) => self.state.visible = visible,
            Action::Correct(application, correction) => {
                self.state.correct(application, correction);
            }
            Action::SetInput(application, input) => self.state.set_input(application, input),
            Action::SetApplicationCount(count) => self.state.set_application_count(count),
            Action::SetRows(application, rows) => self.state.set_rows(application, rows),
            Action::ChoosePlacing(application) => self.state.choose_placing(application),
            Action::FinishPlacing(rows) => self.state.finish_placing(rows),
            Action::StartOver => self.state.start_over(),
            Action::Undo => self.state.undo(),
            Action::Redo => self.state.redo(),
            Action::Export => self.export(),
            Action::Append => self.append(),
            Action::SetFigure(figure) => self.settings.figure = figure,
            Action::ShowSingle(single) => self.preview.single = single,
            Action::SaveFigure(extension) => self.save_figure(extension),
        }
    }

    fn choose_input(&mut self) {
        let choice = DialogBuilder::file()
            .set_title(tr!("file.choose"))
            .add_filter(tr!("file.excel"), workbook::INPUT_EXTENSIONS)
            .open_single_file()
            .show();
        match choice {
            Ok(Some(path)) => self.submit(Job::Load(path)),
            // Cancelled: keep the current file.
            Ok(None) => {}
            Err(error) => self.state.fail(Failure::Dialog(error)),
        }
    }

    /// Asks where to save the results; `None` if there are none, or after
    /// cancelling.
    fn choose_output(
        &mut self,
        ask: impl FnOnce(&Path) -> native_dialog::Result<Option<PathBuf>>,
    ) -> Option<Results> {
        let loaded = self.state.loaded()?;
        let report = self.state.report()?.clone();
        let input = loaded.file.clone();
        let details = loaded.details.clone();
        match ask(&input) {
            Ok(output) => Some(Results {
                report,
                details,
                input,
                output: output?,
            }),
            Err(error) => {
                self.state.fail(Failure::Dialog(error));
                None
            }
        }
    }

    fn export(&mut self) {
        let results = self.choose_output(|input| {
            let name = input.file_stem().unwrap_or_default().to_string_lossy();
            DialogBuilder::file()
                .set_title(tr!("results.export"))
                .set_filename(format!(
                    "{name}{EXPORT_SUFFIX}.{}",
                    workbook::EXPORT_EXTENSION
                ))
                .add_filter(tr!("file.excel"), [workbook::EXPORT_EXTENSION])
                .save_single_file()
                .show()
        });
        if let Some(results) = results {
            self.submit(Job::Export(results));
        }
    }

    fn append(&mut self) {
        let results = self.choose_output(|_| {
            DialogBuilder::file()
                .set_title(tr!("results.append"))
                .add_filter(tr!("file.excel"), [workbook::EXPORT_EXTENSION])
                .open_single_file()
                .show()
        });
        if let Some(results) = results {
            self.submit(Job::Append(results));
        }
    }

    fn save_figure(&mut self, extension: &str) {
        let roi = self.preview.roi(&self.state);
        let (Some(loaded), Some(trace)) = (self.state.loaded(), preview::trace(&self.state, roi))
        else {
            return;
        };
        let name = loaded.file.file_stem().unwrap_or_default();
        let name = name.to_string_lossy();
        let part = roi.map_or_else(|| FIGURE_SUFFIX.to_owned(), |roi| format!("-roi-{}", roi.0));
        let format = match extension {
            figure::SVG_EXTENSION => tr!("file.svg"),
            _ => tr!("file.png"),
        };
        let choice = DialogBuilder::file()
            .set_title(tr!("figure.save"))
            .set_filename(format!("{name}{part}.{extension}"))
            .add_filter(format, [extension])
            .save_single_file()
            .show();
        match choice {
            Ok(Some(output)) => self.submit(Job::Figure {
                trace,
                style: self.settings.figure.style(),
                output,
            }),
            Ok(None) => {}
            Err(error) => self.state.fail(Failure::Dialog(error)),
        }
    }

    fn submit(&mut self, job: Job) {
        if self.worker.submit(job) {
            self.state.begin_job();
        } else {
            self.state.fail(Failure::WorkerStopped);
        }
    }
}

impl eframe::App for RoiCalculator {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.screenshot.is_some() {
            Screenshot::keep_drawing(ctx);
        }
        self.update.poll();
        while let Some(message) = self.worker.poll() {
            match message {
                Message::Previewed(image) => self.preview.apply(ctx, image),
                message => self.state.apply(message),
            }
        }
        if self.state.is_busy() && self.worker.is_stopped() {
            self.state.fail(Failure::WorkerStopped);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let dropped = ui.input(|input| {
            let file = input.raw.dropped_files.first();
            file.map(|file| Action::Open(file.path().to_owned()))
        });
        let action = pages::show(
            ui,
            &self.state,
            &self.settings,
            &self.preview,
            self.update.status(),
        );
        let dropped = dropped.filter(|_| !self.state.is_busy());
        if let Some(action) = dropped.or(action) {
            self.handle(ui.ctx(), action);
            // Shows the change at once.
            ui.ctx().request_repaint();
        }
        self.state.track();
        if self.gesture.has_ended(ui.ctx()) {
            self.state.end_step();
        }
        // Undoing may have changed it.
        self.settings.response_limit = self.state.response_limit();
        if self.state.page() == Page::Export {
            let style = self.settings.figure.style();
            if let Some(job) = self.preview.next_job(&self.state, style)
                && !self.worker.submit(job)
            {
                self.state.fail(Failure::WorkerStopped);
            }
        }
        if let Some(screenshot) = &mut self.screenshot {
            let ready = self.state.page() != Page::Export || self.preview.is_drawn();
            if let Some(scene) = screenshot.advance(ui.ctx(), ready) {
                ui.ctx().set_theme(scene.theme);
                self.preview.clear();
                if scene.page == Page::Overview {
                    self.state = example::overview();
                }
                self.state.set_exporting(scene.page == Page::Export);
            }
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_none() {
            eframe::set_value(storage, SETTINGS_KEY, &self.settings);
            eframe::set_value(storage, EVALUATIONS_KEY, self.state.saved());
        }
    }

    fn persist_egui_memory(&self) -> bool {
        self.screenshot.is_none()
    }
}

fn theme_preference(appearance: Appearance) -> egui::ThemePreference {
    match appearance {
        Appearance::System => egui::ThemePreference::System,
        Appearance::Light => egui::ThemePreference::Light,
        Appearance::Dark => egui::ThemePreference::Dark,
    }
}
