//! Run the same previous-player controls for raw AAC and MPEG Layer I and II.
//! The recordings cover both clocks,
//! channel layouts and packet padding.

/// Files have a single audio stream,
/// no container time offsets,
/// and one tick per frame.
use crate::mp3_speed_tests::{
    time,
    verify,
};

/// Verify samples through EOF for the raw stream fixtures.
#[test]
fn elementary_matches_the_previous_samples() {
    verify(
        "slope.mp1",
        include_bytes!("../../../music-player/desktop-app/fixture/slope.mp1"),
    );
    verify(
        "tone.mp2",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.mp2"),
    );
    verify(
        "seek.mp2",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.mp2"),
    );
    verify(
        "tone.aac",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.aac"),
    );
    verify(
        "seek.aac",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.aac"),
    );
}

/// Verify samples through EOF before comparing the time taken for each operation.
#[test]
fn elementary_start_playback_and_seek_meet_the_previous_cost() {
    let mut failures = Vec::new();
    time(
        "slope.mp1",
        include_bytes!("../../../music-player/desktop-app/fixture/slope.mp1"),
        &mut failures,
    );
    time(
        "tone.mp2",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.mp2"),
        &mut failures,
    );
    time(
        "seek.mp2",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.mp2"),
        &mut failures,
    );
    time(
        "tone.aac",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.aac"),
        &mut failures,
    );
    time(
        "seek.aac",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.aac"),
        &mut failures,
    );
    assert!(
        failures.is_empty(),
        "elementary audio speed checks failed {failures:?}"
    );
}

/// Include bounded read counts and speed for the duration estimate in File details.
#[path = "elementary_metadata_speed.rs"]
mod metadata;
