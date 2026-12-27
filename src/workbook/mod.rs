//! Excel files: `read` loads the measurement table (`biff2`: very old files),
//! `write` saves the results.

mod biff2;
mod read;
mod write;

pub use read::{ReadError, read_measurement};
pub use write::{WriteError, write_report};

/// File extensions of the measurement tables.
pub const INPUT_EXTENSIONS: [&str; 2] = ["xls", "xlsx"];
/// File extension of the exported results.
pub const EXPORT_EXTENSION: &str = "xlsx";
