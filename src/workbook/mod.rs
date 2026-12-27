//! Excel files: `read` loads the measurement table (`biff2`: very old files),
//! `write` saves the results, `append` adds them to earlier ones; both use the
//! cells of `layout` and `summary`. Every export also gets a text file for
//! statistics (`csv`); `files` saves both together.

mod append;
mod biff2;
mod csv;
mod files;
mod layout;
mod read;
mod summary;
mod write;

pub use append::append_report;
pub use read::{ReadError, read_measurement};
pub use write::{WriteError, write_report};

/// File extensions of the measurement tables.
pub const INPUT_EXTENSIONS: [&str; 2] = ["xls", "xlsx"];
/// File extension of the exported results.
pub const EXPORT_EXTENSION: &str = "xlsx";
