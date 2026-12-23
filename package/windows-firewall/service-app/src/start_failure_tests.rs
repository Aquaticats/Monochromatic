//! Controls for the stopped-start message.

/// Everything in the file under test.
use super::*;

/// A recorded failure reason is named in the message without Event Viewer.
#[test]
fn stopped_start_names_recorded_reason() {
    let message: String = describe_stopped_start(Some("cannot read state file: invalid JSON"));
    assert!(message.contains("cannot read state file"));
    assert!(message.contains("Parameters"));
    assert!(!message.contains("Event Viewer"));
}

/// Without a recorded reason the message names the failure file and not Event Viewer.
#[test]
fn stopped_start_without_record_names_failure_file() {
    let message: String = describe_stopped_start(None);
    assert!(message.contains("LastStartFailure"));
    assert!(!message.contains("Event Viewer"));
}
