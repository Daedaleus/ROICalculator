use std::time::Duration;

use super::*;
use crate::testutil::{report, values, write_table};

const TIMEOUT: Duration = Duration::from_secs(10);

#[test]
fn loads_and_exports_in_the_background() {
    let directory = tempfile::tempdir().unwrap();
    let input = directory.path().join("table.xlsx");
    let output = directory.path().join("results.xlsx");
    write_table(&input, "Input", &[values(100, &[(55, 20.0)])]);

    let worker = Worker::start(egui::Context::default());
    assert!(worker.submit(Job::Load(input.clone())));
    let Message::Loaded(Ok((file, measurement))) = worker.messages.recv_timeout(TIMEOUT).unwrap()
    else {
        panic!("measurement expected");
    };
    assert_eq!(file, input);
    assert_eq!(measurement.rois.len(), 1);

    worker.submit(Job::Export(Results {
        report: report(),
        details: Details::default(),
        input,
        output: output.clone(),
    }));
    let Message::Exported(Ok(saved)) = worker.messages.recv_timeout(TIMEOUT).unwrap() else {
        panic!("saved file expected");
    };
    assert_eq!(saved.len(), 2, "Excel and text file");
    assert_eq!(saved[0], output);
    assert!(saved.iter().all(|file| file.exists()));

    worker.submit(Job::Append(Results {
        report: report(),
        details: Details::default(),
        input: directory.path().join("other.xlsx"),
        output: output.clone(),
    }));
    let Message::Exported(Ok(saved)) = worker.messages.recv_timeout(TIMEOUT).unwrap() else {
        panic!("extended file expected");
    };
    assert_eq!(saved[0], output);

    let output = directory.path().join("graph.svg");
    worker.submit(Job::Figure {
        trace: Trace::mean(&crate::testutil::measurement(), &report()).unwrap(),
        style: crate::settings::FigureSettings::default().style(),
        output: output.clone(),
    });
    let Message::Exported(Ok(saved)) = worker.messages.recv_timeout(TIMEOUT).unwrap() else {
        panic!("image expected");
    };
    assert_eq!(saved, std::slice::from_ref(&output));
    assert!(output.exists());
    assert!(!worker.is_stopped());
}
