use std::path::Path;

use super::*;
use crate::evaluation::{ApplicationNumber, Correction, ExclusionReason, Measurement};
use crate::testutil::{measurement, roi, times};

fn evaluation(name: &str) -> SavedEvaluation {
    let mut corrections = Corrections::default();
    corrections.set(
        ApplicationNumber(1),
        RoiNumber(3),
        Some(Correction::Peak(47)),
    );
    SavedEvaluation {
        applications: vec![ApplicationInput {
            name: name.into(),
            treatment: String::new(),
            start: "42".into(),
            end: "50".into(),
        }],
        excluded: [RoiNumber(2)].into(),
        corrections,
        labels: Labels::default(),
        exclusion_reasons: ExclusionReasons::new(),
        source: None,
        results: None,
        not_compared: false,
        noise_factor: None,
        reference: Reference::First,
    }
}

fn fingerprint(value: f64) -> Fingerprint {
    let measurement = Measurement {
        rois: vec![roi(1, &[value])],
        times: times(2),
    };
    measurement.fingerprint()
}

/// Changes make the evaluations of users unreadable.
#[test]
fn stored_format() {
    let mut saved = SavedEvaluations::default();
    saved.store(measurement().fingerprint(), evaluation("A"));
    let text = concat!(
        r#"{"version":1,"entries":[[13021042959621914974,{"applications":"#,
        r#"[{"name":"A","start":"42","end":"50"}],"excluded":[2],"#,
        r#""corrections":[[1,3,{"Peak":47}]]}]]}"#
    );
    assert_eq!(serde_json::to_string(&saved).unwrap(), text);
    assert_eq!(
        serde_json::from_str::<SavedEvaluations>(text).unwrap(),
        saved
    );
}

#[test]
fn statements_are_kept() {
    let labelled = SavedEvaluation {
        labels: Labels {
            animal: "M1".into(),
            slice: "2".into(),
            sex: "f".into(),
            group: "EAE".into(),
            experiment_type: "time control".into(),
        },
        applications: vec![ApplicationInput {
            treatment: "none".into(),
            ..ApplicationInput::default()
        }],
        excluded: [RoiNumber(1), RoiNumber(2)].into(),
        exclusion_reasons: [
            (RoiNumber(1), ExclusionReason::AmbiguousPeak),
            (RoiNumber(2), ExclusionReason::Other("moved".into())),
        ]
        .into(),
        ..SavedEvaluation::default()
    };
    let mut saved = SavedEvaluations::default();
    saved.store(fingerprint(1.0), labelled.clone());
    let text = serde_json::to_string(&saved).unwrap();
    let restored: SavedEvaluations = serde_json::from_str(&text).unwrap();
    assert_eq!(restored.get(fingerprint(1.0)), Some(&labelled));
}

#[test]
fn a_new_evaluation_replaces_the_earlier_one() {
    let mut saved = SavedEvaluations::default();
    let (first, second) = (fingerprint(1.0), fingerprint(2.0));
    saved.store(first, evaluation("A"));
    saved.store(second, evaluation("B"));
    saved.store(first, evaluation("C"));
    assert_eq!(saved.get(first), Some(&evaluation("C")));
    assert_eq!(saved.get(second), Some(&evaluation("B")));

    let empty = SavedEvaluation {
        applications: vec![ApplicationInput::default()],
        ..SavedEvaluation::default()
    };
    saved.store(first, empty);
    assert_eq!(saved.get(first), None);
}

#[test]
fn the_oldest_evaluations_are_dropped() {
    let mut saved = SavedEvaluations::default();
    for number in 0..=MAX_ENTRIES {
        saved.store(fingerprint(number as f64), evaluation("A"));
    }
    assert_eq!(saved.entries.len(), MAX_ENTRIES);
    assert_eq!(saved.get(fingerprint(0.0)), None);
    assert!(saved.get(fingerprint(1.0)).is_some());
}

#[test]
fn the_last_used_files_come_first() {
    let mut saved = SavedEvaluations::default();
    for (number, file) in [(1.0, Some("a.xls")), (2.0, None), (3.0, Some("b.xls"))] {
        let source = file.map(|file| Source {
            file: file.into(),
            rois: 3,
            exported: true,
        });
        let evaluation = SavedEvaluation {
            source,
            ..evaluation("A")
        };
        saved.store(fingerprint(number), evaluation);
    }
    let text = serde_json::to_string(&saved).unwrap();
    let saved: SavedEvaluations = serde_json::from_str(&text).unwrap();
    let files: Vec<_> = saved.recent().map(|(_, source)| &source.file).collect();
    assert_eq!(files, [Path::new("b.xls"), Path::new("a.xls")]);
}

#[test]
fn a_file_alone_is_not_an_evaluation() {
    let opened = SavedEvaluation {
        source: Some(Source {
            file: "a.xls".into(),
            rois: 3,
            exported: false,
        }),
        ..SavedEvaluation::default()
    };
    let mut saved = SavedEvaluations::default();
    saved.store(fingerprint(1.0), opened);
    assert_eq!(saved.recent().count(), 0);
}

#[test]
fn results_are_stored() {
    let mut saved = SavedEvaluations::default();
    let evaluated = SavedEvaluation {
        results: Some(SavedResults::new(&crate::testutil::report())),
        ..evaluation("A")
    };
    saved.store(fingerprint(1.0), evaluated);
    saved.set_compared(fingerprint(1.0), false);
    let text = serde_json::to_string(&saved).unwrap();
    let end = r#""results":{"response_limit":0.0,"noise_factor":0.0,"amplitudes":[[100.0,300.0],[0.0,0.0]]},"not_compared":true}]]}"#;
    assert!(text.ends_with(end), "{text}");
    let restored: SavedEvaluations = serde_json::from_str(&text).unwrap();
    assert_eq!(restored, saved);
}

#[test]
fn measurements_are_forgotten_or_taken_out_of_the_comparison() {
    let mut saved = SavedEvaluations::default();
    let (first, second) = (fingerprint(1.0), fingerprint(2.0));
    saved.store(first, evaluation("A"));
    saved.store(second, evaluation("B"));

    saved.set_all_compared(false);
    assert!(saved.all().all(|(_, evaluation)| evaluation.not_compared));
    saved.set_compared(first, true);
    saved.set_all_compared(true);
    assert!(saved.all().all(|(_, evaluation)| !evaluation.not_compared));

    saved.forget(first);
    assert_eq!(saved.get(first), None);
    assert_eq!(saved.all().count(), 1);
    saved.forget(first);
    assert_eq!(
        saved.all().count(),
        1,
        "forgetting it again changes nothing"
    );
}

#[test]
fn rule_and_reference_are_stored() {
    let mut saved = SavedEvaluations::default();
    let evaluated = SavedEvaluation {
        noise_factor: Some(4.0),
        reference: Reference::Application(ApplicationNumber(2)),
        ..evaluation("A")
    };
    saved.store(fingerprint(1.0), evaluated);
    let text = serde_json::to_string(&saved).unwrap();
    assert!(text.contains(r#""noise_factor":4.0,"reference":{"Application":2}"#));
    assert_eq!(
        serde_json::from_str::<SavedEvaluations>(&text).unwrap(),
        saved
    );
}
