//! Compare real MP4 playback with the retired desktop FFmpeg source.
//! Linux and Windows can run this when a reference FFmpeg is installed.
//! The comparison includes starting FFmpeg and draining its pipe.
//!
//! What it answers:
//! whether the shared decoder's first sound and whole stream for both HE-AAC profiles take at most as long as
//! the FFmpeg process the desktop player used to start.
//! When to run it:
//! after a change to HE-AAC decoding or to the shared decoder's buffers,
//! on a machine with an installed FFmpeg
//! and in a release build;
//! never in the ordinary suite,
//! which has neither FFmpeg nor a quiet machine assured.
//! How:
//! `cargo nextest run --release --lib --run-ignored only --no-capture -E 'test(both_he_aac_profiles_match_or_beat_the_retired_source)'`.

use crate::decode::{
    PlayerError,
    ffmpeg,
    open,
};
use monochromatic_speed_comparison_in_turns::{
    judging_the_turns::{
        Bounds,
        Figure,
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
    path::Path,
    time::{
        Duration,
        Instant,
    },
};

/// Use the track identifier verified with ffprobe on both MP4 fixtures.
const TRACK: u32 = 1;
const SHARED: usize = 1;

/// Give FFmpeg its already-selected track and duration.
/// The shared path
/// includes the entire MP4 probe on every turn.
struct Comparison<'a> {
    path: &'a Path,
    duration: f64,
}

impl Comparison<'_> {
    /// What:
    /// Time first sound and the complete stream on the same fresh source.
    /// Why:
    /// Neither a large first packet nor deferred setup should hide a slow path.
    /// In TypeScript,
    /// `return { startMs, totalMs, samples }`.
    fn play(
        &self,
        shared: bool,
    ) -> (Vec<Duration>, Vec<f32>) {
        let start = Instant::now();
        let mut reader = if shared {
            open(self.path).expect("shared MP4 source")
        } else {
            ffmpeg::open(
                self.path,
                ffmpeg::Selection::container_track("mov", TRACK, self.duration),
                PlayerError::Unsupported("HE-AAC timing control".to_string()),
            )
            .expect("installed FFmpeg reference")
        };
        let mut pcm = reader.next_chunk().expect("first chunk");
        let first = start.elapsed();
        assert!(!pcm.is_empty());
        loop {
            let next = reader.next_chunk().expect("read playback source");
            if next.is_empty() {
                break;
            }
            pcm.extend(next);
        }
        return (vec![first, start.elapsed()], pcm);
    }
}

impl TakeATurn for Comparison<'_> {
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        let (times, pcm) = self.play(arm == SHARED);
        black_box(pcm);
        return times;
    }
}

#[test]
#[ignore = "needs an installed FFmpeg and the release profile: compares HE-AAC playback in turns against the retired FFmpeg source; run after a change to HE-AAC decoding"]
fn both_he_aac_profiles_match_or_beat_the_retired_source() {
    for path in ["fixture/tone.he-aac.m4a", "fixture/ticks.he-aac-v2.m4a"] {
        let name = Path::new(path);
        let spec = open(name).expect("profile").spec();
        let mut comparison = Comparison {
            path: name,
            duration: spec.duration_secs,
        };
        let (_, old) = comparison.play(false);
        let (_, new) = comparison.play(true);
        assert_eq!(new.len(), old.len(), "{path} sample count");
        // The existing full-scale FLAC reference check bounds every sample at 1e-4.
        // The larger of the two HE-AAC fixture errors was 0.00003464.
        assert!(
            old.iter()
                .zip(&new)
                .all(|(a, b)| return (a - b).abs() <= 1e-4),
            "{path} PCM"
        );
        let arms = WhichArms {
            subject: vec![SHARED],
            control: vec![0, 2],
        };
        let mut turns = Turns::after_warm_up(&mut comparison, 3, 1);
        turns.take_rounds(&mut comparison, 9);
        for (measure, phase) in ["first", "whole"].iter().enumerate() {
            let verdict = judge(
                &turns,
                measure,
                &arms,
                Bounds {
                    figure: Figure::Middle,
                    most_times: 1.0,
                    most_control_spread: 1.0,
                },
            );
            verdict.expect_within(&format!("{path} {phase}"));
        }
    }
}
