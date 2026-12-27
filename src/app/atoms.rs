//! Smallest building blocks.

use eframe::egui::{RichText, TextEdit, Ui};

use super::theme;

/// Text input with its label; returns whether the text changed.
pub fn frame_input(ui: &mut Ui, label: String, value: &mut String) -> bool {
    let label = ui.label(label);
    ui.add(TextEdit::singleline(value).desired_width(theme::FRAME_INPUT_WIDTH))
        .labelled_by(label.id)
        .changed()
}

pub fn error_text(ui: &mut Ui, text: String) {
    ui.label(RichText::new(text).color(theme::error_color(ui)));
}

/// Line between two sections of the page.
pub fn section_separator(ui: &mut Ui) {
    ui.add_space(theme::SECTION_SPACING);
    ui.separator();
    ui.add_space(theme::SECTION_SPACING);
}
