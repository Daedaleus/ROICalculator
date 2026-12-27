use super::*;
use crate::testutil::{measurement, report};

fn saved(name: &str) -> Result<Vec<u8>, FigureError> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(name);
    let trace = Trace::mean(&measurement(), &report()).unwrap();
    let style = Style {
        axes: true,
        scale_bar: None,
    };
    save(&trace, style, &path)?;
    Ok(std::fs::read(path).unwrap())
}

#[test]
fn extension_chooses_the_format() {
    assert!(saved("graph.svg").unwrap().starts_with(b"<svg"));
    let png = image::load_from_memory(&saved("graph.PNG").unwrap()).unwrap();
    assert_eq!(png.width(), 2126);
    assert!(matches!(
        saved("graph.xlsx"),
        Err(FigureError::UnknownFormat)
    ));
}

#[test]
fn preview_has_the_shape_of_the_saved_image() {
    let trace = Trace::mean(&measurement(), &report()).unwrap();
    let style = Style {
        axes: true,
        scale_bar: None,
    };
    let preview = preview(&trace, style).unwrap();
    assert_eq!(preview.rgba.len(), 4 * preview.width * preview.height);
    let saved = image::load_from_memory(&saved("graph.png").unwrap()).unwrap();
    let shape = |width: f64, height: f64| width / height;
    let saved = shape(saved.width().into(), saved.height().into());
    assert!((shape(preview.width as f64, preview.height as f64) - saved).abs() < 0.01);
    assert!(preview.rgba.chunks(4).all(|pixel| pixel[3] == 255));
}

/// Without a font all texts would be missing in the image.
#[test]
fn texts_are_drawn_without_fonts_of_the_system() {
    let text = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"90\" height=\"30\">\
                <text y=\"20\" font-family=\"Missing, sans-serif\">ΔF/F0</text></svg>";
    let image = pixels(text, 90.0).unwrap();
    assert!(image.pixels().iter().any(|pixel| pixel.alpha() > 0));
}

#[test]
fn errors_are_reported() {
    assert!(matches!(pixels("no svg", 90.0), Err(FigureError::Draw(_))));
    assert!(matches!(
        saved("missing/graph.svg"),
        Err(FigureError::Io(_))
    ));
}
