// What:     Unit tests for `duration_probe.rs`, pulled in by `#[cfg(test)] #[path = "duration_probe_tests.rs"] mod tests;`.
// Why:      The header length must match the decoder's length for the same file (the positive control), and a
//           missing, non-audio, or unidentified input must give `None` rather than a length.

// What:     `use super::*;` imports the header probe into the test scope.
// Why:      The tests call `probe_duration_secs` directly.
use super::*;
use std::path::PathBuf;

use crate::decode::open;

// What:     `fn fixture(name: &str) -> PathBuf` names a committed fixture file under the package.
// Why:      The fixture tones are the real audio the decode tests already use.
fn fixture(name: &str) -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join(name);
}

#[test]
fn probe_matches_the_decoder_length_for_wav() {
    let path = fixture("tone.wav");
    let probed = probe_duration_secs(&path).expect("the WAV header carries a frame count");
    let decoded = open(&path)
        .expect("the WAV fixture decodes")
        .spec()
        .duration_secs;
    assert!(
        (probed - decoded).abs() < 0.01,
        "probed {probed}, decoded {decoded}"
    );
}

#[test]
fn probe_matches_the_decoder_length_for_flac() {
    let path = fixture("tone.flac");
    let probed = probe_duration_secs(&path).expect("the FLAC header carries a frame count");
    let decoded = open(&path)
        .expect("the FLAC fixture decodes")
        .spec()
        .duration_secs;
    assert!(
        (probed - decoded).abs() < 0.01,
        "probed {probed}, decoded {decoded}"
    );
}

#[test]
fn probe_gives_none_for_a_file_that_is_not_audio() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert_eq!(probe_duration_secs(&path), None);
}

#[test]
fn probe_gives_none_for_a_missing_file() {
    let path = fixture("does-not-exist.flac");
    assert_eq!(probe_duration_secs(&path), None);
}

#[test]
fn frames_convert_to_seconds_at_the_sample_rate() {
    let file = monochromatic_audio_file_facts::read_facts(
        File::open(fixture("tone.wav")).expect("WAVE"),
        None,
    )
    .expect("header");
    assert_eq!(file.audio_duration_secs(), Some(14_400.0 / 48_000.0));
}

#[test]
fn no_identified_track_gives_no_length() {
    let facts = monochromatic_audio_file_facts::AudioFileFacts::default();
    assert_eq!(facts.audio_duration_secs(), None);
}
