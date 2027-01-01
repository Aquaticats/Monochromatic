//! Isolate MP4 container work from codec cost.
//! Also compare decoded playback.
//! This measures the candidate reader independently of the production route.

use crate::previous_player;
#[path = "mp4_original_aac.rs"]
mod original_aac;

use crate::compare_playback_cost::{
    CANDIDATE,
    compare_turns,
};
use monochromatic_audio_decode::mp4::Reader;
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};
use symphonia::core::{
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};

#[path = "mp4_decode_for_comparison.rs"]
mod decode;

/// Include track selection,
/// but no decoding,
/// on both sides.
fn read(
    bytes: &[u8],
    first: bool,
    candidate: bool,
) -> usize {
    let mut total = 0;
    if candidate {
        let mut reader = Reader::try_open(Cursor::new(bytes), bytes.len())
            .unwrap_or_else(|(_, e)| panic!("reader: {e}"));
        while let Some(packet) = reader.next_packet().expect("packet") {
            total += black_box(packet.bytes).len();
            if first {
                break;
            }
        }
    } else {
        let stream = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let mut reader = symphonia::default::get_probe()
            .probe(&Hint::new(), stream, Default::default(), Default::default())
            .expect("old reader");
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("song")
            .id;
        while let Some(packet) = reader.next_packet().expect("old packet") {
            if packet.track_id == track {
                total += black_box(packet.data.as_ref()).len();
                if first {
                    break;
                }
            }
        }
    }
    return total;
}

struct Batch<'a> {
    bytes: &'a [u8],
    first: bool,
    decode: bool,
    passes: usize,
}

impl TakeATurn for Batch<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let candidate = arm == CANDIDATE;
        let play = if candidate {
            decode::play
        } else {
            previous_player::decode
        };
        let start = Instant::now();
        for _ in 0..self.passes {
            if self.decode {
                black_box(play(black_box(self.bytes), self.first));
            } else {
                black_box(read(black_box(self.bytes), self.first, candidate));
            }
        }
        return vec![start.elapsed()];
    }
}

/// Check packet extraction and decoded samples against the previous player.
fn verify(
    name: &str,
    bytes: &[u8],
) {
    let old = previous_player::decode(bytes, false);
    let pcm = decode::play(bytes, false);
    assert!(!old.is_empty());
    assert_eq!(pcm.len(), old.len(), "{name} sample count");
    let tolerance = original_aac::check(bytes, &pcm);
    assert!(
        pcm.iter()
            .zip(old)
            .all(|(a, b)| return (a - b).abs() <= tolerance),
        "{name} samples"
    );
    for first in [true, false] {
        assert_eq!(read(bytes, first, true), read(bytes, first, false));
    }
}

/// Time packet extraction and decoded playback against the previous player.
fn time(
    name: &str,
    bytes: &[u8],
    failures: &mut Vec<String>,
) {
    let pcm = decode::play(bytes, false);
    let first_frames = decode::play(bytes, true).len();
    assert_ne!(first_frames, 0);
    for first in [true, false] {
        let scope = if first { "first" } else { "whole" };
        let frames = if first { first_frames } else { pcm.len() };
        for decode in [false, true] {
            let work = if decode { "decoded" } else { "packets" };
            // Keep batches of first-packet reads long enough for the clock.
            // The decoder comparison uses the same sample budget as playback_tests.
            let passes = if decode {
                (2_000_000 / frames).clamp(1, 128)
            } else {
                256
            };
            let mut batch = Batch {
                bytes,
                first,
                decode,
                passes,
            };
            compare_turns(&format!("{name} {work} {scope}"), &mut batch, failures);
        }
    }
}

/// Each fixture checks packet extraction and decoding,
/// for first sound and EOF.
#[test]
fn mp4_packets_and_playback_keep_the_old_samples() {
    macro_rules! compare {
        ($name:literal) => {
            verify(
                $name,
                include_bytes!(concat!("../../../music-player/desktop-app/fixture/", $name)),
            )
        };
    }
    compare!("tone-opus.mp4");
    compare!("tone-short-2.5.mp4");
    compare!("tone.aac.m4a");
    compare!("tone-cover.m4a");
    compare!("seek.aac.m4a");
    compare!("tone.alac.m4a");
    compare!("seek.alac.m4a");
    compare!("tone.he-aac.m4a");
    compare!("ticks.he-aac-v2.m4a");
}

/// Each fixture checks packet extraction and decoding,
/// for first sound and EOF.
#[test]
fn mp4_packets_and_playback_meet_the_old_cost() {
    let mut failures = Vec::new();
    macro_rules! compare {
        ($name:literal) => {
            time(
                $name,
                include_bytes!(concat!("../../../music-player/desktop-app/fixture/", $name)),
                &mut failures,
            )
        };
    }
    compare!("tone-opus.mp4");
    compare!("tone-short-2.5.mp4");
    compare!("tone.aac.m4a");
    compare!("tone-cover.m4a");
    compare!("seek.aac.m4a");
    compare!("tone.alac.m4a");
    compare!("seek.alac.m4a");
    compare!("tone.he-aac.m4a");
    compare!("ticks.he-aac-v2.m4a");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
