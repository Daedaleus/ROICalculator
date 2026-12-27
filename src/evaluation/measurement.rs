//! All ROIs of one measurement table.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{FIRST_ROW, Roi, RoiNumber};

/// Recognises a measurement by its values, wherever its file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint(u64);

/// Time of every table row, as far as the table contains it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeAxis(Vec<Option<f64>>);

impl TimeAxis {
    /// `times` start at [`FIRST_ROW`].
    pub fn new(times: Vec<Option<f64>>) -> Self {
        Self(times)
    }

    pub fn at(&self, row: usize) -> Option<f64> {
        self.0.get(row.checked_sub(FIRST_ROW)?).copied().flatten()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Measurement {
    pub rois: Vec<Roi>,
    pub times: TimeAxis,
}

impl Measurement {
    /// FNV-1a over all values: stored, so it must never change. (The hasher of
    /// the standard library may differ between versions.)
    pub fn fingerprint(&self) -> Fingerprint {
        const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0100_0000_01b3;
        let points = self.rois.iter().flat_map(|roi| {
            roi.points()
                .flat_map(|(row, value)| [roi.number.0 as u64, row as u64, value.to_bits()])
        });
        let bytes = points.flat_map(u64::to_le_bytes);
        Fingerprint(bytes.fold(OFFSET, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(PRIME)
        }))
    }

    pub fn last_row(&self) -> usize {
        self.rois
            .iter()
            .map(Roi::last_row)
            .max()
            .unwrap_or(FIRST_ROW)
    }

    /// ROIs to evaluate. Users leave some out on purpose, for example because
    /// a cell does not react; the others keep their number.
    pub fn included(&self, excluded: &BTreeSet<RoiNumber>) -> impl Iterator<Item = &Roi> {
        self.rois
            .iter()
            .filter(|roi| !excluded.contains(&roi.number))
    }

    /// Mean of the given ROIs per row; rows without any value are left out.
    pub fn mean<'a>(rois: impl IntoIterator<Item = &'a Roi>) -> Vec<(usize, f64)> {
        let mut rows: BTreeMap<usize, (f64, usize)> = BTreeMap::new();
        for (row, value) in rois.into_iter().flat_map(Roi::points) {
            let (sum, count) = rows.entry(row).or_default();
            *sum += value;
            *count += 1;
        }
        rows.into_iter()
            .map(|(row, (sum, count))| (row, sum / count as f64))
            .collect()
    }
}

#[cfg(test)]
#[path = "../tests/measurement.rs"]
mod tests;
