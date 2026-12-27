#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Starts the interface. `--screenshot [FILE]` saves an image of it for the
//! README and closes again.

use std::path::PathBuf;

use roicalc::app;

const SCREENSHOT_ARGUMENT: &str = "--screenshot";
const DEFAULT_SCREENSHOT: &str = "docs/screenshot.png";

fn main() -> eframe::Result {
    env_logger::init();
    let mut args = std::env::args().skip(1);
    let screenshot = (args.next().as_deref() == Some(SCREENSHOT_ARGUMENT))
        .then(|| PathBuf::from(args.next().unwrap_or_else(|| DEFAULT_SCREENSHOT.to_owned())));
    app::run(screenshot)
}
