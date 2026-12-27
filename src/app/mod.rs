//! Interface: only display and wiring, built after Atomic Design.
//!
//! - `theme`: design tokens (sizes, spacing, colours)
//! - `atoms`, `molecules`, `organisms`: building blocks, small to large
//! - `chart`: signal over time with the evaluated ranges
//! - `example`: generated data for the screenshot
//! - `state`: inputs and results shown on the page
//! - `worker`: background thread for reading and writing files
//! - `screenshot`: image of the interface for the README

mod atoms;
mod chart;
mod example;
mod molecules;
mod organisms;
mod screenshot;
mod state;
mod theme;
mod worker;

use std::cell::Cell;
use std::path::{Path, PathBuf};

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
use eframe::{egui, wgpu};
use native_dialog::DialogBuilder;

use crate::evaluation::{RoiNumber, Trace};
use crate::saved::SavedEvaluations;
use crate::settings::Settings;
use crate::{figure, workbook};
use crate::{i18n, tr};
use molecules::RoiChange;
use organisms::Action;
use screenshot::Screenshot;
use state::{Failure, State};
use worker::{Job, Results, Worker};

/// Also names the directory of the stored settings.
const APP_ID: &str = "roicalc";
const SETTINGS_KEY: &str = "settings";
const EVALUATIONS_KEY: &str = "evaluations";
/// Added to the name of the measurement table.
const EXPORT_SUFFIX: &str = "-results";
const FIGURE_SUFFIX: &str = "-graph";
const SCREENSHOT_STORAGE: &str = "roicalc-screenshot.ron";
const ICON: &[u8] = include_bytes!("../../assets/icon.png");

/// Opens the window; with `screenshot` only to save an image of it.
///
/// Uses only DirectX 12 on Windows, and everything else only if that fails:
/// merely loading the Vulkan driver crashes the program on some computers with
/// Intel graphics. The variable `WGPU_BACKEND` overrides the choice.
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
            log::warn!("DirectX 12 is not available, trying the others: {error}");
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
    worker: Worker,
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
        let response_limit = settings.response_limit;
        Self {
            settings,
            state: State::new(saved, response_limit),
            worker: Worker::start(cc.egui_ctx.clone()),
            screenshot: None,
        }
    }

    /// English interface with generated example data; stores nothing.
    fn for_screenshot(cc: &eframe::CreationContext<'_>, path: PathBuf) -> Self {
        i18n::set(i18n::Locale::English);
        cc.egui_ctx.set_theme(egui::Theme::Light);
        Self {
            settings: Settings::default(),
            state: example::state(),
            worker: Worker::start(cc.egui_ctx.clone()),
            screenshot: Some(Screenshot::new(path)),
        }
    }

    fn handle(&mut self, action: Action) {
        match action {
            Action::SetLanguage(language) => {
                self.settings.language = language;
                i18n::set(language.resolve());
            }
            Action::SetResponseLimit(limit) => {
                self.settings.response_limit = limit;
                self.state.set_response_limit(limit);
            }
            Action::LoadFile => self.choose_input(),
            Action::Reset => self.state.reset(),
            Action::ChangeRois(RoiChange::Toggle(roi)) => self.state.toggle_roi(roi),
            Action::ChangeRois(RoiChange::All(included)) => self.state.include_all(included),
            Action::SetReason(roi, reason) => self.state.set_reason(roi, reason),
            Action::Focus(focus) => self.state.focus(focus),
            Action::Correct(application, correction) => {
                self.state.correct(application, correction);
            }
            Action::SetRows(application, rows) => self.state.set_rows(application, rows),
            Action::ChoosePlacing(application) => self.state.choose_placing(application),
            Action::FinishPlacing(rows) => self.state.finish_placing(rows),
            Action::StartOver => self.state.start_over(),
            Action::Evaluate => self.state.evaluate(),
            Action::Export => self.export(),
            Action::Append => self.append(),
            Action::SetFigure(figure) => self.settings.figure = figure,
            Action::SaveFigure(roi) => self.save_figure(roi),
        }
    }

    fn choose_input(&mut self) {
        let choice = DialogBuilder::file()
            .set_title(tr!("file.load"))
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

    fn save_figure(&mut self, roi: Option<RoiNumber>) {
        let (Some(loaded), Some(report)) = (self.state.loaded(), self.state.report()) else {
            return;
        };
        let trace = match roi {
            Some(roi) => Trace::single(&loaded.measurement, report, roi),
            None => Trace::mean(&loaded.measurement, report),
        };
        let Some(trace) = trace else {
            self.state.fail(Failure::NoSignal);
            return;
        };
        let name = loaded.file.file_stem().unwrap_or_default();
        let name = name.to_string_lossy();
        let part = roi.map_or_else(|| FIGURE_SUFFIX.to_owned(), |roi| format!("-roi-{}", roi.0));
        let file_name = format!("{name}{part}.{}", figure::PNG_EXTENSION);
        let style = self.settings.figure.style();
        let choice = DialogBuilder::file()
            .set_title(tr!("figure.save"))
            .set_filename(file_name)
            .add_filter(tr!("file.png"), [figure::PNG_EXTENSION])
            .add_filter(tr!("file.svg"), [figure::SVG_EXTENSION])
            .save_single_file()
            .show();
        match choice {
            Ok(Some(output)) => self.submit(Job::Figure {
                trace,
                style,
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
        while let Some(message) = self.worker.poll() {
            self.state.apply(message);
        }
        if self.state.is_busy() && self.worker.is_stopped() {
            self.state.fail(Failure::WorkerStopped);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut action = None;
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    let header = organisms::header(ui, self.settings.language);
                    // While a job runs, its inputs must not change.
                    let page = ui
                        .add_enabled_ui(!self.state.is_busy(), |ui| {
                            let form =
                                organisms::form(ui, &mut self.state, self.settings.response_limit);
                            form.or(organisms::results(ui, &self.state, self.settings.figure))
                        })
                        .inner;
                    action = header.or(page);
                });
        });
        if let Some(action) = action {
            self.handle(action);
        }
        if let Some(screenshot) = &mut self.screenshot {
            screenshot.advance(ui.ctx());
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
