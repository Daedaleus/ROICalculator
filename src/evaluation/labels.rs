//! What the user states about a measurement. Nothing of it changes the results.

use serde::{Deserialize, Serialize};

use super::ExclusionReasons;

/// Measurements with the same animal and slice belong together in the summary.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labels {
    pub animal: String,
    pub slice: String,
    // The following are missing in evaluations of earlier versions.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sex: String,
    /// E.g. healthy control or a disease model.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// E.g. time control or antagonist.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub experiment_type: String,
}

impl Labels {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Everything that is exported beside the report.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Details {
    pub labels: Labels,
    pub reasons: ExclusionReasons,
}
