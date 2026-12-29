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
    let table = csv::long_table(report, &measurement, details);
    let (table_path, table) = match export {
        Export::New => replaced_table(path, &measurement, table)?,
        Export::Added => extended_table(path, &measurement, table)?,
    };
    save_together(&[(&table_path, table.into_bytes()), (path, workbook)])?;
    Ok(vec![path.to_owned(), table_path])
}

/// Never replaces a text file of somebody else, or of other measurements
/// without asking.
fn replaced_table(
    workbook: &Path,
    measurement: &str,
    table: String,
) -> Result<(PathBuf, String), WriteError> {
    let path = beside(workbook, None);
    let may_replace = match existing(&path)? {
        None => true,
        Some(content) if workbook.exists() => csv::is_long_table(&content),
        Some(content) => csv::contains_only(&content, measurement),
    };
    if may_replace {
        Ok((path, table))
    } else {
        Err(WriteError::OtherTable { path })
    }
}

/// The text file of the export with the rows of a further measurement.
fn extended_table(
    workbook: &Path,
    measurement: &str,
    table: String,
) -> Result<(PathBuf, String), WriteError> {
    // Versions up to 0.6 saved a file for each measurement added. If this one
    // has such a file, it must not be in both: scripts would count it twice.
    let own = beside(workbook, Some(measurement));
    if existing(&own)?.is_some_and(|content| csv::contains_only(&content, measurement)) {
        return Ok((own, table));
    }
    let path = beside(workbook, None);
    match existing(&path)? {
        None => Ok((path, table)),
        Some(content) => match csv::extended(&content, measurement, &table) {
            Some(table) => Ok((path, table)),
            None => Err(WriteError::OtherTable { path }),
        },
    }
}

fn beside(workbook: &Path, added: Option<&str>) -> PathBuf {
    let name = workbook.file_name().unwrap_or_default().to_string_lossy();
    workbook.with_file_name(csv::file_name(&name, added))
}

/// Content of a file, if there is one. Text files of the program are UTF-8; an
/// unreadable character makes sure that others are not taken for one.
fn existing(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read(path) {
        Ok(content) => Ok(Some(
            String::from_utf8(content).unwrap_or_else(|_| char::REPLACEMENT_CHARACTER.into()),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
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
