//! Where a measurement comes from.

use serde::{Deserialize, Serialize};

/// Measurements with the same animal and slice belong together in the summary.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labels {
    pub animal: String,
    pub slice: String,
}

impl Labels {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}
