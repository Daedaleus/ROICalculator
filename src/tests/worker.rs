use std::time::Duration;

use super::*;
use crate::testutil::{frames, values, write_table};

const TIMEOUT: Duration = Duration::from_secs(10);

#[test]
fn evaluates_and_exports_in_the_background() {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("table.xlsx");
    let output = directory.path().join("results.xlsx");
    write_table(&input, "Input", &[values(100, &[(55, 20.0)])]);

    let worker = Worker::start(egui::Context::default());
    assert!(worker.submit(Job::Evaluate {
        path: input.clone(),
        applications: vec![frames(50, 60)],
    }));
    let Message::Evaluated(Ok(report)) = worker.messages.recv_timeout(TIMEOUT).unwrap() else {
        panic!("report expected");
    };
    assert_eq!(report.applications[0].mean_amplitude, 100.0);

    worker.submit(Job::Export {
        report,
        input,
        output: output.clone(),
    });
    let Message::Exported(Ok(saved)) = worker.messages.recv_timeout(TIMEOUT).unwrap() else {
        panic!("saved file expected");
    };
    assert_eq!(saved, output);
    assert!(output.exists());
    assert!(!worker.is_stopped());
}
