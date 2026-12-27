use super::*;

/// Contrast ratio after WCAG 2.
fn contrast(a: Color32, b: Color32) -> f32 {
    let luminance = |color: Color32| {
        let [r, g, b, _] = color.to_array().map(|part| {
            let part = f32::from(part) / 255.0;
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn texts_and_lines_are_readable_in_both_modes() {
    for (name, c) in [("light", LIGHT), ("dark", DARK)] {
        let texts = [
            (c.text, c.page),
            (c.text, c.side),
            (c.text, c.hovered),
            (c.weak_text, c.page),
            (c.weak_text, c.side),
            (c.weak_text, c.plot),
            (c.accent, c.page),
            (c.accent, c.side),
            (c.on_accent, c.accent),
            (c.focused_text, c.page),
            (c.error, c.page),
            (c.error, c.side),
            (c.header_text, c.header_field),
            (c.header_weak_text, c.header),
            (c.header_weak_text, c.header_field),
        ];
        for (index, (text, ground)) in texts.into_iter().enumerate() {
            let ratio = contrast(text, ground);
            assert!(ratio >= 4.5, "{name}, text {index}: {ratio:.2}");
        }
        for (index, line) in [c.focused, c.accent].into_iter().enumerate() {
            for ground in [c.plot, c.base_rows, c.peak_rows] {
                let ratio = contrast(line, ground);
                assert!(ratio >= 3.0, "{name}, line {index}: {ratio:.2}");
            }
        }
    }
}
