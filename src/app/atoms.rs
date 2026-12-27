//! Smallest building blocks.

use eframe::egui::{
    Align2, Button, Color32, Frame, Margin, Rect, Response, RichText, Role, Sense, Shape, Stroke,
    TextEdit, Ui, WidgetInfo, vec2,
};

use super::theme;
use crate::tr;

/// Text input that shows its label while it is empty; returns whether the text
/// changed.
pub fn text_input(ui: &mut Ui, label: &str, value: &mut String, width: f32) -> bool {
    labelled(ui, label, TextEdit::singleline(value).desired_width(width))
}

fn labelled(ui: &mut Ui, label: &str, input: TextEdit<'_>) -> bool {
    let input = input
        .hint_text(label)
        .margin(Margin::symmetric(8, 6))
        .clip_text(true);
    ui.add(input).on_hover_text(label).changed()
}

/// Input with a button at its end that opens a menu; returns both.
pub fn input_with_menu(
    ui: &mut Ui,
    label: &str,
    input: TextEdit<'_>,
    width: f32,
) -> (Response, Response) {
    let input = input
        .hint_text(label)
        .margin(Margin {
            right: theme::MENU_BUTTON_WIDTH as i8,
            ..Margin::symmetric(8, 6)
        })
        .clip_text(true)
        .desired_width(width);
    let input = ui.add(input).on_hover_text(label);
    let color = theme::palette(ui).weak_text;
    let menu = menu_button(ui, &input, input.rect, label, color);
    (input, menu)
}

/// Small arrow at the right end of a field.
pub fn menu_button(
    ui: &Ui,
    field: &Response,
    mut area: Rect,
    label: &str,
    color: Color32,
) -> Response {
    area.min.x = area.max.x - theme::MENU_BUTTON_WIDTH;
    let button = ui.interact(area, field.id.with("menu"), Sense::click());
    button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), label));
    let color = if button.hovered() || button.has_focus() {
        theme::palette(ui).focused
    } else {
        color
    };
    let center = area.center();
    let arrow = [vec2(-4.0, -2.0), vec2(4.0, -2.0), vec2(0.0, 3.0)];
    let arrow = arrow.map(|corner| center + corner).to_vec();
    ui.painter()
        .add(Shape::convex_polygon(arrow, color, Stroke::NONE));
    button.on_hover_text(tr!("presets.open"))
}

/// Input on the dark header with its label inside; with `menu` also the button
/// at its end.
pub fn header_input(
    ui: &mut Ui,
    label: String,
    value: &mut String,
    help: String,
    width: f32,
    menu: bool,
) -> (bool, Option<Response>) {
    let colors = theme::palette(ui);
    let margin = Margin::symmetric(10, 1);
    let menu_width = if menu { theme::MENU_BUTTON_WIDTH } else { 0.0 };
    let field = Frame::new()
        .fill(colors.header_field)
        .corner_radius(theme::CORNER_RADIUS)
        .inner_margin(margin);
    let field = field.show(ui, |ui| {
        ui.set_width(width - margin.sum().x);
        let content = ui.horizontal(|ui| {
            let line = ui.max_rect();
            let text = label.clone();
            let label = ui.label(RichText::new(label).color(colors.header_weak_text));
            let input = TextEdit::singleline(value)
                .frame(Frame::NONE)
                .margin(Margin::ZERO)
                .align(Align2::LEFT_CENTER)
                .text_color(colors.header_text)
                .hint_text(RichText::new("–").color(colors.header_weak_text))
                .desired_width(ui.available_width() - menu_width);
            let input = ui.add(input).labelled_by(label.id);
            let area = Rect::from_x_y_ranges(line.x_range(), input.rect.y_range());
            let color = colors.header_weak_text;
            let menu = menu.then(|| menu_button(ui, &input, area, &text, color));
            (input.changed(), menu)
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
