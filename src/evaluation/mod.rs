//! Evaluation of ROIs: baseline, peak and amplitude per application.
//!
//! - `frames`: the frame range of an application as entered by the user
//! - `roi`: the measured values of one ROI and the result for one application
//! - `report`: all ROIs evaluated for all applications
//!
//! The calculation matches the Python predecessor
//! [RoiCalc](https://github.com/Daedaleus/RoiCalc), so that results of both
//! programs can be compared.

mod frames;
mod report;
mod roi;

pub use frames::{FrameRange, FrameRangeError};
pub use report::{ApplicationNumber, ApplicationReport, EvaluationError, Report, evaluate};
pub use roi::{BASELINE_FRAMES, Roi, RoiError, RoiNumber, RoiResult};
