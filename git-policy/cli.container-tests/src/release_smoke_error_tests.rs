//! Sidecar tests for the release smoke refusal types and their names.
//! These replace the error-class expectations of the captured TypeScript rejection cases.

use super::*;

/// A refused archive keeps the NativeReleaseSmokeError name and sentence.
#[test]
fn a_refused_build_keeps_the_captured_error_name_and_message() {
    let error: ReleaseSmokeError =
        ReleaseSmokeError::refused_build("the archive is missing its executable");
    assert_eq!(error.kind(), ReleaseSmokeErrorKind::RefusedBuild);
    assert_eq!(error.typescript_name(), "NativeReleaseSmokeError");
    assert_eq!(error.message(), "the archive is missing its executable");
    assert_eq!(error.to_string(), "the archive is missing its executable");
}

/// A misuse keeps the NativeReleaseSmokeUsageError name and sentence.
#[test]
fn a_misuse_keeps_the_captured_error_name_and_message() {
    let error: ReleaseSmokeError =
        ReleaseSmokeError::misuse("name one of --binary and --archive, and one only");
    assert_eq!(error.kind(), ReleaseSmokeErrorKind::Misuse);
    assert_eq!(error.typescript_name(), "NativeReleaseSmokeUsageError");
    assert_eq!(
        error.message(),
        "name one of --binary and --archive, and one only"
    );
    assert_eq!(
        error.to_string(),
        "name one of --binary and --archive, and one only"
    );
}

/// The error is a standard error with no inner cause.
#[test]
fn the_refusal_is_a_standard_error_without_a_source() {
    let error: ReleaseSmokeError = ReleaseSmokeError::refused_build("x");
    let standard: &dyn std::error::Error = &error;
    assert!(standard.source().is_none());
    assert_eq!(standard.to_string(), "x");
}
