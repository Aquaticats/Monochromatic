// Cause-chain tests for `PlayerError`. This file is a child of error.rs.

// Bring parent module declarations into the test module.
use super::*;
use std::error::Error as _;

/// A wrapped I/O error is the source of the `Io` variant,
/// so a chain walker reaches it.
#[test]
fn the_io_variant_reports_the_wrapped_io_error_as_its_source() {
    let error = PlayerError::from(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "no access",
    ));
    let source = error.source().expect("the Io variant has a source");
    assert_eq!(source.to_string(), "no access");
    let inner = source
        .downcast_ref::<std::io::Error>()
        .expect("the source is the wrapped io error");
    assert_eq!(inner.kind(), std::io::ErrorKind::PermissionDenied);
}

/// Input and decode failures remain distinguishable even though both carry an I/O error.
#[test]
fn the_decode_variant_preserves_the_decoder_failure() {
    let error = PlayerError::Decode(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "bad frame",
    ));
    let source = error.source().expect("decoder error");
    let original = source
        .downcast_ref::<std::io::Error>()
        .expect("typed decoder failure");
    assert_eq!(original.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(source.to_string(), "bad frame");
    assert_eq!(error.to_string(), "decode error: bad frame");
}

/// A wrapped opus error is the source of the `Opus` variant.
/// The error comes from a decoder the library rejects.
#[test]
fn the_opus_variant_reports_the_wrapped_opus_error_as_its_source() {
    // RFC 6716 section 3.1 requires a table-of-contents byte in every packet.
    let opus_error = opus::Decoder::new(opus::Channels::Mono)
        .expect("mono layout")
        .decode(&[])
        .expect_err("an empty packet has no framing byte");
    let message = opus_error.to_string();
    let error = PlayerError::from(opus_error);
    let source = error.source().expect("the Opus variant has a source");
    assert_eq!(source.to_string(), message);
    assert!(source.downcast_ref::<opus::Error>().is_some());
}

/// The two message variants wrap no error value,
/// so they have no source.
#[test]
fn the_message_variants_have_no_source() {
    assert!(
        PlayerError::Unsupported("a codec".to_string())
            .source()
            .is_none()
    );
    assert!(
        PlayerError::Audio("no device".to_string())
            .source()
            .is_none()
    );
}

/// An `anyhow` report of a wrapped error lists the wrapped error as its cause.
#[test]
fn an_anyhow_report_lists_the_wrapped_error_in_its_cause_chain() {
    let report = anyhow::Error::new(PlayerError::from(std::io::Error::other("disk gone")));
    let chain: Vec<String> = report.chain().map(ToString::to_string).collect();
    assert_eq!(
        chain,
        vec!["i/o error: disk gone".to_string(), "disk gone".to_string()]
    );
}
