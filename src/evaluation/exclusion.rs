//! Why the user left a ROI out.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::RoiNumber;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExclusionReason {
    AmbiguousPeak,
    NoClearResponse,
    ActivityOutside,
    /// As typed; may still be empty.
    Other(String),
}

/// Reasons of excluded ROIs; the others were left out without one.
pub type ExclusionReasons = BTreeMap<RoiNumber, ExclusionReason>;

impl ExclusionReason {
    pub const PRESETS: [Self; 3] = [
        Self::AmbiguousPeak,
        Self::NoClearResponse,
        Self::ActivityOutside,
    ];

    /// Text in exported files, which do not depend on the interface language.
    /// `None` for an empty own text.
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::AmbiguousPeak => Some("ambiguous peak"),
            Self::NoClearResponse => Some("no clear response"),
            Self::ActivityOutside => Some("activity outside the application"),
            Self::Other(text) => Some(text.trim()).filter(|text| !text.is_empty()),
        }
    }
}

#[cfg(test)]
#[path = "../tests/exclusion.rs"]
mod tests;
