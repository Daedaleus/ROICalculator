//! Evaluation of ROIs: baseline, peak and amplitude per application.
//!
//! - `rows`: the table rows of an application as entered by the user
//! - `roi`: the measured values of one ROI and the result for one application
//! - `measurement`: all ROIs of one table
//! - `correction`: peaks the user judges differently
//! - `report`: ROIs evaluated for all applications
//!
//! Positions are row numbers as Excel shows them, because that is how users
//! read start and end from their table.

mod correction;
mod measurement;
mod report;
mod roi;
mod rows;

pub use correction::{Correction, Corrections};
pub use measurement::{Fingerprint, Measurement, TimeAxis};
pub use report::{
    Application, ApplicationNumber, ApplicationReport, EvaluationError, Report, evaluate,
};
pub use roi::{Roi, RoiError, RoiNumber, RoiResult};
pub use rows::{BASELINE_ROWS, FIRST_ROW, RowRange, RowRangeError};
