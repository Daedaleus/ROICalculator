//! Sheet with mean and spread over all measurements of a file. Cells of the
//! same slice and slices of the same animal are not independent, so everything
//! is given for three kinds of n: cells, slices (mean of their cells) and
//! animals (mean of their slices). Cells without a response count as 0.

use rust_xlsxwriter::utility::row_col_to_cell;

use super::layout::{
    AMPLITUDE_OFFSET, AUC_OFFSET, Cell, Content, Look, application_columns, cell, number, text,
};
use crate::evaluation::{Labels, Report, Statistics};

pub const SUMMARY_SHEET: &str = "Summary";
pub const STATISTICS_HEADER: [&str; 10] = [
    "Application",
    "n =",
    "n",
    "Mean norm Amp",
    "SD",
    "SEM",
    "Mean AUC",
    "SD",
    "SEM",
    "Responding (%)",
];
pub const ANIMALS_MISSING: &str = "animal missing";
const GROUP_HEADERS: [&str; 3] = ["norm Amp", "AUC", "Responding (%)"];
const FIRST_GROUP_COLUMN: u16 = 3;

/// Results of one measurement as they are in the sheet with results.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub measurement: String,
    pub labels: Labels,
    pub first_row: u32,
    pub last_row: u32,
    /// In the order of the columns.
    pub applications: Vec<Values>,
}

/// Values of all cells for one application.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Values {
    pub amplitudes: Vec<f64>,
    pub aucs: Vec<f64>,
}

impl Block {
    pub fn new(report: &Report, measurement: &str, labels: &Labels, first_row: u32) -> Self {
        let applications = report.applications.iter().map(|application| Values {
            amplitudes: application.results.iter().map(|r| r.amplitude).collect(),
            aucs: application.results.iter().filter_map(|r| r.auc()).collect(),
        });
        Self {
            measurement: measurement.to_owned(),
            labels: labels.clone(),
            first_row,
            last_row: first_row + report.rois.len() as u32 - 1,
            applications: applications.collect(),
        }
    }
}

/// Means of a slice or an animal for one application, `None` without values.
#[derive(Clone, Copy, Default)]
struct Means {
    amplitude: Option<f64>,
    auc: Option<f64>,
    responding: Option<f64>,
}

struct Slice<'a> {
    animal: &'a str,
    name: &'a str,
    blocks: Vec<&'a Block>,
}

/// `M1` and `m1` are the same animal.
fn is_same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Slices in the order of the measurements. Several measurements belong to the
/// same slice only if animal and slice are given: a slice "1" exists for many
/// animals.
fn slices(blocks: &[Block]) -> Vec<Slice<'_>> {
    let mut slices: Vec<Slice<'_>> = Vec::new();
    for block in blocks {
        let (animal, slice) = (block.labels.animal.trim(), block.labels.slice.trim());
        let known = !animal.is_empty() && !slice.is_empty();
        let same = slices
            .iter_mut()
            .find(|other| known && is_same(other.animal, animal) && is_same(other.name, slice));
        match same {
            Some(slice) => slice.blocks.push(block),
            None => slices.push(Slice {
                animal,
                name: if slice.is_empty() {
                    &block.measurement
                } else {
                    slice
                },
                blocks: vec![block],
            }),
        }
    }
    slices
}

/// All cells of the sheet. `titles` are the names of the applications.
pub fn summary_cells(titles: &[String], blocks: &[Block], results_sheet: &str) -> Vec<Cell> {
    let slices = slices(blocks);
    let mut animals: Vec<&str> = Vec::new();
    for slice in &slices {
        if !animals.iter().any(|animal| is_same(animal, slice.animal)) {
            animals.push(slice.animal);
        }
    }
    // One unknown animal would make the number of all of them wrong.
    let animals_known = !animals.contains(&"");

    // Statistics, slices and animals below each other, with an empty row
    // between them.
    let first_slice_row = 3 * titles.len() as u32 + 4;
    let first_animal_row = first_slice_row + slices.len() as u32 + 3;
    let mut sheet = Sheet {
        cells: Vec::new(),
        results: results_sheet.replace('\'', "''"),
    };

    sheet.group_headings(first_slice_row - 2, ["Animal", "Slice", "Cells"], titles);
    let slice_means: Vec<Vec<Means>> = (first_slice_row..)
        .zip(&slices)
        .map(|(row, slice)| sheet.slice(row, slice, titles.len()))
        .collect();

    let mut animal_means: Vec<Vec<Means>> = Vec::new();
    if animals_known {
        sheet.group_headings(first_animal_row - 2, ["Animal", "", "Slices"], titles);
        for (row, animal) in (first_animal_row..).zip(&animals) {
            let members: Vec<(u32, &Vec<Means>)> = (first_slice_row..)
                .zip(&slices)
                .zip(&slice_means)
                .filter(|((_, slice), _)| is_same(slice.animal, animal))
                .map(|((row, _), means)| (row, means))
                .collect();
            animal_means.push(sheet.animal(row, animal, &members, titles.len()));
        }
    }

    let header = (0..).zip(STATISTICS_HEADER);
    let header = header.map(|(column, heading)| text(0, column, heading, Look::Heading));
    sheet.cells.extend(header);
    for (index, title) in titles.iter().enumerate() {
        let row = 3 * index as u32 + 1;
        for (offset, level) in (0..).zip(["Cells", "Slices", "Animals"]) {
            sheet.cells.push(text(row + offset, 0, title, Look::Plain));
            sheet.cells.push(text(row + offset, 1, level, Look::Plain));
        }
        sheet.cell_statistics(row, index, blocks);
        sheet.group_statistics(row + 1, index, first_slice_row, &slice_means);
        if animals_known {
            sheet.group_statistics(row + 2, index, first_animal_row, &animal_means);
        } else {
            let missing = text(row + 2, 2, ANIMALS_MISSING, Look::Plain);
            sheet.cells.push(missing);
        }
    }
    sheet.cells
}

struct Sheet {
    cells: Vec<Cell>,
    /// Name of the sheet with results, ready for formulas.
    results: String,
}

impl Sheet {
    fn formula(&mut self, row: u32, column: u16, text: String, result: Option<f64>, look: Look) {
        if let Some(result) = result {
            let content = Content::Formula { text, result };
            self.cells.push(cell(row, column, content, look));
        }
    }

    /// Two rows: names of the applications and headings of their columns.
    fn group_headings(&mut self, row: u32, labels: [&str; 3], titles: &[String]) {
        for (column, label) in (0..).zip(labels) {
            self.cells.push(text(row + 1, column, label, Look::Heading));
        }
        for (index, title) in titles.iter().enumerate() {
            let first = group_column(index);
            self.cells.push(text(row, first, title, Look::Heading));
            for (column, heading) in (first..).zip(GROUP_HEADERS) {
                let heading = text(row + 1, column, heading, Look::Heading);
                self.cells.push(heading);
            }
        }
    }

    /// Ranges of the measurements in one column of the results, as arguments of
    /// a function.
    fn ranges(&self, blocks: &[&Block], column: u16) -> Vec<String> {
        let range = |block: &&Block| {
            let range = range(block.first_row, block.last_row, column);
            format!("'{}'!{range}", self.results)
        };
        blocks.iter().map(range).collect()
    }

    /// Formula with the share of cells that react, in percent.
    fn responding(&self, blocks: &[&Block], column: u16) -> String {
        let ranges = self.ranges(blocks, column);
        let counts: Vec<String> = ranges
            .iter()
            .map(|range| format!("COUNTIF({range},\">0\")"))
            .collect();
        let (counts, ranges) = (counts.join("+"), ranges.join(","));
        format!("100*({counts})/COUNT({ranges})")
    }

    fn slice(&mut self, row: u32, slice: &Slice<'_>, applications: usize) -> Vec<Means> {
        let blocks = &slice.blocks;
        self.cells.push(text(row, 0, slice.animal, Look::Plain));
        self.cells.push(text(row, 1, slice.name, Look::Plain));
        let cells: u32 = blocks.iter().map(|b| b.last_row - b.first_row + 1).sum();
        self.cells
            .push(number(row, 2, f64::from(cells), Look::Plain));
        (0..applications)
            .map(|index| {
                let values = joined(blocks, index);
                let means = Means {
                    amplitude: mean(&values.amplitudes),
                    auc: mean(&values.aucs),
                    responding: responding(&values.amplitudes),
                };
                let source = *application_columns(index).start();
                let average = |ranges: Vec<String>| format!("AVERAGE({})", ranges.join(","));
                let amplitude = average(self.ranges(blocks, source + AMPLITUDE_OFFSET));
                let auc = average(self.ranges(blocks, source + AUC_OFFSET));
                let share = self.responding(blocks, source + AMPLITUDE_OFFSET);
                self.means(row, index, [amplitude, auc, share], means);
                means
            })
            .collect()
    }

    fn animal(
        &mut self,
        row: u32,
        animal: &str,
        slices: &[(u32, &Vec<Means>)],
        applications: usize,
    ) -> Vec<Means> {
        self.cells.push(text(row, 0, animal, Look::Plain));
        let count = number(row, 2, slices.len() as f64, Look::Plain);
        self.cells.push(count);
        (0..applications)
            .map(|index| {
                let mean_of = |value: fn(&Means) -> Option<f64>| {
                    let values = slices.iter().filter_map(|(_, means)| value(&means[index]));
                    mean(&values.collect::<Vec<_>>())
                };
                let means = Means {
                    amplitude: mean_of(|m| m.amplitude),
                    auc: mean_of(|m| m.auc),
                    responding: mean_of(|m| m.responding),
                };
                let formulas = [0, 1, 2].map(|offset| {
                    let column = group_column(index) + offset;
                    let cells = slices.iter().map(|(row, _)| row_col_to_cell(*row, column));
                    format!("AVERAGE({})", cells.collect::<Vec<_>>().join(","))
                });
                self.means(row, index, formulas, means);
                means
            })
            .collect()
    }

    fn means(&mut self, row: u32, application: usize, formulas: [String; 3], means: Means) {
        let results = [means.amplitude, means.auc, means.responding];
        let columns = group_column(application)..;
        for ((column, formula), result) in columns.zip(formulas).zip(results) {
            self.formula(row, column, formula, result, Look::Value);
        }
    }

    /// Statistics with every cell as n.
    fn cell_statistics(&mut self, row: u32, application: usize, blocks: &[Block]) {
        let blocks: Vec<&Block> = blocks.iter().collect();
        let values = joined(&blocks, application);
        let source = *application_columns(application).start();
        let amplitudes = self.ranges(&blocks, source + AMPLITUDE_OFFSET).join(",");
        let aucs = self.ranges(&blocks, source + AUC_OFFSET).join(",");
        let share = self.responding(&blocks, source + AMPLITUDE_OFFSET);
        self.count(row, &amplitudes, values.amplitudes.len());
        self.spread(row, 3, &amplitudes, &values.amplitudes);
        self.spread(row, 6, &aucs, &values.aucs);
        let responding = responding(&values.amplitudes);
        self.formula(row, 9, share, responding, Look::Value);
    }

    /// Statistics with every slice or animal as n, whose means start at
    /// `first_row`.
    fn group_statistics(
        &mut self,
        row: u32,
        application: usize,
        first_row: u32,
        groups: &[Vec<Means>],
    ) {
        let last_row = first_row + groups.len() as u32 - 1;
        let source = |offset| range(first_row, last_row, group_column(application) + offset);
        let values = |value: fn(&Means) -> Option<f64>| -> Vec<f64> {
            let means = groups.iter().map(|means| &means[application]);
            means.filter_map(value).collect()
        };
        let amplitudes = values(|m| m.amplitude);
        self.count(row, &source(0), amplitudes.len());
        self.spread(row, 3, &source(0), &amplitudes);
        self.spread(row, 6, &source(1), &values(|m| m.auc));
        let responding = mean(&values(|m| m.responding));
        let share = format!("AVERAGE({})", source(2));
        self.formula(row, 9, share, responding, Look::Value);
    }

    fn count(&mut self, row: u32, source: &str, count: usize) {
        let formula = format!("COUNT({source})");
        self.formula(row, 2, formula, Some(count as f64), Look::Plain);
    }

    /// Mean, standard deviation and standard error in three columns.
    fn spread(&mut self, row: u32, column: u16, source: &str, values: &[f64]) {
        let statistics = Statistics::of(values);
        let mean = statistics.map(|s| s.mean);
        let deviation = statistics.and_then(|s| s.deviation);
        let error = statistics.and_then(|s| s.error());
        let error_formula = format!("STDEV({source})/SQRT(COUNT({source}))");
        self.formula(row, column, format!("AVERAGE({source})"), mean, Look::Value);
        let formula = format!("STDEV({source})");
        self.formula(row, column + 1, formula, deviation, Look::Value);
        self.formula(row, column + 2, error_formula, error, Look::Value);
    }
}

/// First of the columns of an application in the tables of slices and animals.
fn group_column(application: usize) -> u16 {
    FIRST_GROUP_COLUMN + (application * GROUP_HEADERS.len()) as u16
}

fn range(first_row: u32, last_row: u32, column: u16) -> String {
    let first = row_col_to_cell(first_row, column);
    let last = row_col_to_cell(last_row, column);
    format!("{first}:{last}")
}

fn joined(blocks: &[&Block], application: usize) -> Values {
    let values = blocks.iter().map(|block| &block.applications[application]);
    Values {
        amplitudes: values.clone().flat_map(|v| v.amplitudes.clone()).collect(),
        aucs: values.flat_map(|v| v.aucs.clone()).collect(),
    }
}

fn mean(values: &[f64]) -> Option<f64> {
    Statistics::of(values).map(|statistics| statistics.mean)
}

/// Share of the amplitudes above 0, in percent.
fn responding(amplitudes: &[f64]) -> Option<f64> {
    let count = amplitudes.iter().filter(|amplitude| **amplitude > 0.0);
    let share = 100.0 * count.count() as f64 / amplitudes.len() as f64;
    (!amplitudes.is_empty()).then_some(share)
}

#[cfg(test)]
#[path = "../tests/summary.rs"]
mod tests;
