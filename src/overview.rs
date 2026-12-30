//! Compares the saved evaluations of all measurements, e.g. two groups of
//! animals. The rules are those of the exported summary: cells without a
//! response count as 0, slices are the means of their cells, animals the means
//! of their slices.

use std::collections::BTreeMap;

use crate::evaluation::{Labels, Statistics, percent_of_first};
use crate::saved::{SavedEvaluation, SavedResults};

/// What the measurements are divided by.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    #[default]
    Group,
    Sex,
    ExperimentType,
}

impl Category {
    pub const ALL: [Self; 3] = [Self::Group, Self::Sex, Self::ExperimentType];

    fn of(self, labels: &Labels) -> &str {
        match self {
            Self::Group => &labels.group,
            Self::Sex => &labels.sex,
            Self::ExperimentType => &labels.experiment_type,
        }
        .trim()
    }
}

/// What counts as one value (n).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    #[default]
    Cells,
    Slices,
    Animals,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Cells, Self::Slices, Self::Animals];
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    #[default]
    Amplitude,
    /// In percent of the first application, for each cell on its own. Cells
    /// that do not respond to it are missing.
    OfFirst,
}

impl Measure {
    pub const ALL: [Self; 2] = [Self::Amplitude, Self::OfFirst];

    /// Values of all cells for one application of a measurement.
    fn of(self, results: &SavedResults, application: usize) -> Vec<f64> {
        let amplitudes = &results.amplitudes[application];
        match self {
            Self::Amplitude => amplitudes.clone(),
            Self::OfFirst => amplitudes
                .iter()
                .zip(&results.amplitudes[0])
                .filter_map(|(amplitude, first)| percent_of_first(*amplitude, *first))
                .collect(),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub measure: Measure,
    pub category: Category,
    pub level: Level,
}

/// One application in all groups.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// Empty without a name; then only the number tells what it is.
    pub name: String,
    pub treatment: String,
    pub number: usize,
    /// In alphabetical order, measurements without a group at the end.
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// As entered first; empty if nothing was entered.
    pub name: String,
    /// Number of measurements.
    pub measurements: usize,
    /// `None` if the animal of a measurement is missing, but animals should be
    /// counted: a wrong n would be worse than none.
    pub values: Option<Vec<Value>>,
}

/// Mean of the chosen measure for a cell, slice or animal.
#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    pub amplitude: f64,
    /// Share of the cells that respond, from 0 to 1.
    responding: f64,
    /// Which measurement, slice or animal it is.
    pub source: String,
}

impl Group {
    pub fn statistics(&self) -> Option<Statistics> {
        self.of_values(|value| value.amplitude)
    }

    /// Mean share of responding cells in percent.
    pub fn responding(&self) -> Option<f64> {
        let share = self.of_values(|value| 100.0 * value.responding)?;
        Some(share.mean)
    }

    fn of_values(&self, part: impl Fn(&Value) -> f64) -> Option<Statistics> {
        let values: Vec<f64> = self.values.iter().flatten().map(part).collect();
        Statistics::of(&values)
    }
}

/// Cells of one measurement for one application.
struct Member<'a> {
    /// Position in the list, as a slice without a name is one of its own.
    index: usize,
    evaluation: &'a SavedEvaluation,
    amplitudes: Vec<f64>,
}

/// Evaluations that take part: chosen, and with results.
fn compared<'a>(
    evaluations: impl Iterator<Item = &'a SavedEvaluation>,
) -> impl Iterator<Item = (&'a SavedEvaluation, &'a SavedResults)> {
    evaluations
        .filter(|evaluation| !evaluation.not_compared)
        .filter_map(|evaluation| Some((evaluation, evaluation.results.as_ref()?)))
}

/// The limits for no response, if the evaluations have different ones.
pub fn different_limits<'a>(
    evaluations: impl Iterator<Item = &'a SavedEvaluation>,
) -> Option<(f64, f64)> {
    let limits = compared(evaluations).map(|(_, results)| results.response_limit);
    let range = limits.fold(None, |range: Option<(f64, f64)>, limit| {
        let (low, high) = range.unwrap_or((limit, limit));
        Some((low.min(limit), high.max(limit)))
    });
    range.filter(|(low, high)| low != high)
}

/// Whether the noise counted differently, e.g. not at all in evaluations of
/// versions up to 0.7 that were not opened since.
pub fn different_noise_factors<'a>(evaluations: impl Iterator<Item = &'a SavedEvaluation>) -> bool {
    let mut factors = compared(evaluations).map(|(_, results)| results.noise_factor);
    let first = factors.next();
    factors.any(|factor| Some(factor) != first)
}

/// All applications in the order in which they were given. The same name with
/// another treatment is another application.
pub fn compare<'a>(
    evaluations: impl Iterator<Item = &'a SavedEvaluation>,
    selection: Selection,
) -> Vec<Comparison> {
    /// Members of each group, by its name in lower case.
    type Groups<'a> = BTreeMap<(bool, String), (String, Vec<Member<'a>>)>;
    let mut applications: BTreeMap<(usize, String, String), (Comparison, Groups<'a>)> =
        BTreeMap::new();
    let mut numbers: BTreeMap<(String, String), usize> = BTreeMap::new();

    for (index, (evaluation, results)) in compared(evaluations).enumerate() {
        let inputs = evaluation.applications.iter().zip(&results.amplitudes);
        for (number, (input, _)) in (1..).zip(inputs) {
            // The first one would be 100 % everywhere.
            if selection.measure == Measure::OfFirst && number == 1 {
                continue;
            }
            let amplitudes = selection.measure.of(results, number - 1);
            let (name, treatment) = (input.name.trim(), input.treatment.trim());
            let mut key = (name.to_lowercase(), treatment.to_lowercase());
            if name.is_empty() {
                // Cannot be a name, which is trimmed.
                key.0 = format!(" {number}");
            }
            let number = *numbers.entry(key.clone()).or_insert(number);
            let (_, groups) = applications
                .entry((number, key.0, key.1))
                .or_insert_with(|| {
                    let comparison = Comparison {
                        name: name.to_owned(),
                        treatment: treatment.to_owned(),
                        number,
                        groups: Vec::new(),
                    };
                    (comparison, Groups::new())
                });
            let group = selection.category.of(&evaluation.labels);
            groups
                .entry((group.is_empty(), group.to_lowercase()))
                .or_insert_with(|| (group.to_owned(), Vec::new()))
                .1
                .push(Member {
                    index,
                    evaluation,
                    amplitudes,
                });
        }
    }

    let applications = applications.into_values();
    applications
        .map(|(mut comparison, groups)| {
            let groups = groups.into_values().map(|(name, members)| Group {
                name,
                measurements: members.len(),
                values: values(&members, selection.level),
            });
            comparison.groups = groups.collect();
            comparison
        })
        .collect()
}

fn values(members: &[Member<'_>], level: Level) -> Option<Vec<Value>> {
    match level {
        Level::Cells => Some(members.iter().flat_map(cells).collect()),
        Level::Slices => Some(
            slices(members)
                .into_iter()
                .map(|(_, slice)| slice)
                .collect(),
        ),
        Level::Animals => {
            let mut animals: BTreeMap<String, (String, Vec<Value>)> = BTreeMap::new();
            for (animal, slice) in slices(members) {
                if animal.is_empty() {
                    return None;
                }
                let (_, slices) = animals
                    .entry(animal.to_lowercase())
                    .or_insert_with(|| (animal, Vec::new()));
                slices.push(slice);
            }
            let animals = animals.into_values();
            Some(
                animals
                    .filter_map(|(animal, slices)| mean(&slices, animal))
                    .collect(),
            )
        }
    }
}

fn cells<'a>(member: &'a Member<'_>) -> impl Iterator<Item = Value> + 'a {
    let source = file_name(member.evaluation);
    member.amplitudes.iter().map(move |amplitude| Value {
        amplitude: *amplitude,
        responding: if *amplitude > 0.0 { 1.0 } else { 0.0 },
        source: source.clone(),
    })
}

/// Mean of each slice with its animal. Measurements belong to the same slice
/// only if animal and slice are given: a slice "1" exists for many animals.
fn slices(members: &[Member<'_>]) -> Vec<(String, Value)> {
    struct Slice {
        animal: String,
        source: String,
        cells: Vec<Value>,
    }
    let mut slices: BTreeMap<(String, String, usize), Slice> = BTreeMap::new();
    for member in members {
        let labels = &member.evaluation.labels;
        let (animal, slice) = (labels.animal.trim(), labels.slice.trim());
        let (index, source) = if animal.is_empty() || slice.is_empty() {
            (member.index + 1, file_name(member.evaluation))
        } else {
            (0, format!("{animal} · {slice}"))
        };
        slices
            .entry((animal.to_lowercase(), slice.to_lowercase(), index))
            .or_insert_with(|| Slice {
                animal: animal.to_owned(),
                source,
                cells: Vec::new(),
            })
            .cells
            .extend(cells(member));
    }
    let slices = slices.into_values();
    slices
        .filter_map(|slice| Some((slice.animal, mean(&slice.cells, slice.source)?)))
        .collect()
}

fn mean(values: &[Value], source: String) -> Option<Value> {
    let count = values.len() as f64;
    let sum = |part: fn(&Value) -> f64| values.iter().map(part).sum::<f64>();
    (!values.is_empty()).then(|| Value {
        amplitude: sum(|value| value.amplitude) / count,
        responding: sum(|value| value.responding) / count,
        source,
    })
}

fn file_name(evaluation: &SavedEvaluation) -> String {
    let name = evaluation.source.as_ref().and_then(|s| s.file.file_stem());
    name.unwrap_or_default().to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "tests/overview.rs"]
mod tests;
