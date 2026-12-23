//! Controls for the stopped-start message.

/// Everything in the file under test.
use super::*;
use std::path::PathBuf;

/// A recorded failure reason is named in the message without Event Viewer.
#[test]
fn stopped_start_names_recorded_reason() {
    let path: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc\last-start-failure.txt");
    let message: String =
        describe_stopped_start(Some("cannot read state file: invalid JSON"), path.as_path());
    assert!(message.contains("cannot read state file"));
    assert!(!message.contains("Event Viewer"));
}

/// Without a recorded reason the message names the failure file and not Event Viewer.
#[test]
fn stopped_start_without_record_names_failure_file() {
    let path: PathBuf = PathBuf::from(r"C:\ProgramData\wfwc\last-start-failure.txt");
    let message: String = describe_stopped_start(None, path.as_path());
    assert!(message.contains("last-start-failure.txt"));
    assert!(!message.contains("Event Viewer"));
}
