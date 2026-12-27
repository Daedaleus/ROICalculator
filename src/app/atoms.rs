//! Smallest building blocks.

use eframe::egui::{RichText, TextEdit, Ui, vec2};

use super::theme;

/// Text input with its label; returns whether the text changed.
pub fn text_input(ui: &mut Ui, label: String, value: &mut String, width: f32) -> bool {
    let label = ui.label(label);
    // Minimum as well: a grid would otherwise shrink the input to its column.
    ui.add(
        TextEdit::singleline(value)
            .desired_width(width)
            .min_size(vec2(width, 0.0)),
    )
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
