//! In-memory release gate for D203.
//! Each case is its own speed requirement.
//! A fresh reader for every pass includes setup and avoids cross-arm caches.

use crate::previous_player;
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
};
use monochromatic_speed_comparison_in_turns::{
    judging_the_turns::{
        Bounds,
        Figure,
        Verdict,
        WhichArms,
        judge,
    },
    taking_turns::{
        TakeATurn,
        Turns,
    },
};
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};

/// What:
/// Require the player to actually use the replacement rather than a fallback.
/// Why:
/// A benchmark of the old decoder against itself would silently pass.
/// In TypeScript,
/// `const track = open(new Cursor(bytes)); return track.drain()`.
fn shared(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    let Opened::Ready(mut player) =
        Opened::open(Cursor::new(bytes), Access::Complete).expect("probe")
    else {
        panic!("the new reader did not take this input");
    };
    let mut output = Vec::new();
    loop {
        let chunk = player.next_chunk().expect("shared PCM");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return output;
        }
        output.extend(chunk);
    }
}

const NEW: usize = 1;
const ARMS: usize = 3;

/// Each turn performs one batch without mixing the clock overhead into the packet loop.
struct Batch<'a> {
    bytes: &'a [u8],
    passes: usize,
    first: bool,
}

impl TakeATurn for Batch<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let play = if arm == NEW {
            shared
        } else {
            previous_player::decode
        };
        let start = Instant::now();
        for _ in 0..self.passes {
            black_box(play(black_box(self.bytes), self.first));
        }
        return vec![start.elapsed()];
    }
}

/// What:
/// Verify PCM,
/// then time cold starts and whole-file decoding independently.
/// Why:
/// Neither the average across formats nor extra work on one side can hide a regression.
/// In TypeScript,
/// `assert(median(shared) <= median(reference))`.
fn measure(
    name: &str,
    bytes: &[u8],
    is_opus: bool,
    failures: &mut Vec<String>,
) {
    let old = previous_player::decode(bytes, false);
    let new = shared(bytes, false);
    assert!(!old.is_empty(), "{name}: empty control");
    // FFprobe reports 648 frames of DiscardPadding in these recordings.
    // Symphonia retains the fractional millisecond (24 frames) in the last
    // packet. Require FFmpeg's exact f32le byte counts on the Rust side and
    // compare every audible sample against the corresponding old prefix.
    let reference = match name {
        "seek.webm" => Some((230_400, 1)),
        "stretch.webm" => Some((2_880_000, 1)),
        "tone.mka" => Some((115_200, 2)),
        _ => None,
    };
    if let Some((bytes_of_pcm, channels)) = reference {
        let expected = bytes_of_pcm / size_of::<f32>();
        let rate = monochromatic_audio_decode::opus::RATE as usize;
        let extra = channels * (648 % (rate / 1000));
        assert_eq!(old.len(), expected + extra, "{name}: legacy tick rounding");
        assert_eq!(new.len(), expected, "{name}: sample-accurate end");
    } else {
        assert_eq!(old.len(), new.len(), "{name}: sample count");
    }
    // The existing Opus reference check uses a signed 16-bit step. PCM and FLAC are lossless.
    let tolerance = if is_opus { 1.0 / 32_768.0 } else { 0.0 };
    assert!(
        old.iter()
            .zip(&new)
            .all(|(a, b)| return (a - b).abs() <= tolerance),
        "{name}: PCM"
    );
    for first in [true, false] {
        let phase = if first { "first" } else { "whole" };
        let old_chunk = previous_player::decode(bytes, first);
        let new_chunk = shared(bytes, first);
        assert!(!old_chunk.is_empty() && !new_chunk.is_empty());
        // Each side must produce its first actual chunk. Packet sizes can differ.
        let samples = old_chunk.len().max(new_chunk.len());
        eprintln!(
            "{name} {phase} outputs {} vs {} samples",
            new_chunk.len(),
            old_chunk.len()
        );
        // Calibrate by work, not by one noisy clock reading. Roughly 8 MiB of f32
        // samples per pass at most, and at most 128 separate opens per turn.
        let passes = (2_000_000 / samples).clamp(1, 128);
        let mut batch = Batch {
            bytes,
            passes,
            first,
        };
        let mut turns = Turns::after_warm_up(&mut batch, ARMS, 1);
        // The two controls read the same code and inputs and take opposite positions.
        turns.take_rounds(&mut batch, 9);
        let verdict = judge(
            &turns,
            0,
            &WhichArms {
                subject: vec![NEW],
                control: vec![0, 2],
            },
            Bounds {
                figure: Figure::Middle,
                most_times: 1.0,
                most_control_spread: 1.0,
            },
        );
        let report = verdict.line(&format!("{name} {phase}"));
        eprintln!("{report}");
        if verdict.verdict != Verdict::Within {
            failures.push(report);
        }
    }
}

/// Files are compiled into the test so the same artifact can run under Android's shell.
#[test]
fn no_reader_or_decoder_takes_longer_than_the_previous_player() {
    let mut failures = Vec::new();
    macro_rules! compare {
        ($name:literal,$opus:literal) => {
            measure(
                $name,
                include_bytes!(concat!("../../../music-player/desktop-app/fixture/", $name)),
                $opus,
                &mut failures,
            )
        };
    }
    compare!("tone.wav", false);
    compare!("seek.wav", false);
    compare!("tone.flac", false);
    compare!("tone-cover.flac", false);
    compare!("seek.flac", false);
    compare!("loud-32-bit-mid-side.flac", false);
    compare!("invented-flac-768khz.flac", false);
    compare!("tone.opus", true);
    compare!("seek.opus", true);
    compare!("tone-short-2.5.opus", true);
    compare!("seek.webm", true);
    compare!("tone.mka", true);
    compare!("tone-short-2.5.mka", true);
    compare!("stretch.webm", true);
    compare!("offset.opus", true);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
