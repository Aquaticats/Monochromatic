//! Sidecar unit controls for the gate refusal types.

use super::{
    NativeGateError,
    NativeVerificationError,
};

/// The gate refusal keeps its class name,
/// sentence and display text.
#[test]
fn gate_refusal_keeps_its_name_and_sentence() {
    let error = NativeGateError::new("the gate refused");
    assert_eq!(error.name(), "NativeGateError");
    assert_eq!(error.message(), "the gate refused");
    assert_eq!(format!("{error}"), "the gate refused");
}

/// The verification refusal keeps its class name,
/// sentence and display text.
#[test]
fn verification_refusal_keeps_its_name_and_sentence() {
    let error = NativeVerificationError::new("the step refused");
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(error.message(), "the step refused");
    assert_eq!(format!("{error}"), "the step refused");
    assert_eq!(error.clone().message(), "the step refused");
}
