//! Exercise the previous and shared players on identical ALAC packet bytes.
//! Each route has its own first-sound,
//! full playback,
//! seek and peak comparison.

use crate::alac_speed_tests::{
    time,
    verify,
};
use monochromatic_audio_decode::playback::Access;
use std::sync::OnceLock;

#[path = "../../core-rust/src/mp4_fragment_fixture_tests.rs"]
mod fixture;

#[test]
fn held_and_fragmented_mp4_keep_the_samples() {
    // The reference seek interface takes a static source. Keep only the
    // fixture, with no parser state or precomputed output in the timed work.
    const SONG: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");
    static SEGMENTS: OnceLock<Vec<u8>> = OnceLock::new();
    let fragments = SEGMENTS.get_or_init(|| return fixture::fragmented(SONG));
    verify("held ALAC", SONG, Access::Held);
    verify("held fragmented ALAC", fragments, Access::Held);
    verify("fragmented ALAC", fragments, Access::Complete);
}

#[test]
fn held_and_fragmented_mp4_meet_player_speed() {
    // The reference seek interface takes a static source. Keep only the
    // fixture, with no parser state or precomputed output in the timed work.
    const SONG: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");
    static SEGMENTS: OnceLock<Vec<u8>> = OnceLock::new();
    let fragments = SEGMENTS.get_or_init(|| return fixture::fragmented(SONG));
    let mut failures = Vec::new();
    time("held ALAC", SONG, Access::Held, &mut failures);
    time(
        "held fragmented ALAC",
        fragments,
        Access::Held,
        &mut failures,
    );
    time(
        "fragmented ALAC",
        fragments,
        Access::Complete,
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
