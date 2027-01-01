//! D203 Vorbis comparisons use the player's old reader and decoder as both controls.
//! Verify every audible sample before timing startup,
//! a complete drain and repeated seeks.

use crate::compare_playback_cost::{
    CANDIDATE,
    compare_turns,
};
use crate::previous_player;
use crate::previous_seek::Previous;
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};

type Candidate = Track<Cursor<&'static [u8]>>;

/// A complete track must be claimed by the in-process Vorbis decoder.
fn open(data: &'static [u8]) -> Box<Candidate> {
    let Opened::Ready(reader) = Opened::open(Cursor::new(data), Access::Complete).expect("probe")
    else {
        panic!("Vorbis fallback instead of the candidate");
    };
    assert!(matches!(*reader, Track::OggVorbis(_)));
    return reader;
}

/// Include probing,
/// actual synthesis and copying interleaved output through the same boundary.
fn shared(
    bytes: &'static [u8],
    first: bool,
) -> Vec<f32> {
    let mut decoder = open(bytes);
    let mut output = Vec::new();
    loop {
        let chunk = decoder.next_chunk().expect("Vorbis decode");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return output;
        }
        output.extend(chunk);
    }
}

/// One jump includes synthesis of the first samples the listener can hear.
fn jump(
    reader: &mut Candidate,
    target: usize,
) -> Vec<f32> {
    reader
        .seek_seconds(target as f64 / f64::from(reader.rate()))
        .expect("jump");
    return reader.next_chunk().expect("first samples after jump");
}

#[derive(Clone, Copy, Debug)]
enum Operation {
    First,
    Whole,
    Seek,
}

/// Alternate direction and stay more than the old player's 80 ms pre-roll apart.
/// These are relative positions in the same mono or stereo file on every turn.
fn targets(length: usize) -> [usize; 4] {
    return [length * 3 / 4, length / 3, length - 1, length / 2];
}

/// What:
/// Both old arms run the pinned player and the middle arm runs the new player.
/// Why:
/// A previous and a following control reveal drift without timing the correctness checks.
/// In TypeScript,
/// `measure(() => playOrSeek(arm))`.
struct Batch {
    bytes: &'static [u8],
    operation: Operation,
    passes: usize,
    old: Previous,
    shared: Box<Candidate>,
    jumps: [usize; 4],
}

impl TakeATurn for Batch {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let candidate = arm == CANDIDATE;
        let start = Instant::now();
        for _ in 0..self.passes {
            match self.operation {
                Operation::First | Operation::Whole => {
                    let first = matches!(self.operation, Operation::First);
                    if candidate {
                        black_box(shared(black_box(self.bytes), first));
                    } else {
                        black_box(previous_player::decode(black_box(self.bytes), first));
                    }
                }
                Operation::Seek => {
                    for frame in self.jumps {
                        if candidate {
                            black_box(jump(&mut self.shared, frame));
                        } else {
                            black_box(self.old.at(frame));
                        }
                    }
                }
            }
        }
        return vec![start.elapsed()];
    }
}

/// The two implementations use independent float transforms.
/// Apply the same signed 16-bit step bound as the other lossy codec comparisons.
fn compare_pcm(
    old: &[f32],
    new: &[f32],
) -> f32 {
    assert!(!old.is_empty());
    assert_eq!(old.len(), new.len());
    let mut largest = 0.0_f32;
    for (&a, &b) in old.iter().zip(new) {
        let difference = (a - b).abs();
        assert!(difference.is_finite());
        largest = largest.max(difference);
    }
    assert!(largest <= 1.0 / 32_768.0, "sample error {largest}");
    return largest;
}

/// Check a single operation,
/// never averaging a slower operation into a faster one.
fn measure(
    name: &str,
    batch: &mut Batch,
    failures: &mut Vec<String>,
) {
    compare_turns(&format!("{name} {:?}", batch.operation), batch, failures);
}

/// Check every decoded sample and seek result against the previous player.
fn verify(
    name: &str,
    bytes: &'static [u8],
) {
    let reference = previous_player::decode(bytes, false);
    let candidate = shared(bytes, false);
    let error = compare_pcm(&reference, &candidate);
    let mut player = open(bytes);
    let width = usize::from(player.channels());
    let frames = candidate.len() / width;
    assert_eq!(
        player.duration_secs(),
        frames as f64 / f64::from(player.rate())
    );
    let first = shared(bytes, true);
    compare_pcm(&previous_player::decode(bytes, true), &first);
    let jumps = targets(frames);
    let mut old = Previous::open(bytes);
    for target in jumps {
        let baseline = old.at(target);
        let actual = jump(&mut player, target);
        let begin = target * width;
        assert_eq!(actual, candidate[begin..begin + actual.len()]);
        compare_pcm(&baseline, &actual);
    }
    eprintln!("{name}: {frames} frames, {width} channels, maximum absolute error {error}");
}

/// Time startup,
/// complete drain and repeated seeks against the previous player.
fn time(
    name: &str,
    bytes: &'static [u8],
    failures: &mut Vec<String>,
) {
    let candidate = shared(bytes, false);
    let first = shared(bytes, true);
    let player = open(bytes);
    let width = usize::from(player.channels());
    let frames = candidate.len() / width;
    let jumps = targets(frames);
    let old = Previous::open(bytes);
    let mut batch = Batch {
        bytes,
        jumps,
        old,
        shared: player,
        operation: Operation::First,
        passes: 0,
    };
    for operation in [Operation::First, Operation::Whole, Operation::Seek] {
        // Use the same roughly 8 MiB output budget and cold-open bound as playback_tests.
        let samples = match operation {
            Operation::First => first.len(),
            Operation::Whole => candidate.len(),
            Operation::Seek => first.len() * jumps.len(),
        };
        batch.operation = operation;
        batch.passes = (2_000_000 / samples).clamp(1, 128);
        measure(name, &mut batch, failures);
    }
}

#[test]
fn vorbis_pcm_matches_the_previous_player() {
    verify(
        "tone.ogg",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg"),
    );
    verify(
        "seek.ogg",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.ogg"),
    );
}

#[test]
fn vorbis_pcm_startup_whole_track_and_seeks_meet_the_previous_player() {
    let mut failures = Vec::new();
    time(
        "tone.ogg",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg"),
        &mut failures,
    );
    time(
        "seek.ogg",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.ogg"),
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
