use super::*;
use crate::saved::{ApplicationInput, Source};

/// Evaluation with one application per list of amplitudes.
fn evaluation(labels: [&str; 3], applications: &[(&str, &[f64])]) -> SavedEvaluation {
    let [animal, slice, group] = labels.map(str::to_owned);
    SavedEvaluation {
        applications: applications
            .iter()
            .map(|(name, _)| ApplicationInput {
                name: (*name).into(),
                ..ApplicationInput::default()
            })
            .collect(),
        labels: Labels {
            animal,
            slice,
            group,
            ..Labels::default()
        },
        source: Some(Source {
            file: "folder/experiment.xls".into(),
            rois: 3,
            exported: false,
        }),
        results: Some(SavedResults {
            response_limit: 5.0,
            noise_factor: Some(5.5),
            amplitudes: applications.iter().map(|(_, a)| a.to_vec()).collect(),
        }),
        ..SavedEvaluation::default()
    }
}

fn compared(evaluations: &[SavedEvaluation], level: Level) -> Vec<Comparison> {
    let selection = Selection {
        level,
        ..Selection::default()
    };
    compare(evaluations.iter(), selection)
}

fn amplitudes(group: &Group) -> Vec<f64> {
    let values = group.values.as_ref().unwrap().iter();
    values.map(|value| value.amplitude).collect()
}

#[test]
fn slices_and_animals_are_means() {
    let evaluations = [
        evaluation(["M1", "1", "HC"], &[("A", &[0.0, 60.0])]),
        // The same slice, although written in another way.
        evaluation(["m1", "1 ", "hc"], &[(" a", &[90.0])]),
        evaluation(["M1", "2", "HC"], &[("A", &[10.0])]),
        evaluation(["M2", "1", "HC"], &[("A", &[100.0])]),
    ];
    let of = |level| {
        let mut all = compared(&evaluations, level);
        assert_eq!((all.len(), all[0].groups.len()), (1, 1));
        all.remove(0).groups.remove(0)
    };
    let cells = of(Level::Cells);
    assert_eq!((&*cells.name, cells.measurements), ("HC", 4));
    assert_eq!(amplitudes(&cells), [0.0, 60.0, 90.0, 10.0, 100.0]);
    assert_eq!(cells.responding(), Some(80.0));
    assert_eq!(cells.statistics().unwrap().mean, 52.0);

    assert_eq!(amplitudes(&of(Level::Slices)), [50.0, 10.0, 100.0]);
    let animals = of(Level::Animals);
    assert_eq!(amplitudes(&animals), [30.0, 100.0]);
    let responding = (2.0 / 3.0 + 1.0) / 2.0;
    let share = (100.0 * responding + 100.0) / 2.0;
    assert!((animals.responding().unwrap() - share).abs() < 1e-9);
}

#[test]
fn missing_statements_never_join_measurements() {
    let evaluations = [
        evaluation(["", "1", "HC"], &[("A", &[10.0])]),
        evaluation(["", "1", "HC"], &[("A", &[20.0])]),
        evaluation(["M1", "", "EAE"], &[("A", &[30.0])]),
    ];
    let slices = compared(&evaluations, Level::Slices);
    assert_eq!(amplitudes(&slices[0].groups[1]), [10.0, 20.0]);
    let animals = compared(&evaluations, Level::Animals);
    let [disease, control] = &animals[0].groups[..] else {
        panic!("two groups");
    };
    assert_eq!(amplitudes(disease), [30.0]);
    assert_eq!((&control.values, control.statistics()), (&None, None));
}

#[test]
fn applications_and_groups_are_kept_apart() {
    let mut antagonist = evaluation(["M1", "1", ""], &[("", &[1.0]), ("ADP", &[2.0])]);
    antagonist.applications[1].treatment = "MRS2211".into();
    let evaluations = [
        antagonist,
        evaluation(["M2", "1", "b"], &[("ADP", &[3.0]), ("", &[4.0])]),
        evaluation(["M3", "1", "A"], &[("adp", &[5.0])]),
    ];
    let all = compared(&evaluations, Level::Cells);
    let titles: Vec<_> = all
        .iter()
        .map(|c| (c.number, &*c.name, &*c.treatment))
        .collect();
    let expected = [
        (1, "", ""),
        (1, "ADP", ""),
        (2, "", ""),
        (2, "ADP", "MRS2211"),
    ];
    assert_eq!(titles, expected);
    let groups: Vec<_> = all[1].groups.iter().map(|group| &*group.name).collect();
    assert_eq!(groups, ["A", "b"]);

    let selection = Selection {
        category: Category::Sex,
        ..Selection::default()
    };
    let by_sex = compare(evaluations.iter(), selection);
    assert_eq!(by_sex[1].groups.len(), 1);
    assert_eq!(by_sex[1].groups[0].name, "");
}

#[test]
fn only_chosen_measurements_with_results_count() {
    let mut left_out = evaluation(["M1", "1", "HC"], &[("A", &[10.0])]);
    left_out.not_compared = true;
    left_out.results.as_mut().unwrap().response_limit = 6.0;
    let without_results = SavedEvaluation {
        results: None,
        ..evaluation(["M2", "1", "HC"], &[("A", &[10.0])])
    };
    let mut evaluations = [
        left_out,
        without_results,
        evaluation(["M3", "1", "HC"], &[("A", &[20.0])]),
    ];
    let all = compared(&evaluations, Level::Cells);
    assert_eq!(amplitudes(&all[0].groups[0]), [20.0]);
    assert_eq!(different_limits(evaluations.iter()), None);
    evaluations[0].not_compared = false;
    assert_eq!(different_limits(evaluations.iter()), Some((5.0, 6.0)));
    assert!(!different_noise_factors(evaluations.iter()));
    evaluations[0].results.as_mut().unwrap().noise_factor = None;
    assert!(different_noise_factors(evaluations.iter()));
}

#[test]
fn cells_are_compared_with_their_own_first_response() {
    let evaluations = [evaluation(
        ["M1", "1", "HC"],
        &[("A", &[10.0, 0.0, 40.0]), ("B", &[5.0, 20.0, 40.0])],
    )];
    let selection = Selection {
        measure: Measure::OfFirst,
        ..Selection::default()
    };
    let all = compare(evaluations.iter(), selection);
    assert_eq!((all.len(), &*all[0].name), (1, "B"));
    // The mean of the ratios, not the ratio of the means.
    assert_eq!(amplitudes(&all[0].groups[0]), [50.0, 100.0]);
}
