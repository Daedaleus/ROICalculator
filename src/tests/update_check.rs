use std::time::{Duration, Instant};

use super::*;

fn status_after(answer: Result<Version, UpdateError>) -> UpdateStatus {
    let mut check = UpdateCheck::default();
    check.poll();
    assert_eq!(check.status(), UpdateStatus::Unknown);
    check.start_with(egui::Context::default(), move || answer);
    assert_eq!(check.status(), UpdateStatus::Searching);
    let start = Instant::now();
    while check.status() == UpdateStatus::Searching {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(1));
        check.poll();
    }
    check.status()
}

#[test]
fn only_newer_versions_are_offered() {
    let newer = Version::newest_possible();
    assert_eq!(status_after(Ok(newer)), UpdateStatus::Available(newer));
    let same = status_after(Ok(Version::current()));
    assert_eq!(same, UpdateStatus::UpToDate);
    let failed = status_after(Err(UpdateError::UnknownAnswer(None)));
    assert_eq!(failed, UpdateStatus::Failed);
}
