//! Design tokens for the light and the dark mode, and their use in egui.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Rangef, RichText, Stroke,
    TextStyle, Theme, Ui, Visuals, style::WidgetVisuals, vec2,
};

pub const WINDOW_SIZE: [f32; 2] = [1280.0, 860.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [760.0, 520.0];
pub const PAGE_MARGIN: i8 = 22;
pub const SECTION_SPACING: f32 = 12.0;
pub const CORNER_RADIUS: u8 = 6;

/// The fields of the header share its width up to this one.
pub const HEADER_FIELD_WIDTH: f32 = 320.0;
pub const ROI_LIST_WIDTH: f32 = 248.0;
pub const ROI_ROW_HEIGHT: f32 = 28.0;
pub const START_LIST_WIDTH: f32 = 400.0;
pub const TABLES_WIDTH: f32 = 390.0;
/// Application cards share a line as long as each has this width.
pub const CARD_WIDTH: f32 = 300.0;
/// Arrow at the end of a field with own texts.
pub const MENU_BUTTON_WIDTH: f32 = 24.0;
pub const MENU_WIDTH: f32 = 240.0;
/// Longer menus scroll.
pub const MENU_HEIGHT: f32 = 400.0;
pub const REASON_WIDTH: f32 = 210.0;
pub const ROW_INPUT_WIDTH: f32 = 54.0;
pub const METER_HEIGHT: f32 = 7.0;

pub const CHART_HEIGHT: std::ops::RangeInclusive<f32> = 220.0..=460.0;
/// Below the chart: applications and their results.
pub const BELOW_CHART: f32 = 388.0;
/// Distance of the lines at which their numbers start to show and are full.
pub const LABEL_SPACING: Rangef = Rangef {
    min: 14.0,
    max: 20.0,
};
/// Names of the applications above the chart.
pub const NAMES_HEIGHT: f32 = 24.0;
pub const ROI_LINE_WIDTH: f32 = 1.0;
pub const MEAN_LINE_WIDTH: f32 = 2.5;
pub const FOCUSED_LINE_WIDTH: f32 = 2.0;
pub const EDGE_WIDTH: f32 = 2.5;
pub const PEAK_MARKER_RADIUS: f32 = 6.0;
/// Distance in which the pointer takes an edge of an application.
pub const GRIP_DISTANCE: f32 = 6.0;
/// Horizontal distance in which a click finds a peak.
pub const PEAK_CLICK_DISTANCE: f32 = 10.0;

pub const BODY_SIZE: f32 = 14.0;
const SMALL_SIZE: f32 = 12.5;
const HEADING_SIZE: f32 = 20.0;
pub const TITLE_SIZE: f32 = 26.0;
pub const DISPLAY_SIZE: f32 = 38.0;

/// Colours of one mode. Orange always means the ROI the user looks at, blue
/// the mean and the applications.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub page: Color32,
    pub side: Color32,
    pub plot: Color32,
    pub text: Color32,
    pub weak_text: Color32,
    pub line: Color32,
    pub grid: Color32,
    pub hovered: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub focused: Color32,
    pub focused_text: Color32,
    pub error: Color32,
    pub others: Color32,
    pub base_rows: Color32,
    pub peak_rows: Color32,
    pub meter: Color32,
    pub header: Color32,
    pub header_field: Color32,
    pub header_text: Color32,
    pub header_weak_text: Color32,
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub const LIGHT: Palette = Palette {
    page: hex(0xffffff),
    side: hex(0xeef3f4),
    plot: hex(0xf8fafb),
    text: hex(0x13252d),
    weak_text: hex(0x52666f),
    line: hex(0xb9c9cf),
    grid: hex(0xb0bec4),
    hovered: hex(0xdfe8ea),
    accent: hex(0x0b4f6c),
    on_accent: hex(0xffffff),
    focused: hex(0xd4501e),
    focused_text: hex(0xa83a10),
    error: hex(0xb31b1b),
    others: hex(0xb4c0c5),
    base_rows: hex(0xe6ebed),
    peak_rows: hex(0xcfe3ec),
    meter: hex(0xd3dfe3),
    header: hex(0x0b3344),
    header_field: hex(0x17475b),
    header_text: hex(0xffffff),
    header_weak_text: hex(0xbcd6e0),
};

pub const DARK: Palette = Palette {
    page: hex(0x0f1b21),
    side: hex(0x14252d),
    plot: hex(0x0b151a),
    text: hex(0xe6eef1),
    weak_text: hex(0x9fb3bc),
    line: hex(0x3d545f),
    grid: hex(0x455a65),
    hovered: hex(0x203742),
    accent: hex(0x6fbdde),
    on_accent: hex(0x06212c),
    focused: hex(0xf07a4a),
    focused_text: hex(0xffa17a),
    error: hex(0xff8f8f),
    others: hex(0x465a64),
    base_rows: hex(0x18272e),
    peak_rows: hex(0x173848),
    meter: hex(0x263e49),
    header: hex(0x082836),
    header_field: hex(0x154154),
    header_text: hex(0xffffff),
    header_weak_text: hex(0xbcd6e0),
};

pub fn palette(ui: &Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// Text that stands out by its weight, where the system has such a font.
pub fn strong(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, strong_family()))
}

pub fn strong_body(text: impl Into<String>) -> RichText {
    strong(text, BODY_SIZE)
}

pub fn strong_family() -> FontFamily {
    FontFamily::Name("strong".into())
}

/// Sets fonts, sizes and colours of both modes.
pub fn install(ctx: &Context) {
    ctx.set_fonts(fonts());
    for (theme, palette) in [(Theme::Light, LIGHT), (Theme::Dark, DARK)] {
        ctx.style_mut_of(theme, |style| {
            style.visuals = visuals(theme, &palette);
            style.spacing.item_spacing = vec2(8.0, 8.0);
            style.spacing.button_padding = vec2(12.0, 6.0);
            style.spacing.interact_size.y = 30.0;
            style.spacing.icon_width = 17.0;
            style.spacing.icon_width_inner = 11.0;
            let sizes = [
                (TextStyle::Body, BODY_SIZE),
                (TextStyle::Button, BODY_SIZE),
                (TextStyle::Small, SMALL_SIZE),
            ];
            for (text_style, size) in sizes {
                let font = FontId::proportional(size);
                style.text_styles.insert(text_style, font);
            }
            let heading = FontId::new(HEADING_SIZE, strong_family());
            style.text_styles.insert(TextStyle::Heading, heading);
        });
    }
}

fn visuals(theme: Theme, colors: &Palette) -> Visuals {
    let mut visuals = theme.default_visuals();
    visuals.panel_fill = colors.page;
    visuals.window_fill = colors.page;
    visuals.window_stroke = Stroke::new(1.0, colors.line);
    visuals.extreme_bg_color = colors.plot;
    visuals.text_edit_bg_color = Some(colors.page);
    visuals.faint_bg_color = colors.side;
    visuals.weak_text_color = Some(colors.weak_text);
    visuals.hyperlink_color = colors.accent;
    visuals.error_fg_color = colors.error;
    visuals.selection.bg_fill = colors.accent;
    visuals.selection.stroke = Stroke::new(1.0, colors.on_accent);
    let widget = |state: &mut WidgetVisuals, fill: Color32, line: Color32| {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, line);
        state.fg_stroke = Stroke::new(1.5, colors.text);
        state.corner_radius = CORNER_RADIUS.into();
        state.expansion = 0.0;
    };
    let widgets = &mut visuals.widgets;
    widget(&mut widgets.noninteractive, colors.page, colors.line);
    widget(&mut widgets.inactive, colors.page, colors.line);
    widget(&mut widgets.hovered, colors.hovered, colors.accent);
    widget(&mut widgets.active, colors.hovered, colors.accent);
    widget(&mut widgets.open, colors.hovered, colors.accent);
    visuals
}

/// The fonts of Windows, which have a bold weight and digits of equal width;
/// elsewhere those of egui.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let mut family = |file: &str| {
        let mut names = fallback.clone();
        if let Some(data) = windows_font(file) {
            fonts.font_data.insert(file.to_owned(), Arc::new(data));
            names.insert(0, file.to_owned());
        }
        names
    };
    let (regular, bold) = (family("segoeui.ttf"), family("seguisb.ttf"));
    fonts.families.insert(FontFamily::Proportional, regular);
    fonts.families.insert(strong_family(), bold);
    fonts
}

fn windows_font(file: &str) -> Option<FontData> {
    let directory = PathBuf::from(std::env::var_os("SystemRoot")?).join("Fonts");
    std::fs::read(directory.join(file))
        .ok()
        .map(FontData::from_owned)
}

#[cfg(test)]
#[path = "../tests/theme.rs"]
mod tests;
