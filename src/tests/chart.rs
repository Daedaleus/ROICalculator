use eframe::egui::{Context, CursorIcon, Event, Modifiers, PointerButton, RawInput, Rect, vec2};
use egui_plot::PlotBounds;

use super::*;
use crate::testutil::{measurement, roi, rows, times, values};

const APPLICATION: ApplicationNumber = ApplicationNumber(1);
const LAST_ROW: usize = 100;

/// Chart in a window without a screen, controlled with a pointer.
struct Page {
    ctx: Context,
    chart: Chart,
    rows: RowRange,
    placing: Option<ApplicationNumber>,
    time: f64,
}

impl Page {
    fn new() -> Self {
        let ctx = Context::default();
        theme::install(&ctx);
        let mut page = Self {
            ctx,
            chart: Chart::new(&measurement(), &BTreeSet::new()),
            rows: rows(60, 80),
            placing: None,
            time: 0.0,
        };
        // Sizes are known after the first frames.
        for _ in 0..3 {
            page.frame(vec![]);
        }
        page
    }

    fn frame(&mut self, events: Vec<Event>) -> (Option<ChartEvent>, CursorIcon) {
        self.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 400.0))),
            time: Some(self.time),
            events,
            ..RawInput::default()
        };
        let mut event = None;
        let output = self.ctx.run_ui(input, |ui| {
            let applications = [(APPLICATION, self.rows)];
            let view = View {
                applications: &applications,
                names: &["Substance A".to_owned()],
                last_row: LAST_ROW,
                times: &times(LAST_ROW),
                focused: None,
                placing: self.placing,
                visible: Visible {
                    others: true,
                    mean: true,
                },
                height: 300.0,
            };
            event = self.chart.show(ui, &view);
        });
        let cursor = output.platform_output.cursor_icon;
        output.drop_without_applying_deltas();
        (event, cursor)
    }

    fn point(&mut self, x: f32) -> (Option<ChartEvent>, CursorIcon) {
        self.frame(vec![Event::PointerMoved(Pos2::new(x, 100.0))])
    }

    fn button(&mut self, x: f32, pressed: bool) -> Option<ChartEvent> {
        self.frame(vec![Event::PointerButton {
            pos: Pos2::new(x, 100.0),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::default(),
        }])
        .0
    }

    /// Positions at which an edge can be taken, without those next to them.
    fn grips(&mut self) -> Vec<f32> {
        let mut grips: Vec<f32> = Vec::new();
        for x in (0..800).step_by(2).map(|x| x as f32) {
            self.point(x);
            let (_, cursor) = self.point(x);
            let is_new = grips.last().is_none_or(|last| x - last > 20.0);
            if cursor == CursorIcon::ResizeHorizontal && is_new {
                grips.push(x);
            }
        }
        grips
    }

    fn drag(&mut self, from: f32, to: f32) -> Option<ChartEvent> {
        self.point(from);
        self.point(from);
        self.button(from, true);
        self.point((from + to) / 2.0);
        let (event, _) = self.point(to);
        self.button(to, false);
        event
    }
}

#[test]
fn edges_can_be_dragged() {
    let mut page = Page::new();
    let grips = page.grips();
    let [start, end] = grips[..] else {
        panic!("start and end expected: {grips:?}");
    };
    // The distance of both edges is 21 rows.
    let ten_rows = (end - start) / 21.0 * 10.0;
    let Some(ChartEvent::Rows(APPLICATION, moved)) = page.drag(start, start + ten_rows) else {
        panic!("moved start expected");
    };
    assert!((69..=71).contains(&moved.start()), "{moved:?}");
    assert_eq!(moved.end(), 80);

    let Some(ChartEvent::Rows(APPLICATION, moved)) = page.drag(end, end + 1000.0) else {
        panic!("moved end expected");
    };
    assert_eq!((moved.start(), moved.end()), (60, LAST_ROW));
}

#[test]
fn dragging_elsewhere_changes_nothing() {
    let mut page = Page::new();
    let start = page.grips()[0];
    assert_eq!(page.drag(start - 100.0, start - 50.0), None);
    // The view must not move with the pointer.
    assert_eq!(page.grips()[0], start);
}

#[test]
fn a_new_range_is_dragged_in_one_go() {
    let mut page = Page::new();
    let grips = page.grips();
    let (start, row_width) = (grips[0], (grips[1] - grips[0]) / 21.0);
    page.placing = Some(APPLICATION);

    // Over the old edge, which must not be taken.
    let (from, to) = (start - 10.0 * row_width, start + 5.0 * row_width);
    page.point(from);
    page.button(from, true);
    page.point(start);
    let (event, cursor) = page.point(to);
    let Some(ChartEvent::Rows(APPLICATION, dragged)) = event else {
        panic!("new range expected: {event:?}");
    };
    assert!((49..=51).contains(&dragged.start()), "{dragged:?}");
    assert!((64..=66).contains(&dragged.end()), "{dragged:?}");
    assert_eq!(cursor, CursorIcon::Crosshair);
    assert_eq!(page.button(to, false), Some(ChartEvent::PlacingEnded));
}

#[test]
fn a_click_sets_a_range_of_usual_length() {
    let mut page = Page::new();
    let start = page.grips()[0];
    page.placing = Some(APPLICATION);
    page.point(start);
    page.button(start, true);
    let Some(ChartEvent::Placed(rows)) = page.button(start, false) else {
        panic!("new range expected");
    };
    assert!((59..=61).contains(&rows.start()), "{rows:?}");
    assert_eq!(rows.end(), LAST_ROW, "limited by the table");
}

#[test]
fn a_click_near_the_line_finds_the_peak() {
    let roi = roi(1, &values(LAST_ROW, &[(65, 30.0), (75, 20.0)]));
    let bounds = PlotBounds::from_min_max([0.0, 0.0], [100.0, 40.0]);
    // 8 points per row, 10 per unit of the signal.
    let frame = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 400.0));
    let transform = PlotTransform::new(frame, bounds, false);
    let click = |row: f64, value: f64| {
        let pointer = transform.position_from_point(&PlotPoint::new(row, value));
        peak_at(pointer, &transform, &[(APPLICATION, rows(60, 80))], &roi)
    };
    let peak = |row| Some(ChartEvent::Peak(APPLICATION, row));
    assert_eq!(click(65.0, 30.0), peak(65));
    assert_eq!(click(76.0, 19.0), peak(75), "next to the peak");
    assert_eq!(click(65.0, 10.0), None, "too far below");
    assert_eq!(click(50.0, 10.0), None, "outside of the application");
}

#[test]
fn sparklines_keep_every_peak_and_flatten_noise() {
    let height = |sparkline: &Sparkline| {
        let ys = sparkline.0.iter().map(|point| point.y);
        1.0 - ys.fold(1.0, f32::min)
    };
    let peak = Sparkline::new(&roi(1, &values(1000, &[(503, 30.0)])));
    assert!(peak.0.len() <= Sparkline::POINTS);
    assert_eq!(height(&peak), 1.0, "a single row is enough");
    assert!(peak.0.iter().all(|point| (0.0..=1.0).contains(&point.x)));

    let noise = Sparkline::new(&roi(1, &values(1000, &[(503, 10.3)])));
    assert!(height(&noise) < 0.2, "{}", height(&noise));
    assert!(Sparkline::new(&roi(1, &[])).0.is_empty());
}

#[test]
fn rows_are_named_with_their_time() {
    let times = TimeAxis::new(vec![Some(0.0), Some(2.99998), Some(4.5), None]);
    assert_eq!(row_text(2.0, &times), "Zeile 2\n0 s");
    assert_eq!(row_text(3.0, &times), "Zeile 3\n3 s");
    assert_eq!(row_text(4.0, &times), "Zeile 4\n4.5 s");
    assert_eq!(row_text(5.0, &times), "Zeile 5", "no time in the table");
    assert_eq!(row_text(0.0, &times), "Zeile 0", "before the first row");
    assert_eq!(row_text(2.5, &times), "", "between two rows");
}
