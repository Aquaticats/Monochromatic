//! FLAC File details duration recovery and metadata blocks.

use super::read;
use crate::AudioFileFacts;

/// A missing STREAMINFO sample count falls back to the final frame header.
#[test]
fn missing_sample_count_uses_the_final_frame_header() {
    let original = include_bytes!("../../../music-player/desktop-app/fixture/tone.flac");
    let mut bytes = original.to_vec();
    bytes[21] &= 0xf0;
    bytes[22..26].fill(0);
    let mut output = AudioFileFacts::default();
    read(&mut std::io::Cursor::new(bytes), &mut output).expect("complete FLAC");
    assert_eq!(output.duration_secs, Some(0.3));
}
