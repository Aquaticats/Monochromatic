//! Sidecar unit controls for the shared message-only error definition.

crate::message_only_error!(
    /// A probe error with a public constructor.
    ProbeRefusal,
    "ProbeRefusal"
);

crate::message_only_error!(
    /// A probe error whose constructor stays private to this module.
    PrivateConstructorRefusal,
    "PrivateConstructorRefusal",
    private constructor
);

/// The shared definition keeps the class name,
/// the sentence and the displayed text.
#[test]
fn a_message_only_error_keeps_its_class_name_sentence_and_display() {
    let error: ProbeRefusal = ProbeRefusal::new("the step refused");
    assert_eq!(error.name(), "ProbeRefusal");
    assert_eq!(ProbeRefusal::NAME, "ProbeRefusal");
    assert_eq!(error.message(), "the step refused");
    assert_eq!(format!("{error}"), "the step refused");
    assert_eq!(error.clone().message(), "the step refused");
}

/// A private constructor still builds the refusal inside its own module.
#[test]
fn a_private_constructor_still_builds_the_refusal() {
    let error: PrivateConstructorRefusal = PrivateConstructorRefusal::new("the private refusal");
    assert_eq!(PrivateConstructorRefusal::NAME, "PrivateConstructorRefusal");
    assert_eq!(error.message(), "the private refusal");
    assert_eq!(error.name(), "PrivateConstructorRefusal");
    assert_eq!(format!("{error}"), "the private refusal");
}
