//! Smallest building blocks.

use eframe::egui::{
    Align2, Button, FontId, Frame, Margin, Rect, Response, RichText, Role, Sense, TextEdit, Ui,
    WidgetInfo, vec2,
};

use super::theme;

/// Text input that shows its label while it is empty; returns whether the text
/// changed.
pub fn text_input(ui: &mut Ui, label: &str, value: &mut String, width: f32) -> bool {
    labelled(ui, label, TextEdit::singleline(value).desired_width(width))
}

/// Like [`text_input`], in the weight of a heading.
pub fn strong_input(ui: &mut Ui, label: &str, value: &mut String, width: f32) -> bool {
    let font = FontId::new(theme::BODY_SIZE, theme::strong_family());
    let input = TextEdit::singleline(value).font(font);
    labelled(ui, label, input.desired_width(width))
}

fn labelled(ui: &mut Ui, label: &str, input: TextEdit<'_>) -> bool {
    let input = input
        .hint_text(label)
        .margin(Margin::symmetric(8, 6))
        .clip_text(true);
    ui.add(input).on_hover_text(label).changed()
}

/// Input on the dark header with its label inside.
pub fn header_input(
    ui: &mut Ui,
    label: String,
    value: &mut String,
    help: String,
    width: f32,
) -> bool {
    let colors = theme::palette(ui);
    let margin = Margin::symmetric(10, 1);
    let field = Frame::new()
        .fill(colors.header_field)
        .corner_radius(theme::CORNER_RADIUS)
        .inner_margin(margin);
    let field = field.show(ui, |ui| {
        ui.set_width(width - margin.sum().x);
        let content = ui.horizontal(|ui| {
            let label = ui.label(RichText::new(label).color(colors.header_weak_text));
            let input = TextEdit::singleline(value)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .align(Align2::LEFT_CENTER)
                .text_color(colors.header_text)
                .hint_text(RichText::new("–").color(colors.header_weak_text))
                .desired_width(ui.available_width());
            ui.add(input).labelled_by(label.id).changed()
        });
        content.inner
    });
    field.response.on_hover_text(help);
    field.inner
}

/// Button for the most important action of a place.
pub fn primary_button(ui: &Ui, text: String) -> Button<'static> {
    let colors = theme::palette(ui);
    Button::new(theme::strong_body(text).color(colors.on_accent)).fill(colors.accent)
}

pub fn weak_text(ui: &mut Ui, text: String) -> Response {
    ui.label(RichText::new(text).color(theme::palette(ui).weak_text))
}

pub fn error_text(ui: &mut Ui, text: String) {
    ui.label(RichText::new(text).color(theme::palette(ui).error));
}

/// Filled part of a line; `share` from 0 to 1.
pub fn meter(ui: &mut Ui, share: f32, width: f32) {
    let colors = theme::palette(ui);
    let size = vec2(width, theme::METER_HEIGHT);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = theme::METER_HEIGHT / 2.0;
    ui.painter().rect_filled(area, radius, colors.meter);
    let filled = vec2(size.x * share.clamp(0.0, 1.0), size.y);
    let filled = Rect::from_min_size(area.min, filled);
    ui.painter().rect_filled(filled, radius, colors.accent);
    response.widget_info(|| WidgetInfo::new(Role::ProgressIndicator));
}
