//! D203 compares the integrated Apple Lossless route with the former player.
//! Keep startup,
//! sustained playback and seeking as separate requirements.
//! The reference reads and decodes through the pinned Symphonia fork.

use crate::previous_player;
use crate::previous_seek::Previous;
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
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
use std::hint::black_box;
use std::io::Cursor;
use std::time::{
    Duration,
    Instant,
};

type Player = Track<Cursor<&'static [u8]>>;

/// The standalone reader has no outside decoder factory to fall back to.
fn open(bytes: &'static [u8]) -> Box<Player> {
    let Opened::Ready(player) = Opened::open(Cursor::new(bytes), Access::Complete).expect("probe")
    else {
        panic!("shared player did not recognize Apple Lossless");
    };
    assert!(matches!(*player, Track::Mp4(_)));
    return player;
}

/// Read a cold track through first audio or through EOF.
fn play(
    bytes: &'static [u8],
    first: bool,
) -> Vec<f32> {
    let mut opened = open(bytes);
    let mut samples = Vec::new();
    loop {
        let chunk = opened.next_chunk().expect("ALAC playback");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

/// One seek includes delivery of the first audible samples at the target.
fn jump(
    player: &mut Player,
    frame: usize,
) -> Vec<f32> {
    let seconds = frame as f64 / f64::from(player.rate());
    player.seek_seconds(seconds).expect("seek");
    return player.next_chunk().expect("ALAC after seek");
}

const SUBJECT: usize = 1;
const ARMS: usize = 3;
const PHASES: [&str; 3] = ["first", "whole", "seek"];

/// What:
/// Keep a pair of opened tracks for seek comparisons only.
/// Why:
/// A jump should measure packet location and decoding without reopening the file.
/// In TypeScript,
/// `const timers = [firstSound(), wholeTrack(), repeatedJumps()]`.
struct Batch {
    source: &'static [u8],
    candidate: Box<Player>,
    previous: Previous,
    targets: [usize; 4],
    passes: usize,
}

impl TakeATurn for Batch {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let mut timings = Vec::new();
        for first in [true, false] {
            let started = Instant::now();
            for _ in 0..self.passes {
                if arm == SUBJECT {
                    black_box(play(black_box(self.source), first));
                } else {
                    black_box(previous_player::decode(black_box(self.source), first));
                }
            }
            timings.push(started.elapsed());
        }
        let started = Instant::now();
        for _ in 0..self.passes {
            for target in self.targets {
                if arm == SUBJECT {
                    black_box(jump(&mut self.candidate, target));
                } else {
                    black_box(self.previous.at(target));
                }
            }
        }
        timings.push(started.elapsed());
        return timings;
    }
}

/// Verify all PCM and run a repeated control on either side of the candidate.
fn check(
    name: &str,
    source: &'static [u8],
    failures: &mut Vec<String>,
) {
    let expected = previous_player::decode(source, false);
    assert!(!expected.is_empty());
    assert_eq!(play(source, false), expected);
    assert_eq!(play(source, true), previous_player::decode(source, true));
    let mut candidate = open(source);
    let mut previous = Previous::open(source);
    let channels = usize::from(candidate.channels());
    let frames = expected.len() / channels;
    assert_eq!(
        candidate.duration_secs(),
        frames as f64 / f64::from(candidate.rate())
    );
    // Alternate directions and include the partial final packet.
    let targets = [frames * 3 / 4, frames / 3, frames - 1, frames / 2];
    for target in targets {
        let actual = jump(&mut candidate, target);
        let offset = target * channels;
        assert!(!actual.is_empty());
        assert_eq!(actual, expected[offset..offset + actual.len()]);
        assert_eq!(actual, previous.at(target));
    }
    eprintln!("{name}: {frames} frames, {channels} channels, every sample equal");
    let mut batch = Batch {
        source,
        candidate,
        previous,
        targets,
        // Same output budget and upper bound as the player's other cold-open checks.
        passes: (2_000_000 / expected.len()).clamp(1, 128),
    };
    let mut turns = Turns::after_warm_up(&mut batch, ARMS, 1);
    turns.take_rounds(&mut batch, ARMS * ARMS);
    for (index, phase) in PHASES.iter().enumerate() {
        let verdict = judge(
            &turns,
            index,
            &WhichArms {
                subject: vec![SUBJECT],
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

#[test]
fn apple_lossless_matches_all_samples_and_meets_previous_player_speed() {
    let mut failures = Vec::new();
    check(
        "tone.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a"),
        &mut failures,
    );
    check(
        "seek.alac.m4a",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.alac.m4a"),
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
