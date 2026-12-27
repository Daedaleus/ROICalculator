use super::*;
use crate::figure::{Style, svg};
use crate::testutil::{measurement, report};

const BAR: ScaleBar = ScaleBar {
    minutes: 1.0,
    percent: 100.0,
};

fn trace() -> Trace {
    Trace::mean(&measurement(), &report()).unwrap()
}

/// One unit per second and per percent.
fn scales() -> (Scale, Scale) {
    (
        Scale::new(0.0..=1000.0, 0.0, 1000.0),
        Scale::new(0.0..=300.0, 300.0, 0.0),
    )
}

fn points(value: impl Fn(usize) -> f64) -> Vec<TracePoint> {
    let point = |row: usize| TracePoint {
        row,
        position: row as f64,
        mean: value(row),
        error: None,
    };
    (0..=1000).map(point).collect()
}

fn layout(bar: ScaleBar) -> Result<Layout, FigureError> {
    let (x, y) = scales();
    Layout::new(bar, &trace(), &x, &y)
}

#[test]
fn lines_have_the_length_of_their_values() {
    let layout = layout(BAR).unwrap();
    assert_eq!((layout.bar_width, layout.bar_height), (60.0, 100.0));
    let place = Place {
        x: 100.0,
        free: 200.0,
    };
    let parts = layout.draw(place, 0.0);
    // 60 s to the left of the vertical line, 100 % high.
    assert!(
        parts[0].contains("M172.00 39.00V139.00H112.00"),
        "{}",
        parts[0]
    );
    assert!(parts[1].contains(">100 %<") && parts[2].contains(">1 min<"));
}

#[test]
fn labels_of_the_time() {
    assert_eq!(time_label(5.0), "5 min");
    assert_eq!(time_label(2.5), "2.5 min");
    assert_eq!(time_label(0.5), "30 s");
}

#[test]
fn does_not_cover_the_signal() {
    let (x, y) = scales();
    let layout = layout(BAR).unwrap();
    let width = layout.width();
    // Free only on the left of row 500.
    let signal = points(|row| if row < 500 { 50.0 } else { 280.0 });
    let place = layout.place(&signal, &x, &y, 800.0);
    assert_eq!(layout.missing(place), 0.0);
    assert!(place.x + width < 500.0 && place.x + width > 480.0);
    // Nowhere free: the drawing gets higher.
    let place = layout.place(&points(|_| 280.0), &x, &y, 800.0);
    assert_eq!(layout.missing(place), layout.height() - 20.0);
}

#[test]
fn is_before_the_first_application() {
    let y = scales().1;
    let mut trace = trace();
    let fits = |trace: &Trace| {
        let x = Scale::new(0.0..=1000.0, 0.0, 1000.0);
        let (layout, x) = with_space(BAR, trace, x, &y).unwrap();
        let end = first_start(trace, &x);
        let place = layout.place(&trace.points, &x, &y, end);
        assert!(place.x >= -1e-9 && place.x + layout.width() <= end + 1e-9);
        // Still the right length after the extension.
        assert!((layout.bar_width - x.length(60.0)).abs() < 1e-9);
        x.at(0.0)
    };
    trace.spans[0].start = 500.0;
    trace.spans[1].start = 700.0;
    assert_eq!(fits(&trace), 0.0, "enough space");
    // The order of the applications does not matter.
    trace.spans[1].start = 20.0;
    assert!(fits(&trace) > 40.0, "the drawing starts earlier");
}

#[test]
fn has_to_fit_into_the_drawing() {
    let rejected = |minutes, percent| {
        let error = layout(ScaleBar { minutes, percent }).err();
        matches!(error, Some(FigureError::ScaleBarSize))
    };
    assert!(rejected(20.0, 100.0));
    assert!(rejected(1.0, 400.0));
    assert!(rejected(0.0, 100.0));
}

#[test]
fn time_needs_times() {
    let mut trace = trace();
    trace.axis = TraceAxis::Rows;
    let style = Style {
        axes: false,
        scale_bar: Some(BAR),
    };
    let svg = svg::draw(&trace, style).unwrap();
    assert!(svg.contains(">100 %<") && !svg.contains("min<"));
}
