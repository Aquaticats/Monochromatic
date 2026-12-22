//! Unit tests for the RFC 6455 accept derivation.

/// The production handshake helper under test.
use super::*;

/// The RFC 6455 sample key derives its documented accept value.
#[test]
fn computes_the_rfc6455_accept_value() {
    assert_eq!(
        websocket_accept("dGhlIHNhbXBsZSBub25jZQ=="),
        "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
    );
}
