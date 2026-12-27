//! Excel files: `read` loads the measurement table, `write` saves the results.

mod read;
mod write;

pub use read::{ReadError, read_rois};
pub use write::{WriteError, write_report};

/// File extension of the supported Excel format.
pub const EXTENSION: &str = "xlsx";
