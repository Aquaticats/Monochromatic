//! Checks that a discontinuous HE-AAC pass cannot overwrite the saved phases.
//! The saved positions are only reliable when they come from continuous playback.

use super::HEADERS;
use crate::aac::Decoder;
use crate::aac::tests::{
    HE,
    header_packet,
};

/// Reuse one real header to fill the ring.
/// The length cap and phase ownership apply even on streams with a header
/// in every packet or a seek that immediately resumes at the expected number.
#[test]
fn a_discontinuous_pass_cannot_replace_phases_or_grow_the_ring() {
    let mut decoder = Decoder::open(HE).expect("HE-AAC");
    let first = header_packet();
    for number in 0..HEADERS as u32 + 2 {
        decoder
            .decode_numbered(number, first, u64::MAX)
            .expect("header");
    }
    let next = HEADERS as u32 + 2;
    decoder.reset();
    decoder
        .decode_numbered(next, first, u64::MAX)
        .expect("resumed packet");
    let mut history = decoder.history.expect("retained");
    assert!(history.before(1).is_none());
    for retained in 2..next {
        assert!(history.before(retained).is_some());
    }
    assert!(history.before(next).is_none());
}
