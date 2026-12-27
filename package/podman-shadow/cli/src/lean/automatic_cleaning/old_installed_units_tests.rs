//! What:
//! Tests of taking the old installed `podman-lean` units away:
//! only files whose first line says this program or the old program wrote them,
//! never a reload,
//! never a stop of the service,
//! and nothing on the second call.
//! Why:
//! The old timer beside the new service would start a second pass,
//! and a running pass of the old service must not be cut.

/// Import the file operations of the old unit fixtures.
use std::fs;
/// Import the Unix exit-status constructor of the stand-in manager.
use std::os::unix::process::ExitStatusExt;
/// Import the process output and exit-status types of the stand-in manager.
use std::process::{
    ExitStatus,
    Output,
};
/// Import a span of time for the stand-in runner.
use std::time::Duration;

/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;
/// Import the old unit file names.
use crate::lean::service_units::{
    OLD_SERVICE_NAME,
    OLD_TIMER_NAME,
};
/// Import the removal function and the old file names.
use super::old_installed_units::{
    take_away_the_old_units_in,
};

/// The first line the old `podman-lean` service had.
const OLD_SERVICE_LINE: &str =
    "# One pass of podman-lean: it removes what Podman leaves behind after its age.\n";
/// The first line the old `podman-shadow lean service-install` service had.
const SHADOW_SERVICE_LINE: &str =
    "# One pass of podman-shadow lean: it removes what Podman leaves behind after its age.\n";
/// The first line the old `podman-lean` timer had.
const OLD_TIMER_LINE: &str =
    "# Starts podman-lean.service each hour. Written by `podman-lean service-install`.\n";
/// The first line a person's own file has.
const PERSONAL_LINE: &str = "# my own timer\n";

/// The calls one test's stand-in manager received.
static CALLS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Runs one stand-in manager command and records it.
fn stand_in_manager(
    program: &str,
    arguments: &[&str],
    _limit: Duration,
) -> Result<Output, String> {
    CALLS
        .lock()
        .expect("calls lock")
        .push(format!("{program} {}", arguments.join(" ")));
    return Ok(Output {
        status: ExitStatus::from_raw(0),
        stdout: Vec::new(),
        stderr: Vec::new(),
    });
}

/// Takes the calls recorded so far.
fn taken_calls() -> Vec<String> {
    let mut calls = CALLS.lock().expect("calls lock");
    let taken: Vec<String> = calls.clone();
    calls.clear();
    return taken;
}

#[test]
fn the_matching_old_files_are_removed_once_with_no_reload_and_no_service_stop() {
    let folder: tempfile::TempDir = scratch();
    let units: std::path::PathBuf = folder.path().join("units");
    fs::create_dir_all(&units).expect("units");
    fs::write(units.join(OLD_SERVICE_NAME), SHADOW_SERVICE_LINE).expect("service");
    fs::write(units.join(OLD_TIMER_NAME), OLD_TIMER_LINE).expect("timer");
    let _ = taken_calls();
    let first: Vec<String> = take_away_the_old_units_in(std::slice::from_ref(&units), stand_in_manager);
    assert!(!units.join(OLD_SERVICE_NAME).exists(), "{first:?}");
    assert!(!units.join(OLD_TIMER_NAME).exists(), "{first:?}");
    let lines: Vec<String> = taken_calls();
    assert!(
        lines
            .iter()
            .any(|line| return line == "systemctl --user --no-ask-password reset-failed podman-lean.service"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line == "systemctl --user --no-ask-password stop podman-lean.timer"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line == "systemctl --user --no-ask-password disable --no-reload podman-lean.timer"),
        "{lines:?}"
    );
    for line in &lines {
        assert!(!line.contains("daemon-reload"), "{lines:?}");
        assert!(
            !line.ends_with("stop podman-lean.service"),
            "{lines:?}"
        );
    }
    let second: Vec<String> =
        take_away_the_old_units_in(std::slice::from_ref(&units), stand_in_manager);
    assert!(second.is_empty(), "{second:?}");
    assert!(taken_calls().is_empty());
}

#[test]
fn a_file_whose_first_line_is_not_known_stays_untouched_and_asks_no_manager() {
    let folder: tempfile::TempDir = scratch();
    let units: std::path::PathBuf = folder.path().join("units");
    fs::create_dir_all(&units).expect("units");
    fs::write(units.join(OLD_SERVICE_NAME), PERSONAL_LINE).expect("service");
    fs::write(units.join(OLD_TIMER_NAME), PERSONAL_LINE).expect("timer");
    let _ = taken_calls();
    let lines: Vec<String> =
        take_away_the_old_units_in(std::slice::from_ref(&units), stand_in_manager);
    assert!(lines.is_empty());
    assert!(taken_calls().is_empty());
    assert!(units.join(OLD_SERVICE_NAME).exists());
    assert!(units.join(OLD_TIMER_NAME).exists());
}

#[test]
fn the_old_service_files_of_the_old_program_are_removed_too() {
    let folder: tempfile::TempDir = scratch();
    let units: std::path::PathBuf = folder.path().join("units");
    fs::create_dir_all(&units).expect("units");
    fs::write(units.join(OLD_SERVICE_NAME), OLD_SERVICE_LINE).expect("service");
    let _ = taken_calls();
    let _lines: Vec<String> =
        take_away_the_old_units_in(std::slice::from_ref(&units), stand_in_manager);
    let _ = taken_calls();
    assert!(!units.join(OLD_SERVICE_NAME).exists());
}
