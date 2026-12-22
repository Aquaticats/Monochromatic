//! Unit tests for WebSocket close payloads.

/// The production frame helpers under test.
use super::*;

/// Close payloads carry the code and truncate reasons at the control-frame limit.
#[test]
fn encodes_close_code_and_truncated_reason() {
    let payload = close_payload(1011, "helper failed because the bus closed");
    assert_eq!(payload.len(), 2 + "helper failed because the bus closed".len());
    assert_eq!(u16::from_be_bytes([payload[0], payload[1]]), 1011);
    assert_eq!(peer_close_code(&payload), 1011);
    let long = close_payload(1002, &"x".repeat(300));
    assert_eq!(long.len(), 125);
    assert_eq!(peer_close_code(&long), 1002);
    assert_eq!(peer_close_code(&[]), 1000);
}
