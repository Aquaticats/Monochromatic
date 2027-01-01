//! Compare Matroska startup,
//! whole-file playback and actual seeks with the previous player.
//! D203 requires every fixture and phase to meet the control independently.

use crate::compare_playback_cost::compare_turns;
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

/// The old demuxer,
/// decoder and timestamp conversion.
#[path = "matroska_previous.rs"]
mod previous;
use previous::Previous;
use truepeak_core::TruePeakMeter;

/// The other two arms are identical old-player runs on opposite sides of the candidate.
const CANDIDATE: usize = 1;

/// Measured with FFmpeg n9.1 decoding the first audio track to f32le.
/// Frames are output bytes divided by channel count and four bytes per sample.
/// Leading and trailing counts are frames in the previous player's untrimmed output.
struct Case<'data> {
    name: &'static str,
    bytes: &'data [u8],
    rate: u32,
    channels: usize,
    frames: usize,
    leading: usize,
    trailing: usize,
    lossless: bool,
}

impl Case<'_> {
    /// Open all the way through first audible output,
    /// without accepting an older fallback.
    fn open(&self) -> Box<Track<Cursor<&[u8]>>> {
        let Opened::Ready(player) =
            Opened::open(Cursor::new(self.bytes), Access::Complete).expect("source")
        else {
            panic!("{} used the general reader", self.name);
        };
        assert!(matches!(player.as_ref(), Track::Matroska(_)));
        return player;
    }

    /// Interleaved first sound is checked separately from the whole track.
    fn audio(
        &self,
        first: bool,
    ) -> Vec<f32> {
        let mut player = self.open();
        let mut output = player.next_chunk().expect("first sound");
        if !first {
            loop {
                let buffer = player.next_chunk().expect("packet");
                if buffer.is_empty() {
                    break;
                }
                output.extend(buffer);
            }
        }
        return output;
    }

    /// Exercise the streaming true-peak meter on the actual decoded chunks.
    fn peak(&self) -> f32 {
        let mut track = self.open();
        let mut meter = TruePeakMeter::new(self.channels);
        loop {
            let chunk = track.next_chunk().expect("peak measurement");
            if chunk.is_empty() {
                return meter.peak();
            }
            meter.feed(&chunk);
        }
    }

    /// Include a jump backwards and a subsequent forward seek in each timed pass.
    fn targets(&self) -> [usize; 3] {
        return [self.frames * 3 / 4, self.frames / 5, self.frames / 2];
    }

    /// The target is always specified on the trimmed presentation timeline.
    fn seek(
        &self,
        player: &mut Track<Cursor<&[u8]>>,
        target: usize,
    ) -> Vec<f32> {
        player
            .seek_seconds(target as f64 / f64::from(self.rate))
            .expect("seek");
        return player.next_chunk().expect("first chunk at seek target");
    }

    /// Require the entire corresponding PCM window,
    /// including both its first and last samples.
    fn check(
        &self,
        reference: &[f32],
        actual: &[f32],
        label: &str,
    ) {
        assert_eq!(
            reference.len(),
            actual.len(),
            "{} {label} length",
            self.name
        );
        assert!(!actual.is_empty(), "{} {label}", self.name);
        // Against FFmpeg n9.1, both AAC decoders differed by at most f32 epsilon
        // at unity on these fixtures. Their mutual bound is the sum of those two errors.
        // The two Vorbis implementations differed by at most 3.73e-8 on first-sound.mkv.
        let tolerance = if self.lossless {
            0.0
        } else if self.name == "matroska-mp2.mka" {
            // Layer II differed from the previous float decoder by at most 6.19e-7
            // on this fixture, less than six f32 steps at unity.
            6.0 * f32::EPSILON
        } else if self.leading > 0 {
            2.0 * f32::EPSILON
        } else {
            f32::EPSILON
        };
        for (index, (&old, &new)) in reference.iter().zip(actual).enumerate() {
            assert!(
                (new - old).abs() <= tolerance,
                "{} {label} sample {index}: {old} versus {new}",
                self.name
            );
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    /// Time until the first buffer containing audible samples.
    First,
    /// Open,
    /// decode,
    /// interleave and trim to the last retained frame.
    Whole,
    /// Include the streaming meter used for normalization.
    Peak,
    /// Repeated seeks on an already primed source,
    /// through the requested audio packet.
    Seek,
}

struct Batch<'a> {
    case: &'a Case<'a>,
    phase: Phase,
    passes: usize,
    starts: &'a [(i64, i64)],
}

impl TakeATurn for Batch<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let candidate = arm == CANDIDATE;
        let case = black_box(self.case);
        if matches!(self.phase, Phase::Seek) {
            // Exclude startup, which has a separate comparison.
            if candidate {
                let mut track = case.open();
                black_box(track.next_chunk().expect("prime"));
                let start = Instant::now();
                for _ in 0..self.passes {
                    for frame in case.targets() {
                        black_box(case.seek(&mut track, frame));
                    }
                }
                return vec![start.elapsed()];
            }
            let mut prior = Previous::open(case);
            black_box(prior.first());
            let start = Instant::now();
            for _ in 0..self.passes {
                for frame in case.targets() {
                    black_box(prior.seek(frame, self.starts));
                }
            }
            return vec![start.elapsed()];
        }
        let first = matches!(self.phase, Phase::First);
        let start = Instant::now();
        for _ in 0..self.passes {
            if matches!(self.phase, Phase::Peak) {
                if candidate {
                    black_box(case.peak());
                } else {
                    black_box(Previous::open(case).peak());
                }
            } else if candidate {
                black_box(case.audio(first));
            } else if first {
                black_box(Previous::open(case).first());
            } else {
                black_box(Previous::open(case).whole());
            }
        }
        return vec![start.elapsed()];
    }
}

/// Verify the samples of every phase against the previous player.
fn verify(case: &Case<'_>) {
    let starts = Previous::open(case).timeline();
    let mut prior = Previous::open(case);
    let old = prior.whole();
    assert_eq!(old.len(), case.frames * case.channels);
    case.check(&old, &case.audio(false), "whole");
    case.check(&[Previous::open(case).peak()], &[case.peak()], "true peak");
    let mut player = case.open();
    let first = player.next_chunk().expect("first");
    let mut control = Previous::open(case);
    case.check(&control.first(), &first, "first");
    for target in case.targets() {
        let expected = control.seek(target, &starts);
        let actual = case.seek(&mut player, target);
        case.check(&expected, &actual, "after seek");
        let start = target * case.channels;
        case.check(
            &old[start..start + actual.len()],
            &actual,
            "sequential reference after seek",
        );
    }
}

/// Compare the same work in all arms,
/// using the package's existing calibration.
fn time(
    case: Case<'_>,
    failures: &mut Vec<String>,
) {
    let starts = Previous::open(&case).timeline();
    let old = Previous::open(&case).whole();
    let first = case.open().next_chunk().expect("first");
    for phase in [Phase::First, Phase::Whole, Phase::Peak, Phase::Seek] {
        // Match playback_tests' two million samples and 128 opens per turn.
        let work = match phase {
            Phase::First => first.len(),
            Phase::Whole | Phase::Peak => old.len(),
            Phase::Seek => first.len() * case.targets().len() * 4,
        };
        let mut batch = Batch {
            case: &case,
            phase,
            passes: (2_000_000 / work).clamp(1, 128),
            starts: &starts,
        };
        // Preserve every turn. Only an inconclusive pair of controls extends a run.
        compare_turns(&format!("{} {phase:?}", case.name), &mut batch, failures);
    }
}

/// AAC-LC contributes one complete packet of encoder delay.
/// Vorbis removes
/// its own first overlap.
/// Positive DiscardPadding is measured separately.
macro_rules! recording {
    ($name:literal, $rate:literal, $channels:literal, $frames:literal, $front:literal, $back:literal, $exact:literal) => {
        Case {
            name: $name,
            bytes: include_bytes!(concat!("../../../music-player/desktop-app/fixture/", $name)),
            rate: $rate,
            channels: $channels,
            frames: $frames,
            leading: $front,
            trailing: $back,
            lossless: $exact,
        }
    };
}

#[test]
fn matroska_matches_the_previous_samples() {
    // FFmpeg n9.1 skip_samples and discard_padding supply the trim counts
    // for MPEG. Apple Lossless stores a short final frame directly.
    verify(&recording!(
        "matroska-alac.mka",
        48_000,
        2,
        14_400,
        0,
        0,
        true
    ));
    verify(&recording!(
        "matroska-mp2.mka",
        48_000,
        2,
        14_400,
        481,
        95,
        false
    ));
    verify(&recording!(
        "matroska-libmp3lame.mka",
        48_000,
        2,
        14_400,
        1_105,
        623,
        false
    ));
    verify(&recording!(
        "invented-matroska.mka",
        44_100,
        2,
        44_100,
        0,
        0,
        true
    ));
    verify(&recording!(
        "unfinished-matroska.mka",
        8_000,
        1,
        3_072,
        0,
        0,
        true
    ));
    verify(&recording!(
        "first-sound.mkv",
        44_100,
        2,
        44_100,
        0,
        508,
        false
    ));
    verify(&recording!(
        "seek.mka", 22_050, 1, 26_460, 1_024, 164, false
    ));
    verify(&recording!(
        "cues-aac.mka",
        48_000,
        1,
        288_000,
        1_024,
        768,
        false
    ));
    verify(&recording!(
        "halves-aac.mka",
        48_000,
        1,
        768_000,
        1_024,
        0,
        false
    ));
}

#[test]
fn matroska_is_no_slower_for_each_codec_and_phase() {
    let mut failures = Vec::new();
    // FFmpeg n9.1 skip_samples and discard_padding supply the trim counts
    // for MPEG. Apple Lossless stores a short final frame directly.
    time(
        recording!("matroska-alac.mka", 48_000, 2, 14_400, 0, 0, true),
        &mut failures,
    );
    time(
        recording!("matroska-mp2.mka", 48_000, 2, 14_400, 481, 95, false),
        &mut failures,
    );
    time(
        recording!(
            "matroska-libmp3lame.mka",
            48_000,
            2,
            14_400,
            1_105,
            623,
            false
        ),
        &mut failures,
    );
    time(
        recording!("invented-matroska.mka", 44_100, 2, 44_100, 0, 0, true),
        &mut failures,
    );
    time(
        recording!("unfinished-matroska.mka", 8_000, 1, 3_072, 0, 0, true),
        &mut failures,
    );
    time(
        recording!("first-sound.mkv", 44_100, 2, 44_100, 0, 508, false),
        &mut failures,
    );
    time(
        recording!("seek.mka", 22_050, 1, 26_460, 1_024, 164, false),
        &mut failures,
    );
    time(
        recording!("cues-aac.mka", 48_000, 1, 288_000, 1_024, 768, false),
        &mut failures,
    );
    time(
        recording!("halves-aac.mka", 48_000, 1, 768_000, 1_024, 0, false),
        &mut failures,
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Raw PCM covers direct byte-order conversion and long cluster seeks.
#[path = "matroska_pcm.rs"]
mod pcm;
