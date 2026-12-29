//! ROI Calculator: evaluates regions of interest (ROIs) from an Excel table.
//!
//! - `evaluation`: domain logic, independent of files and interface
//! - `workbook`: reading the measurement table and writing the results
//! - `figure`: image of the mean signal
//! - `overview`: all saved evaluations compared
//! - `settings`, `i18n`, `present`: settings, languages, display texts
//! - `app`: interface (the only module that uses egui)

pub mod app;
pub mod evaluation;
pub mod figure;
pub mod i18n;
pub mod overview;
pub mod present;
pub mod presets;
pub mod saved;
pub mod settings;
pub mod update;
pub mod workbook;

#[cfg(test)]
mod testutil;

rust_i18n::i18n!("locales", fallback = "en");
