//! Steps to undo and redo.
//!
//! Compares the evaluation after every change instead of recording each one, so
//! nothing that can be changed is forgotten.

use std::collections::BTreeSet;

use eframe::egui::{Context, Id};

use crate::evaluation::{Corrections, Details, Reference, ResponseRule, RoiNumber};
use crate::saved::ApplicationInput;

const MAX_STEPS: usize = 200;

/// Everything the user decides about a measurement.
#[derive(Debug, Clone, PartialEq)]
pub struct Decisions {
    pub inputs: Vec<ApplicationInput>,
    pub excluded: BTreeSet<RoiNumber>,
    pub corrections: Corrections,
    pub details: Details,
    pub rule: ResponseRule,
    pub reference: Reference,
}

impl Decisions {
    /// ROI to look at for this change: the only one left out or taken in,
    /// otherwise the one that was open.
    fn changed_roi(&self, other: &Self, focused: RoiNumber) -> RoiNumber {
        let mut rois = self.excluded.symmetric_difference(&other.excluded);
        match (rois.next(), rois.next()) {
            (Some(roi), None) => *roi,
            _ => focused,
        }
    }
}

#[derive(Debug)]
struct Step {
    decisions: Decisions,
    roi: RoiNumber,
}

#[derive(Debug)]
pub struct History {
    current: Decisions,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// Further changes belong to the last step, e.g. while typing.
    open: bool,
}

impl History {
    pub fn new(current: Decisions) -> Self {
        Self {
            current,
            undo: Vec::new(),
            redo: Vec::new(),
            open: false,
        }
    }

    /// Call after every possible change.
    pub fn track(&mut self, decisions: Decisions, focused: RoiNumber) {
        if decisions == self.current {
            return;
        }
        let roi = self.current.changed_roi(&decisions, focused);
        let before = std::mem::replace(&mut self.current, decisions);
        self.redo.clear();
        if !self.open {
            self.undo.push(Step {
                decisions: before,
                roi,
            });
            if self.undo.len() > MAX_STEPS {
                self.undo.remove(0);
            }
            self.open = true;
        }
    }

    /// The next change is a step of its own.
    pub fn end_step(&mut self) {
        self.open = false;
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// What to return to, and the ROI it is about.
    pub fn undo(&mut self) -> Option<(Decisions, RoiNumber)> {
        Self::step(&mut self.current, &mut self.undo, &mut self.redo)
    }

    pub fn redo(&mut self) -> Option<(Decisions, RoiNumber)> {
        Self::step(&mut self.current, &mut self.redo, &mut self.undo)
    }

    fn step(
        current: &mut Decisions,
        from: &mut Vec<Step>,
        to: &mut Vec<Step>,
    ) -> Option<(Decisions, RoiNumber)> {
        let Step { decisions, roi } = from.pop()?;
        let before = std::mem::replace(current, decisions.clone());
        to.push(Step {
            decisions: before,
            roi,
        });
        Some((decisions, roi))
    }
}

/// Finds out when typing in a field or dragging has ended.
#[derive(Debug, Default)]
pub struct Gesture {
    focused: Option<Id>,
}

impl Gesture {
    /// Whether nothing continues from here. Call once per frame, after the
    /// changes.
    pub fn has_ended(&mut self, ctx: &Context) -> bool {
        let focused = ctx.memory(|memory| memory.focused());
        let moved = std::mem::replace(&mut self.focused, focused) != focused;
        let held = focused.is_some() || ctx.input(|input| input.pointer.any_down());
        moved || !held
    }
}

#[cfg(test)]
#[path = "../tests/history.rs"]
mod tests;
