//! ROI Calculator: evaluates regions of interest (ROIs) from an Excel table.
//!
//! - `evaluation`: domain logic, independent of files and interface
//! - `workbook`: reading the measurement table and writing the results
//! - `settings`, `i18n`, `present`: settings, languages, display texts
//! - `app`: interface (the only module that uses egui)

pub mod app;
pub mod evaluation;
pub mod i18n;
pub mod present;
pub mod saved;
pub mod settings;
pub mod workbook;

#[cfg(test)]
mod testutil;

rust_i18n::i18n!("locales", fallback = "en");
