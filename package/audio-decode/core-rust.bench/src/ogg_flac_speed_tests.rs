//! Include Ogg CRC checks and packet assembly in the lossless timing gate.

/// The previous player's FLAC and Ogg clocks both count frames per channel.
#[test]
fn ogg_flac_matches_the_previous_samples() {
    crate::mp3_speed_tests::verify(
        "tone-flac.oga",
        include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga"),
    );
}

/// The previous player's FLAC and Ogg clocks both count frames per channel.
#[test]
fn ogg_flac_start_playback_and_seek_meet_the_previous_cost() {
    let mut failures = Vec::new();
    crate::mp3_speed_tests::time(
        "tone-flac.oga",
        include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga"),
        &mut failures,
    );
    assert!(
        failures.is_empty(),
        "Ogg FLAC speed checks failed {failures:?}"
    );
}
