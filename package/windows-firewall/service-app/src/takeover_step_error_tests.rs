//! Controls for recognising a file held open and building its failure reason.

/// What:
///     `crate::takeover_step_error` holds the file-in-use check and the error value.
/// Why:
///     The controls check Windows error codes,
///     message text and the structured reason built for a held file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverStepError, isFileInUseError } from './takeover_step_error.ts';
/// ```
use crate::takeover_step_error::{
    TakeoverStepError,
    is_file_in_use_error,
};
/// What:
///     `wfwc_rule_core::TakeoverFailureReason` is the reason kind the error carries.
/// Why:
///     The controls compare the built reason with the plain rule-core enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::TakeoverFailureReason;

/// Windows sharing and lock errors and their English text are recognised as a held file.
#[test]
fn file_in_use_errors_are_recognised() {
    assert!(is_file_in_use_error(Some(32), "anything"));
    assert!(is_file_in_use_error(Some(33), "anything"));
    assert!(is_file_in_use_error(
        None,
        "The process cannot access the file because it is being used by another process. (os error 32)"
    ));
    assert!(is_file_in_use_error(None, "sharing violation"));
    assert!(!is_file_in_use_error(Some(5), "Access is denied."));
    assert!(!is_file_in_use_error(
        None,
        "The system cannot find the file specified."
    ));
}

/// A sharing violation builds the open-file reason and keeps the path and action in the message.
#[test]
fn sharing_violation_builds_file_in_use_reason() {
    let error: std::io::Error = std::io::Error::from_raw_os_error(32);
    let path: std::path::PathBuf = std::path::PathBuf::from(r"C:\Program Files\wfwc\wfwc.exe");
    let step_error: TakeoverStepError =
        TakeoverStepError::from_file_error("cannot keep old", path.as_path(), &error);
    assert!(
        step_error
            .message
            .starts_with(r"cannot keep old C:\Program Files\wfwc\wfwc.exe: "),
        "{}",
        step_error.message
    );
    assert_eq!(
        step_error.reason,
        TakeoverFailureReason::FileInUse {
            path: r"C:\Program Files\wfwc\wfwc.exe".to_string(),
            programs: Vec::new(),
        }
    );
}

/// Another error and a service start keep what Windows said with their own reason kinds.
#[test]
fn other_and_service_errors_keep_windows_text() {
    let error: std::io::Error = std::io::Error::from_raw_os_error(5);
    let path: std::path::PathBuf = std::path::PathBuf::from(r"C:\Program Files\wfwc\wfwc.exe");
    let other: TakeoverStepError =
        TakeoverStepError::from_file_error("cannot read", path.as_path(), &error);
    assert!(matches!(other.reason, TakeoverFailureReason::Other { .. }));
    let service: TakeoverStepError =
        TakeoverStepError::service_start("wfwc", "StartServiceW failed: denied".to_string());
    assert_eq!(
        service.reason,
        TakeoverFailureReason::ServiceStart {
            service: "wfwc".to_string(),
            message: "StartServiceW failed: denied".to_string(),
        }
    );
}
