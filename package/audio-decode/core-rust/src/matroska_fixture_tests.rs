// SPDX-License-Identifier: LGPL-3.0-or-later
//! The player's existing Matroska and WebM files exercise track selection and timing.
//! Reference sizes come from FFmpeg n9.1 decoding the first audio stream as interleaved f32le.

/// Exercise the same public reader the apps can use.
use super::OpusReader;
/// The packet's declared frame count must match the actual decoder output.
use crate::opus::{
    Channels,
    Decoder,
    RATE,
};
/// Load the existing fixture directly without copying video into memory.
use std::fs::File;
/// Unsupported codecs need to remain distinguishable from damaged input.
use std::io::ErrorKind;
/// Locate fixture files regardless of test runner working directory.
use std::path::Path;
/// Time a complete packet traversal of a file containing both video and sound.
use std::time::Instant;

/// The shared fixture folder used by both music players.
fn fixture(name: &str) -> File {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../music-player/desktop-app/fixture")
        .join(name);
    return File::open(path).expect("player fixture");
}

/// What:
///     Inspect each packet with the Rust decoder,
///     including packets with no retained samples.
/// Why:
///     A fully discarded first packet is needed to establish the codec's prediction history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const packet of reader) { decode(packet.data); frames += keptFrames(packet); }
/// ```
#[test]
fn first_and_last_trims_match_the_reference_for_regular_and_short_opus_packets() {
    // FFprobe packet side data identifies the priming and final padding in frames.
    const DELAY: u32 = 312;
    const PADDING: u32 = 648;
    // The short fixture uses 2.5 ms frames. Its entire first packet is encoder delay.
    const SHORT: u32 = RATE / 400;
    for (file, delay, padding) in [
        ("tone.mka", DELAY, PADDING),
        ("tone.mkv", DELAY, PADDING),
        ("tone.webm", DELAY, PADDING),
        ("tone-short-2.5.mka", SHORT, 0),
    ] {
        let mut reader = OpusReader::open(fixture(file)).expect("Opus header");
        assert_eq!(reader.track_number(), 1);
        assert_eq!(reader.header().channels, 2);
        assert_eq!(u32::from(reader.header().pre_skip), delay);
        assert_eq!(reader.codec_delay_frames(), delay);
        let mut decoder = Decoder::new(Channels::Stereo).expect("Opus layout");
        let mut heard = 0;
        let mut last_padding = 0;
        let mut first = true;
        while let Some(packet) = reader.next_packet().expect("complete block") {
            assert_eq!(packet.start_frame, heard, "{file}");
            assert_eq!(packet.trim_start, if first { delay } else { 0 }, "{file}");
            if first && delay == SHORT {
                assert_eq!(packet.trim_start, packet.decoded_frames);
            }
            let samples = decoder.decode(&packet.data).expect("decodable Opus packet");
            assert_eq!(samples.len(), packet.decoded_frames as usize * 2);
            first = false;
            heard += u64::from(packet.decoded_frames - packet.trim_start - packet.trim_end);
            last_padding = packet.trim_end;
        }
        assert_eq!(last_padding, padding, "{file}");
        // FFmpeg gives 115200 bytes of stereo f32 audio on each of these fixtures.
        assert_eq!(heard * 2 * size_of::<f32>() as u64, 115_200, "{file}");
        assert!(reader.next_packet().expect("terminal EOF").is_none());
    }
}

#[test]
fn measure_monophonic_packet_reads_and_skip_video_across_clusters() {
    // FFmpeg n9.1 mono f32 output sizes for these two fixtures.
    for (file, track, expected_bytes) in [
        ("seek.webm", 1, 230_400),
        ("test-pattern-with-sound.webm", 2, 2_880_000),
    ] {
        let started = Instant::now();
        let mut reader = OpusReader::open(fixture(file)).expect("WebM header");
        let file_bytes = reader.get_ref().metadata().expect("fixture length").len();
        assert!(reader.bytes_read() < file_bytes);
        assert_eq!(reader.header().channels, 1);
        assert_eq!(reader.track_number(), track);
        let mut heard = 0;
        while let Some(packet) = reader.next_packet().expect("cluster") {
            assert_eq!(packet.start_frame, heard, "{file}");
            heard += u64::from(packet.decoded_frames - packet.trim_start - packet.trim_end);
        }
        let elapsed = started.elapsed();
        assert_eq!(heard * size_of::<f32>() as u64, expected_bytes);
        let read = reader.bytes_read();
        if track != 1 {
            // Most of test-pattern-with-sound.webm is VP9. The reader should not load those packets.
            assert!(read < file_bytes / 2, "{read} of {file_bytes}");
        }
        eprintln!(
            "{file} read {read} of {file_bytes} bytes, {heard} audible frames in {elapsed:?}"
        );
    }
}

#[test]
fn unsupported_first_audio_or_picture_only_never_open_as_opus() {
    for name in ["first-sound.mkv", "seek.mka", "picture-only.webm"] {
        let Err(error) = OpusReader::open(fixture(name)) else {
            panic!("unexpected Opus track in {name}");
        };
        assert_eq!(error.kind(), ErrorKind::Unsupported, "{name}");
    }
}
