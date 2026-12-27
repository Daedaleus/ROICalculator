//! Interface: only display and wiring, built after Atomic Design.
//!
//! - `theme`: design tokens (sizes, spacing, colours)
//! - `atoms`, `molecules`, `organisms`: building blocks, small to large
//! - `state`: inputs and results shown on the page
//! - `worker`: background thread for reading, evaluating and writing files
//! - `screenshot`: image of the interface for the README

mod atoms;
mod molecules;
mod organisms;
mod screenshot;
mod state;
mod theme;
mod worker;

use std::path::PathBuf;

use eframe::egui;
use native_dialog::DialogBuilder;

use crate::settings::Settings;
use crate::workbook;
use crate::{i18n, tr};
use organisms::Action;
use screenshot::Screenshot;
use state::{Failure, State};
use worker::{Job, Worker};

/// Also names the directory of the stored settings.
const APP_ID: &str = "roicalc";
const SETTINGS_KEY: &str = "settings";
const DEFAULT_EXPORT_NAME: &str = "results.xlsx";

/// Opens the window; with `screenshot` only to save an image of it.
pub fn run(screenshot: Option<PathBuf>) -> eframe::Result {
    let title = format!("{} {}", tr!("app.title"), env!("CARGO_PKG_VERSION"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(theme::WINDOW_SIZE)
            .with_min_inner_size(theme::MIN_WINDOW_SIZE)
            .with_title(title),
        persist_window: screenshot.is_none(),
        ..Default::default()
    };
    eframe::run_native(
        APP_ID,
        options,
        Box::new(|cc| {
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
            .and_then(|storage| eframe::get_value(storage, SETTINGS_KEY))
            .unwrap_or_default();
        i18n::set(settings.language.resolve());
        Self {
            settings,
            state: State::default(),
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
            state: State::example(),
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
            Action::LoadFile => self.choose_input(),
            Action::Reset => self.state.reset(),
            Action::Evaluate => self.evaluate(),
            Action::Export => self.export(),
        }
    }

    fn choose_input(&mut self) {
        let choice = DialogBuilder::file()
            .set_title(tr!("file.load"))
            .add_filter(tr!("file.excel"), workbook::INPUT_EXTENSIONS)
            .open_single_file()
            .show();
        match choice {
            Ok(Some(path)) => self.state.set_file(path),
            // Cancelled: keep the current file.
            Ok(None) => {}
            Err(error) => self.state.fail(Failure::Dialog(error)),
        }
    }

    fn evaluate(&mut self) {
        let Some(path) = self.state.file().cloned() else {
            return;
        };
        match self.state.frame_ranges() {
            Ok(applications) => {
                let job = Job::Evaluate { path, applications };
                self.submit(job);
            }
            Err(failure) => self.state.fail(failure),
        }
    }

    fn export(&mut self) {
        let (Some(input), Some(report)) = (self.state.file().cloned(), self.state.report()) else {
            return;
        };
        let report = report.clone();
        let choice = DialogBuilder::file()
            .set_title(tr!("results.export"))
            .set_filename(DEFAULT_EXPORT_NAME)
            .add_filter(tr!("file.excel"), [workbook::EXPORT_EXTENSION])
            .save_single_file()
            .show();
        match choice {
            Ok(Some(output)) => self.submit(Job::Export {
                report,
                input,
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
                            let form = organisms::form(ui, &mut self.state);
                            form.or(organisms::results(ui, &self.state))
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
        }
    }

    fn persist_egui_memory(&self) -> bool {
        self.screenshot.is_none()
    }
}
