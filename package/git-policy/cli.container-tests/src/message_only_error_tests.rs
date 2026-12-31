//! Sidecar unit controls for the shared message-only error definition.

/// A probe error with a private sentence field and a public constructor.
crate::message_only_error!(ProbeRefusal, "ProbeRefusal");

/// A probe error whose sentence field stays public.
crate::message_only_error!(PublicFieldRefusal, "PublicFieldRefusal", pub field);

/// A probe error whose constructor stays private to this module.
crate::message_only_error!(PrivateConstructorRefusal, "PrivateConstructorRefusal", new);

/// The shared definition keeps the class name,
/// the sentence and the displayed text.
#[test]
fn a_message_only_error_keeps_its_class_name_sentence_and_display() {
    let error: ProbeRefusal = ProbeRefusal::new("the step refused");
    assert_eq!(error.name(), "ProbeRefusal");
    assert_eq!(error.message(), "the step refused");
    assert_eq!(format!("{error}"), "the step refused");
    assert_eq!(error.clone().message(), "the step refused");
}

/// A public sentence field stays open to literal construction and field reading.
#[test]
fn a_public_sentence_field_stays_public() {
    let error: PublicFieldRefusal = PublicFieldRefusal {
        message: String::from("the line refused"),
    };
    assert_eq!(error.message.as_str(), "the line refused");
    assert_eq!(error.message(), "the line refused");
    assert_eq!(error.name(), "PublicFieldRefusal");
    assert_eq!(format!("{error}"), "the line refused");
}

/// A private constructor still builds the refusal inside its own module.
#[test]
fn a_private_constructor_still_builds_the_refusal() {
    let error: PrivateConstructorRefusal = PrivateConstructorRefusal::new("the private refusal");
    assert_eq!(error.message(), "the private refusal");
    assert_eq!(error.name(), "PrivateConstructorRefusal");
    assert_eq!(format!("{error}"), "the private refusal");
}
