//! Compare MP3 startup,
//! whole-stream playback and the first audible block after a seek.
//! The two reference arms run the same previous player on exactly the candidate's bytes.

/// What:
/// the existing control handles full playback.
/// The seek control also primes the decoder.
/// Why:
/// seek cost excludes opening the source on both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Previous } from "./mp3_seek_reference";
/// import * as previousPlayer from "./previous_player";
/// ```
#[path = "mp3_seek_reference.rs"]
mod previous;
/// Reuse the same demuxer and decoder as the audio library's other speed controls.
use crate::previous_player;
/// What:
/// use the host-facing playback factory,
/// including signature matching.
/// Why:
/// timing a decoder in isolation would omit file probing and the gapless boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Track, open } from "monochromatic-audio-decode/playback";
/// ```
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
/// What:
/// rotate the candidate and the two old-player arms using the repository's timing policy.
/// Why:
/// no fast case can cancel out a regression in another file or phase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge, Turns } from "monochromatic-speed-comparison-in-turns";
/// ```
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
/// What:
/// use an in-memory cursor,
/// an optimization barrier and a monotonic clock.
/// Why:
/// compare actual audio work independently from filesystem cache state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = performance.now();
/// ```
use std::{
    hint::black_box,
    io::Cursor,
    time::{
        Duration,
        Instant,
    },
};

/// Subject occupies the middle arm,
/// with a copy of the previous player on either side.
const CANDIDATE: usize = 1;
/// One rotation of the existing playback benchmarks includes nine timed rounds.
const ROUNDS: usize = 9;

/// Different phases have different timed boundaries.
#[derive(Clone, Copy)]
enum Phase {
    /// Fresh probe through the first nonempty packet.
    First,
    /// Fresh probe through EOF.
    Whole,
    /// An already open source through the first block beginning at the requested sample.
    Seek(f64),
}

/// Verify that the player takes the new route,
/// even when the input lacks a filename.
fn open(bytes: &[u8]) -> Box<Track<Cursor<&[u8]>>> {
    let Opened::Ready(track) =
        Opened::open(Cursor::new(bytes), Access::Complete).expect("audio open")
    else {
        panic!("native reader must accept a playable recording");
    };
    if bytes.starts_with(b"RIFF") {
        assert!(matches!(*track, Track::Wave(_)));
    } else if bytes.starts_with(b"FORM") {
        assert!(matches!(*track, Track::Aiff(_)));
    } else if bytes.starts_with(b"OggS") {
        assert!(matches!(*track, Track::OggFlac(_)));
    } else if bytes.starts_with(b"caff") {
        assert!(matches!(*track, Track::Caf(_)));
    } else if bytes.starts_with(b"ID3") {
        // Tagged MP3 and FLAC are distinguished by the fixture name in check.
        assert!(matches!(*track, Track::Flac(_) | Track::Mp3(_)));
    } else if bytes.starts_with(&[0]) {
        assert!(matches!(*track, Track::Flac(_)));
    } else if bytes.starts_with(&[0xff]) && bytes[1] & 6 != 2 {
        // Layer bits 01 identify MP3. The remaining sync prefixes here are
        // native AAC, MPEG layer I and layer II.
        assert!(matches!(*track, Track::Elementary(_)));
    } else {
        assert!(matches!(*track, Track::Mp3(_)));
    }
    return track;
}

/// The calling convention and output accumulation match the existing reference helper.
fn shared(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    let mut source = open(bytes);
    let mut output = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("audio block");
        if first {
            return chunk;
        }
        if chunk.is_empty() {
            return output;
        }
        output.extend(chunk);
    }
}

/// Perform the timed seek after priming.
/// Return elapsed time and the exact audible samples.
fn seek(
    bytes: &[u8],
    seconds: f64,
    candidate: bool,
) -> (Duration, Vec<f32>) {
    if candidate {
        let mut source = open(bytes);
        let start = Instant::now();
        source.seek_seconds(seconds).expect("native seek");
        let samples = source.next_chunk().expect("first block after seek");
        return (start.elapsed(), samples);
    }
    let mut prior = previous::Previous::open(bytes);
    let start = Instant::now();
    let samples = prior.seek(seconds);
    return (start.elapsed(), samples);
}

/// One identified operation repeated enough times to compare the same work per arm.
struct Batch<'a> {
    /// One immutable fixture shared between all turns.
    bytes: &'a [u8],
    /// Whether the clock includes startup or begins with a seek.
    phase: Phase,
    /// Number of identical operations during each turn.
    passes: usize,
}

/// Measure only the operation under test.
/// Every returned sample crosses an optimization barrier.
impl TakeATurn for Batch<'_> {
    /// One elapsed-time measurement is returned per turn.
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let candidate = arm == CANDIDATE;
        if let Phase::Seek(seconds) = self.phase {
            let mut total = Duration::ZERO;
            for _ in 0..self.passes {
                let (elapsed, samples) = seek(black_box(self.bytes), seconds, candidate);
                black_box(samples);
                total += elapsed;
            }
            return vec![total];
        }
        let play = if candidate {
            shared
        } else {
            previous_player::decode
        };
        let first = matches!(self.phase, Phase::First);
        let start = Instant::now();
        for _ in 0..self.passes {
            black_box(play(black_box(self.bytes), first));
        }
        return vec![start.elapsed()];
    }
}

/// Require every sample to agree within one signed 16-bit step,
/// as in the Opus comparison.
fn samples_match(
    name: &str,
    prior: &[f32],
    new: &[f32],
) {
    assert!(!prior.is_empty(), "{name} returned no reference samples");
    assert_eq!(prior.len(), new.len(), "{name} sample count");
    // PCM, G.711 and ADPCM samples must agree exactly with the previous player.
    let tolerance = if name.ends_with(".wav")
        || name.ends_with(".aiff")
        || name.ends_with(".aifc")
        || name.ends_with(".oga")
        || name.ends_with(".flac")
        || (name.ends_with(".caf") && name != "tone-aac.caf")
    {
        0.0
    } else {
        1.0 / 32768.0_f32
    };
    assert!(
        prior
            .iter()
            .zip(new)
            .all(|(a, b)| return (a - b).abs() <= tolerance),
        "{name} sample values"
    );
}

/// Match the per-case median and inconclusive-run handling of the MP4 speed tests.
fn timed(
    name: &str,
    phase: Phase,
    bytes: &[u8],
    samples: usize,
    failures: &mut Vec<String>,
) {
    // The other whole-stream gates use this sample budget and cap for startup batches.
    let passes = (2_000_000 / samples).clamp(1, 128);
    let mut batch = Batch {
        bytes,
        phase,
        passes,
    };
    compare_turns(name, &mut batch, failures);
}

/// Apply the same comparison bounds to playback,
/// held starts and peak scans.
pub(super) fn compare_turns(
    name: &str,
    batch: &mut impl TakeATurn,
    failures: &mut Vec<String>,
) {
    let mut turns = Turns::after_warm_up(batch, 3, 1);
    let compare = |observed: &Turns| {
        return judge(
            observed,
            0,
            &WhichArms {
                subject: vec![CANDIDATE],
                control: vec![0, 2],
            },
            Bounds {
                figure: Figure::Middle,
                most_times: 1.0,
                most_control_spread: 1.0,
            },
        );
    };
    turns.take_rounds(batch, ROUNDS);
    let mut verdict = compare(&turns);
    if verdict.verdict == Verdict::SaysNothing {
        // Keep all original measurements when the controls disagree.
        eprintln!("{}", verdict.line(&format!("{name} initial")));
        turns.take_rounds(batch, ROUNDS);
        verdict = compare(&turns);
    }
    let report = verdict.line(name);
    eprintln!("{report}");
    if verdict.verdict != Verdict::Within {
        failures.push(report);
    }
}

/// Check the start,
/// audible end and true midpoint before measuring those operations.
pub(super) fn check(
    name: &str,
    bytes: &[u8],
    failures: &mut Vec<String>,
) {
    let baseline = previous_player::decode(bytes, false);
    let current = shared(bytes, false);
    samples_match(name, &baseline, &current);
    let first = shared(bytes, true);
    samples_match(name, &previous_player::decode(bytes, true), &first);
    let source = open(bytes);
    if name.ends_with(".flac") {
        assert!(matches!(*source, Track::Flac(_)));
    } else if name.ends_with(".mp3") {
        assert!(matches!(*source, Track::Mp3(_)));
    }
    let channels = usize::from(source.channels());
    let midpoint = current.len() / channels / 2;
    let seconds = midpoint as f64 / f64::from(source.rate());
    let (_, prior) = seek(bytes, seconds, false);
    let (_, new) = seek(bytes, seconds, true);
    // An implementation that returned identical but misplaced packets would fail this check.
    let from = midpoint * channels;
    let at_position = &current[from..from + new.len()];
    if name.ends_with(".aac") || name == "tone-aac.caf" {
        // AAC perceptual noise substitution restarts its generator after a seek.
        // Check every output sample against continuous playback at the target.
        samples_match(name, at_position, &new);
    } else {
        assert_eq!(new, at_position, "{name} seek position");
    }
    assert_eq!(new.len(), prior.len(), "{name} samples after seek");
    let sequential = &baseline[from..from + new.len()];
    // At 8 kHz the previous seek returned different samples from the same decoder's
    // continuous playback. The independent FFmpeg controls live in mp3_tests.rs.
    // Use the previous continuous output as the accuracy reference on every track.
    samples_match(name, sequential, &new);
    if name == "seek-8khz.mp3" {
        let previous_error = prior
            .iter()
            .zip(sequential)
            .map(|(sample, expected)| return (sample - expected).abs())
            .fold(0.0_f32, f32::max);
        eprintln!(
            "{name} maximum previous seek error against continuous playback {previous_error}"
        );
    } else {
        samples_match(name, &prior, &new);
    }
    timed(
        &format!("{name} first"),
        Phase::First,
        bytes,
        first.len(),
        failures,
    );
    timed(
        &format!("{name} whole"),
        Phase::Whole,
        bytes,
        current.len(),
        failures,
    );
    timed(
        &format!("{name} seek"),
        Phase::Seek(seconds),
        bytes,
        new.len(),
        failures,
    );
}

/// Stereo MPEG-1,
/// mono MPEG-2 and low-rate MPEG-2.5 exercise different reservoir histories.
#[test]
fn mp3_start_playback_and_seek_meet_the_old_cost() {
    let mut failures = Vec::new();
    check(
        "tone.mp3",
        include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3"),
        &mut failures,
    );
    check(
        "seek.mp3",
        include_bytes!("../../../music-player/desktop-app/fixture/seek.mp3"),
        &mut failures,
    );
    check(
        "seek-8khz.mp3",
        include_bytes!("../../../music-player/desktop-app/fixture/seek-8khz.mp3"),
        &mut failures,
    );
    assert!(failures.is_empty(), "MP3 speed checks failed {failures:?}");
}
