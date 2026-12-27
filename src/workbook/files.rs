//! Saves the Excel file and the text file of an export together.

use std::io;
use std::path::{Path, PathBuf};

use super::write::WriteError;
use super::{csv, write};
use crate::evaluation::{Details, Report};

/// Which text file may be replaced.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Export {
    /// The user confirmed to replace an existing Excel file and what belongs to
    /// it.
    New,
    /// Another measurement for an existing Excel file.
    Added,
}

/// Saves the Excel file with its text file for `input`; returns both paths.
pub(super) fn save(
    workbook: Vec<u8>,
    path: &Path,
    report: &Report,
    details: &Details,
    input: &Path,
    export: Export,
) -> Result<Vec<PathBuf>, WriteError> {
    let measurement = write::measurement_name(input);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let added = (export == Export::Added).then_some(measurement.as_str());
    let table_path = path.with_file_name(csv::file_name(&name, added));
    let replaces_workbook = export == Export::New && path.exists();
    if !may_replace(&table_path, &measurement, replaces_workbook)? {
        return Err(WriteError::OtherTable { path: table_path });
    }
    let table = csv::long_table(report, &measurement, details).into_bytes();
    save_together(&[(&table_path, table), (path, workbook)])?;
    Ok(vec![path.to_owned(), table_path])
}

/// Never replaces a text file of somebody else, or of another measurement
/// without asking.
fn may_replace(path: &Path, measurement: &str, confirmed: bool) -> io::Result<bool> {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    let content = String::from_utf8_lossy(&content);
    Ok(if confirmed {
        csv::is_long_table(&content)
    } else {
        csv::is_same_measurement(&content, measurement)
    })
}

/// Saves all files or none: each is complete before it replaces an earlier one,
/// and if one fails, those before it get their old content back.
fn save_together(files: &[(&Path, Vec<u8>)]) -> io::Result<()> {
    let temporary: Vec<PathBuf> = files.iter().map(|(path, _)| temporary(path)).collect();
    let saved = replace_all(files, &temporary);
    if saved.is_err() {
        for path in &temporary {
            // The first error counts; the file may not even exist.
            let _ = std::fs::remove_file(path);
        }
    }
    saved
}

fn replace_all(files: &[(&Path, Vec<u8>)], temporary: &[PathBuf]) -> io::Result<()> {
    for ((_, content), temporary) in files.iter().zip(temporary) {
        std::fs::write(temporary, content)?;
    }
    let mut replaced: Vec<(&Path, Option<Vec<u8>>)> = Vec::new();
    for ((path, _), temporary) in files.iter().zip(temporary) {
        let before = std::fs::read(path).ok();
        if let Err(error) = std::fs::rename(temporary, path) {
            for (path, before) in replaced {
                // Best effort, the first error counts.
                let _ = match before {
                    Some(content) => std::fs::write(path, content),
                    None => std::fs::remove_file(path),
                };
            }
            return Err(error);
        }
        replaced.push((path, before));
    }
    Ok(())
}

fn temporary(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".new");
    path.with_file_name(name)
}

#[cfg(test)]
#[path = "../tests/files.rs"]
mod tests;
