use super::*;
use crate::evaluation::RoiNumber;
use crate::testutil::{measurement, report};

const AXES: Style = Style {
    axes: true,
    scale_bar: None,
};

fn trace() -> Trace {
    Trace::mean(&measurement(), &report()).unwrap()
}

fn labels(values: RangeInclusive<f64>) -> Vec<String> {
    ticks(&values).into_iter().map(|(_, label)| label).collect()
}

#[test]
fn ticks_are_round_numbers() {
    assert_eq!(labels(-12.0..=95.0), ["0", "20", "40", "60", "80"]);
    assert_eq!(
        labels(-0.1..=0.1),
        ["\u{2212}0.10", "\u{2212}0.05", "0.00", "0.05", "0.10"]
    );
    assert_eq!(labels(0.0..=1200.0).last().unwrap(), "1200");
}

#[test]
fn drawing_names_axes_and_applications() {
    let svg = draw(&trace(), AXES).unwrap();
    for text in [
        "Time (s)",
        "Mean ± SEM, n = 2 cells",
        "Substance A",
        "Application 2",
    ] {
        assert!(svg.contains(&format!(">{text}</text>")), "{text}");
    }
    let mut trace = trace();
    trace.axis = TraceAxis::Rows;
    trace.rois = 1;
    let svg = draw(&trace, AXES).unwrap();
    assert!(svg.contains("Row of the table") && svg.contains(">n = 1 cell<"));
}

#[test]
fn names_are_escaped() {
    let mut trace = trace();
    trace.spans[0].name = "A < B & C\u{1}".into();
    assert!(
        draw(&trace, AXES)
            .unwrap()
            .contains(">A &lt; B &amp; C</text>")
    );
}

#[test]
fn names_do_not_touch() {
    let span = |name: &str, start, end| TraceSpan {
        name: name.into(),
        start,
        end,
    };
    let scale = Scale::new(0.0..=100.0, 0.0, WIDTH);
    let spans = [
        span("a very long name", 40.0, 42.0),
        span("another long name", 45.0, 47.0),
        span("far", 90.0, 95.0),
    ];
    let bars = bars(&spans, &scale);
    let levels: Vec<usize> = bars.iter().map(|bar| bar.level).collect();
    assert_eq!(levels, [0, 1, 0]);

    let edge = [span("a name at the left edge", 0.0, 1.0)];
    let half = 0.5 * LETTER_WIDTH * 23.0;
    assert_eq!(super::bars(&edge, &scale)[0].label, half);
}

#[test]
fn missing_rows_interrupt_the_lines() {
    let point = |row: usize, error| TracePoint {
        row,
        position: row as f64,
        mean: 1.0,
        error,
    };
    let points = [
        point(1, Some(1.0)),
        point(2, Some(1.0)),
        point(4, Some(1.0)),
        point(5, None),
    ];
    let scale = || Scale::new(0.0..=10.0, 0.0, 10.0);
    assert_eq!(
        mean_line(&points, &scale(), &scale()),
        "M1.00 1.00L2.00 1.00M4.00 1.00L5.00 1.00"
    );
    let band = band(&points, &scale(), &scale());
    assert_eq!(
        band,
        "M1.00 2.00L2.00 2.00L2.00 0.00L1.00 0.00ZM4.00 2.00L4.00 0.00Z"
    );
}

#[test]
fn a_flat_signal_has_a_range() {
    assert_eq!(value_range(&[]), -1.0..=1.0);
}

#[test]
fn axes_can_be_left_out() {
    let style = Style {
        axes: false,
        ..AXES
    };
    let svg = draw(&trace(), style).unwrap();
    assert!(!svg.contains("Time (s)") && !svg.contains("ΔF/F"));
    assert!(svg.contains("Substance A") && svg.contains("n = 2 cells"));
    let single = Trace::single(&measurement(), &report(), RoiNumber(1)).unwrap();
    assert!(!draw(&single, style).unwrap().contains("ROI 1"));
    assert!(draw(&single, AXES).unwrap().contains(">ROI 1<"));
}
