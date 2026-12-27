use super::*;

const TITLES: [&str; 1] = ["Substance A"];

fn block(name: &str, animal: &str, slice: &str, first_row: u32, amplitudes: &[f64]) -> Block {
    Block {
        measurement: name.into(),
        labels: Labels {
            animal: animal.into(),
            slice: slice.into(),
            ..Labels::default()
        },
        first_row,
        last_row: first_row + amplitudes.len() as u32 - 1,
        applications: vec![Values {
            amplitudes: amplitudes.to_vec(),
            aucs: amplitudes.iter().map(|value| 10.0 * value).collect(),
        }],
    }
}

fn cells(blocks: &[Block]) -> Vec<Cell> {
    summary_cells(&TITLES.map(String::from), blocks, "Results")
}

/// Text, number or result of a formula; empty without a cell.
fn shown(cells: &[Cell], row: u32, column: u16) -> String {
    let mut found = cells.iter().filter(|c| (c.row, c.column) == (row, column));
    let text = found.next().map(|cell| match &cell.content {
        Content::Text(text) => text.clone(),
        Content::Number(number) => number.to_string(),
        Content::Formula { result, .. } => result.to_string(),
    });
    assert!(found.next().is_none(), "two cells at {row}, {column}");
    text.unwrap_or_default()
}

fn row(cells: &[Cell], row: u32, columns: std::ops::Range<u16>) -> Vec<String> {
    columns.map(|column| shown(cells, row, column)).collect()
}

fn formula(cells: &[Cell], row: u32, column: u16) -> &str {
    let cell = cells.iter().find(|c| (c.row, c.column) == (row, column));
    match &cell.unwrap().content {
        Content::Formula { text, .. } => text,
        other => panic!("formula expected, found {other:?}"),
    }
}

/// Two measurements of one slice, another slice of the same animal and a
/// second animal.
fn blocks() -> [Block; 4] {
    [
        block("a", "M1", "1", 2, &[0.0, 30.0]),
        block("b", "m1 ", "1", 4, &[60.0]),
        block("c", "M1", "2", 5, &[50.0, 50.0]),
        block("d", "M2", "1", 7, &[80.0]),
    ]
}

#[test]
fn every_level_has_its_own_n() {
    let cells = cells(&blocks());
    assert_eq!(row(&cells, 0, 0..10), STATISTICS_HEADER);
    // Cells: 0, 30, 60, 50, 50, 80; slices: 30, 50, 80; animals: 40, 80.
    assert_eq!(row(&cells, 1, 0..4), ["Substance A", "Cells", "6", "45"]);
    assert_eq!(shown(&cells, 2, 2), "3");
    let slices: f64 = shown(&cells, 2, 3).parse().unwrap();
    assert!((slices - 160.0 / 3.0).abs() < 1e-9);
    assert_eq!(row(&cells, 3, 1..4), ["Animals", "2", "60"]);
    let error: f64 = shown(&cells, 3, 5).parse().unwrap();
    assert!((error - 20.0).abs() < 1e-9);
    assert_eq!(shown(&cells, 3, 6), "600", "mean AUC");
}

#[test]
fn cells_without_response_count_as_zero() {
    let cells = cells(&blocks());
    let responding: f64 = shown(&cells, 1, 9).parse().unwrap();
    assert!((responding - 500.0 / 6.0).abs() < 1e-9);
    // First slice: (0 + 30 + 60) / 3.
    assert_eq!(row(&cells, 7, 0..5), ["M1", "1", "3", "30", "300"]);
}

#[test]
fn groups_are_listed_with_their_means() {
    let cells = cells(&blocks());
    assert_eq!(
        row(&cells, 6, 0..4),
        ["Animal", "Slice", "Cells", "norm Amp"]
    );
    assert_eq!(row(&cells, 8, 0..4), ["M1", "2", "2", "50"]);
    assert_eq!(row(&cells, 9, 0..4), ["M2", "1", "1", "80"]);
    assert_eq!(row(&cells, 10, 0..4), ["", "", "", ""]);
    assert_eq!(row(&cells, 12, 0..4), ["Animal", "", "Slices", "norm Amp"]);
    assert_eq!(row(&cells, 13, 0..4), ["M1", "", "2", "40"]);
    assert_eq!(row(&cells, 14, 0..4), ["M2", "", "1", "80"]);
}

#[test]
fn formulas_refer_to_the_results() {
    let cells = cells(&blocks());
    assert_eq!(
        formula(&cells, 7, 3),
        "AVERAGE('Results'!E3:E4,'Results'!E5:E5)"
    );
    assert_eq!(
        formula(&cells, 7, 5),
        "100*(COUNTIF('Results'!E3:E4,\">0\")+COUNTIF('Results'!E5:E5,\">0\"))\
         /COUNT('Results'!E3:E4,'Results'!E5:E5)"
    );
    assert_eq!(formula(&cells, 2, 3), "AVERAGE(D8:D10)");
    assert_eq!(formula(&cells, 13, 3), "AVERAGE(D8,D9)");
    assert_eq!(formula(&cells, 3, 5), "STDEV(D14:D15)/SQRT(COUNT(D14:D15))");
}

#[test]
fn unknown_animals_are_not_counted() {
    let blocks = [
        block("a", "", "1", 2, &[10.0]),
        block("b", "", "1", 3, &[20.0]),
        block("c", "M1", "", 4, &[30.0]),
    ];
    let cells = cells(&blocks);
    assert_eq!(shown(&cells, 2, 2), "3", "slices of unknown animals differ");
    assert_eq!(shown(&cells, 3, 2), ANIMALS_MISSING);
    assert_eq!(shown(&cells, 3, 3), "");
    assert_eq!(
        row(&cells, 9, 0..3),
        ["M1", "c", "1"],
        "named like the file"
    );
    assert!(cells.iter().all(|cell| cell.row < 10));
}

#[test]
fn one_value_has_no_spread() {
    let cells = cells(&[block("a", "M1", "1", 2, &[10.0])]);
    assert_eq!(row(&cells, 1, 2..6), ["1", "10", "", ""]);
}
