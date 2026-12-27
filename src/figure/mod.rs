//! Image of a signal for papers and talks. `svg` draws it; the PNG file
//! is rendered from the same drawing. Texts are English in every interface
//! language, like those of the Excel file.

mod scale_bar;
mod svg;

use std::path::Path;
use std::sync::{Arc, LazyLock};

use resvg::{tiny_skia, usvg};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::evaluation::Trace;

/// File extensions; the first one is the default.
pub const PNG_EXTENSION: &str = "png";
pub const SVG_EXTENSION: &str = "svg";
/// 300 dots per inch at the width of the drawing (180 mm, two columns of a
/// journal).
const PNG_WIDTH: f32 = 2126.0;
/// Sharp on usual screens.
const PREVIEW_WIDTH: f32 = 1500.0;

/// Parts of the image besides the signal and the applications.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub axes: bool,
    pub scale_bar: Option<ScaleBar>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScaleBar {
    pub minutes: f64,
    /// Of the signal, which is in percent of the baseline.
    pub percent: f64,
}

#[derive(Debug, Error)]
pub enum FigureError {
    #[error("the file has to end with .png or .svg")]
    UnknownFormat,
    #[error("the scale bar does not fit into the image")]
    ScaleBarSize,
    #[error("could not draw the image: {0}")]
    Draw(String),
    #[error("could not write the file: {0}")]
    Io(#[from] std::io::Error),
}

/// Saves the image in the format of the file extension.
pub fn save(trace: &Trace, style: Style, path: &Path) -> Result<(), FigureError> {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    // Build everything first, so that an error leaves an existing file as it is.
    let content = match extension.to_lowercase().as_str() {
        SVG_EXTENSION => svg::draw(trace, style)?.into_bytes(),
        PNG_EXTENSION => pixels(&svg::draw(trace, style)?, PNG_WIDTH)?
            .encode_png()
            .map_err(|error| FigureError::Draw(error.to_string()))?,
        _ => return Err(FigureError::UnknownFormat),
    };
    std::fs::write(path, content)?;
    Ok(())
}

/// Image as it will be saved, to show it before.
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    pub width: usize,
    pub height: usize,
    /// Red, green, blue and alpha of every pixel; nothing is transparent.
    pub rgba: Vec<u8>,
}

pub fn preview(trace: &Trace, style: Style) -> Result<Preview, FigureError> {
    let image = pixels(&svg::draw(trace, style)?, PREVIEW_WIDTH)?;
    Ok(Preview {
        width: image.width() as usize,
        height: image.height() as usize,
        rgba: image.take(),
    })
}

fn pixels(svg: &str, width: f32) -> Result<tiny_skia::Pixmap, FigureError> {
    let draw = |error: &dyn std::fmt::Display| FigureError::Draw(error.to_string());
    let font = usvg::FontdbResolver::new(|| Arc::clone(&FONTS));
    let resolvers = usvg::Resolvers {
        font: &font,
        ..usvg::Resolvers::default()
    };
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg, &options, &resolvers).map_err(|error| draw(&error))?;
    let scale = width / tree.size().width();
    let height = (tree.size().height() * scale).round() as u32;
    let mut image = tiny_skia::Pixmap::new(width as u32, height)
        .ok_or_else(|| draw(&"the image has no size"))?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut image.as_mut());
    Ok(image)
}

/// Searching the system takes long, and a preview needs them again and again.
static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| Arc::new(fonts()));

/// Fonts of the system, and one that is always there.
fn fonts() -> usvg::fontdb::Database {
    let mut fonts = usvg::fontdb::Database::new();
    fonts.load_font_data(epaint_default_fonts::UBUNTU_LIGHT.to_vec());
    let family = fonts
        .faces()
        .find_map(|face| face.families.first().map(|(name, _)| name.clone()));
    fonts.load_system_fonts();
    // Afterwards: on Linux loading them sets a family from the configuration of
    // the system, which may not be installed.
    if let Some(family) = family {
        fonts.set_sans_serif_family(family);
    }
    fonts
}

#[cfg(test)]
#[path = "../tests/figure.rs"]
mod tests;
