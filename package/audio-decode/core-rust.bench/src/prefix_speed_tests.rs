//! Exercise the ordinary probe with recognizable audio behind metadata and padding.
//! Each turn includes prefix discovery,
//! then the same FLAC packet work.

/// The same generated FLAC tone after a real ID3v2.4 metadata block and zero padding.
#[test]
fn prefixed_audio_matches_the_previous_samples() {
    let flac = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    // The MP3 control has a ten-byte ID3 header and 35 payload bytes.
    let id3 = &include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3")[..45];
    for (name, tag) in [("id3.flac", id3), ("padding.flac", &[0; 16])] {
        let file = [tag, flac].concat();
        crate::mp3_speed_tests::verify(name, &file);
    }
}

/// The same generated FLAC tone after a real ID3v2.4 metadata block and zero padding.
#[test]
fn prefixed_audio_start_playback_and_seek_meet_the_previous_cost() {
    let flac = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    // The MP3 control has a ten-byte ID3 header and 35 payload bytes.
    let id3 = &include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3")[..45];
    let mut failures = Vec::new();
    for (name, tag) in [("id3.flac", id3), ("padding.flac", &[0; 16])] {
        let file = [tag, flac].concat();
        crate::mp3_speed_tests::time(name, &file, &mut failures);
    }
    assert!(
        failures.is_empty(),
        "prefixed FLAC checks failed {failures:?}"
    );
}
