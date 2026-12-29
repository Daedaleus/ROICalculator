//! Evaluation of ROIs: baseline, peak and amplitude per application.
//!
//! - `rows`: the table rows of an application as entered by the user
//! - `roi`: the measured values of one ROI and the result for one application
//! - `measurement`: all ROIs of one table
//! - `area`: area of a single peak
//! - `correction`: peaks the user judges differently
//! - `report`: ROIs evaluated for all applications
//! - `statistics`: mean and spread
//! - `trace`: mean signal over the whole recording
//! - `labels`: animal, slice, group and more about a measurement
//! - `exclusion`: why a ROI was left out
//!
//! Positions are row numbers as Excel shows them, because that is how users
//! read start and end from their table.

mod area;
mod correction;
mod exclusion;
mod labels;
mod measurement;
mod report;
mod roi;
mod rows;
mod statistics;
mod trace;

pub use area::PeakArea;
pub use correction::{Correction, Corrections};
pub use exclusion::{ExclusionReason, ExclusionReasons};
pub use labels::{Details, Labels};
pub use measurement::{Fingerprint, Measurement, TimeAxis};
pub use report::{
    Application, ApplicationNumber, ApplicationReport, EvaluationError, Report, evaluate,
};
pub use roi::{Roi, RoiError, RoiNumber, RoiResult, percent_of_first};
pub use rows::{BASELINE_ROWS, FIRST_ROW, RowRange, RowRangeError};
pub use statistics::Statistics;
pub use trace::{Trace, TraceAxis, TracePoint, TraceSpan};
