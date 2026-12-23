//! Host tests of the audio callback's late-gain state.
//!
//! These cases drive the same `CallbackGain` value the realtime callback owns,
//! so they check the one-decibel-per-second movement,
//! a new load in the middle of a movement,
//! pause,
//! seek rebuilds,
//! and immediate volume without AAudio.

use super::*;
use crate::engine_worker_gain_order::{
    NormalizationGainTarget,
    apply_late_gain,
};
use std::cell::Cell;

/// Frames per second used by the invented audio stream.
const SAMPLE_RATE: u32 = 48_000;
/// Interleaved channels of the invented stereo stream.
const CHANNELS: u16 = 2;
/// Samples in one second of the invented stereo stream.
const SAMPLES_PER_SECOND: usize = SAMPLE_RATE as usize * CHANNELS as usize;
/// The owner's limit of decibel movement per played second.
const LIMIT_DB_PER_SECOND: f64 = 1.0;
/// Decibel scale factor for a linear amplitude ratio.
const DB_PER_LINEAR_FACTOR: f64 = 20.0;
/// Rounding room below the one-decibel limit for float arithmetic.
const DB_EPSILON: f64 = 0.0001;
/// Sample amplitude used to observe the applied gain directly.
const UNIT_SAMPLE: f32 = 1.0;
/// A gain a late measurement resolves for the invented track.
const LATE_GAIN: f32 = 0.75;
/// A lower gain the invented track starts at before moving up.
const START_GAIN: f32 = 0.5;
/// The starting gain of a later invented load.
const NEXT_TRACK_GAIN: f32 = 0.625;
/// Half the user's volume,
/// used to check an immediate volume change.
const HALF_VOLUME: f32 = 0.5;
/// Full user volume.
const FULL_VOLUME: f32 = 1.0;
/// Seconds enough to finish either movement between the invented gains.
const ENOUGH_SECONDS: usize = 8;

/// Return the decibel change from `before` to `after`.
fn decibels_between(
    before: f32,
    after: f32,
) -> f64 {
    return DB_PER_LINEAR_FACTOR * (f64::from(after) / f64::from(before)).log10();
}

/// Process one second of unit samples through `gain` and report the level afterward.
fn process_one_second(
    gain: &mut CallbackGain,
    volume: f32,
    target_gain: f32,
) -> f32 {
    let mut samples: Vec<f32> = vec![UNIT_SAMPLE; SAMPLES_PER_SECOND];
    gain.process_block(&mut samples, volume, target_gain);
    return gain.current_gain();
}

/// One late gain moves the level up and down by at most the owner's limit and ends at the target.
#[test]
fn a_late_gain_moves_the_level_up_and_down_at_no_more_than_one_decibel_per_second() {
    let mut gain = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let mut rose = false;
    for _ in 0..ENOUGH_SECONDS {
        let before = gain.current_gain();
        let after = process_one_second(&mut gain, FULL_VOLUME, LATE_GAIN);
        let change = decibels_between(before, after);
        assert!(
            change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
            "one second rose {change} dB; limit {LIMIT_DB_PER_SECOND}"
        );
        assert!(change >= -DB_EPSILON, "the rising target never lowers the level");
        if change > DB_EPSILON {
            rose = true;
        }
    }
    assert!(rose, "the level moved toward the higher late gain");
    assert_eq!(gain.current_gain(), LATE_GAIN, "the movement ends exactly at the higher gain");
    assert_eq!(gain.target_gain(), LATE_GAIN);

    let mut fell = false;
    for _ in 0..ENOUGH_SECONDS {
        let before = gain.current_gain();
        let after = process_one_second(&mut gain, FULL_VOLUME, START_GAIN);
        let change = decibels_between(before, after);
        assert!(
            change >= -LIMIT_DB_PER_SECOND - DB_EPSILON,
            "one second fell {change} dB; limit {LIMIT_DB_PER_SECOND}"
        );
        assert!(change <= DB_EPSILON, "the falling target never raises the level");
        if change < -DB_EPSILON {
            fell = true;
        }
    }
    assert!(fell, "the level moved toward the lower late gain");
    assert_eq!(gain.current_gain(), START_GAIN, "the movement ends exactly at the lower gain");
}

/// A new load in the middle of a movement starts at its own gain at once.
#[test]
fn a_new_load_in_the_middle_of_a_movement_starts_at_its_own_gain() {
    let mut moving = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let mid_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    assert!(mid_level > START_GAIN && mid_level < LATE_GAIN, "the first track is mid movement");

    // The worker stores the new load's starting gain as both published level and target, and the
    // rebuilt output seeds its callback from those two slots before the new stream starts.
    let mut next_track = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        NEXT_TRACK_GAIN,
        NEXT_TRACK_GAIN,
    );
    let mut first_block: Vec<f32> = vec![UNIT_SAMPLE; CHANNELS as usize];
    next_track.process_block(&mut first_block, FULL_VOLUME, NEXT_TRACK_GAIN);
    assert_eq!(next_track.current_gain(), NEXT_TRACK_GAIN);
    assert!(
        first_block
            .iter()
            .all(|sample| return *sample == NEXT_TRACK_GAIN),
        "the first new sample uses the new track's own gain"
    );
    let later = process_one_second(&mut next_track, FULL_VOLUME, NEXT_TRACK_GAIN);
    assert_eq!(later, NEXT_TRACK_GAIN, "the old target does not reach the new track");
}

/// A seek rebuild keeps the level and target of the track that was moving.
#[test]
fn a_seek_rebuild_keeps_the_level_and_continues_the_movement() {
    let mut moving = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let saved_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    assert!(saved_level > START_GAIN && saved_level < LATE_GAIN, "the track is mid movement");

    let mut rebuilt = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, saved_level, LATE_GAIN);
    assert_eq!(rebuilt.current_gain(), saved_level, "the rebuilt output starts at the saved level");
    let mut first_frame: Vec<f32> = vec![UNIT_SAMPLE; CHANNELS as usize];
    rebuilt.process_block(&mut first_frame, FULL_VOLUME, LATE_GAIN);
    assert!(
        first_frame
            .iter()
            .all(|sample| return *sample == saved_level),
        "the first rebuilt sample uses the level the track had reached"
    );
    let after_level = process_one_second(&mut rebuilt, FULL_VOLUME, LATE_GAIN);
    let change = decibels_between(saved_level, after_level);
    assert!(change > DB_EPSILON, "the movement continues toward the target after the seek");
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "the continued second moves at most the limit; moved {change} dB"
    );
}

/// Pausing plays no frames,
/// so the level stands still and continues from there on resume.
#[test]
fn a_pause_keeps_the_level_where_it_is_during_a_movement() {
    let mut moving = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let paused_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    let mut paused_block: [f32; 0] = [];
    for _ in 0..ENOUGH_SECONDS {
        moving.process_block(&mut paused_block, FULL_VOLUME, LATE_GAIN);
    }
    assert_eq!(moving.current_gain(), paused_level, "a paused output advances no level");
    let resumed_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    let change = decibels_between(paused_level, resumed_level);
    assert!(change > DB_EPSILON, "the movement resumes after the pause");
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "the first resumed second moves at most the limit; moved {change} dB"
    );
}

/// A volume change applies at full strength to the next block while the level keeps its slow rate.
#[test]
fn a_volume_change_applies_at_once_while_the_level_moves() {
    let mut full = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let mut half = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let _ = process_one_second(&mut full, FULL_VOLUME, LATE_GAIN);
    let _ = process_one_second(&mut half, FULL_VOLUME, LATE_GAIN);
    assert_eq!(full.current_gain(), half.current_gain(), "both states reached the same level");
    let level_before_full: f32 = full.current_gain();

    let mut full_samples: Vec<f32> = vec![UNIT_SAMPLE; CHANNELS as usize];
    let mut half_samples: Vec<f32> = vec![UNIT_SAMPLE; CHANNELS as usize];
    full.process_block(&mut full_samples, FULL_VOLUME, LATE_GAIN);
    half.process_block(&mut half_samples, HALF_VOLUME, LATE_GAIN);

    assert_eq!(full_samples[0], level_before_full);
    assert!(
        (half_samples[0] - level_before_full * HALF_VOLUME).abs() <= f32::EPSILON,
        "the volume applies to the very next sample"
    );
    let change = decibels_between(level_before_full, half.current_gain());
    assert!(
        (-DB_EPSILON..=LIMIT_DB_PER_SECOND + DB_EPSILON).contains(&change),
        "the level still moves at most the limit; moved {change} dB"
    );
}

/// A fake gain slot the worker's late-gain step writes its target into.
struct FakeTarget {
    /// Target gain stored by the worker's gain slot.
    target: Cell<f32>,
}

/// Implement the worker's gain slot over the fake cell.
impl NormalizationGainTarget for FakeTarget {
    /// Store the late gain as the target.
    fn store_normalization_gain(
        &self,
        gain: f32,
    ) {
        self.target.set(gain);
    }

    /// Store a new track's starting gain into the same fake slot.
    fn store_track_starting_gain(
        &self,
        gain: f32,
    ) {
        self.target.set(gain);
    }
}

/// The late gain the worker receives becomes the target the callback's state moves toward.
#[test]
fn a_late_gain_stored_by_the_worker_drives_the_callback_movement() {
    let target = FakeTarget {
        target: Cell::new(START_GAIN),
    };
    apply_late_gain(&target, LATE_GAIN);
    let mut gain = CallbackGain::for_output(SAMPLE_RATE, CHANNELS, START_GAIN, START_GAIN);
    let before = gain.current_gain();
    let after = process_one_second(&mut gain, FULL_VOLUME, target.target.get());
    let change = decibels_between(before, after);
    assert!(change > DB_EPSILON, "the stored late gain moves the level");
    assert!(change <= LIMIT_DB_PER_SECOND + DB_EPSILON, "the movement obeys the limit");
}
