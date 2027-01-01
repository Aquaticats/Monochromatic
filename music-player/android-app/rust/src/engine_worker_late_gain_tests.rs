//! Host tests of the audio callback's late-gain state.
//!
//! These cases drive the same `TrackGain` and `CallbackGain` values the realtime callback owns,
//! so they check a gain that arrives before the first sample,
//! a late gain after it,
//! a seek rebuild on either side of the first sample,
//! a new track loaded while another plays,
//! and no more than one decibel per second once sound was heard,
//! without AAudio.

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

/// One block holding one whole stereo frame,
/// for checking the very first sample's gain.
fn one_frame() -> Vec<f32> {
    return vec![UNIT_SAMPLE; CHANNELS as usize];
}

/// Assert that every sample in `samples` was scaled by `gain`.
fn assert_all_samples_use(
    samples: &[f32],
    gain: f32,
) {
    assert!(
        samples.iter().all(|sample| return *sample == gain),
        "every sample uses gain {gain}: {samples:?}"
    );
}

/// A fresh track state before any load starts at the unknown-level gain in both slots and heard false.
#[test]
fn a_fresh_track_gain_starts_at_the_unknown_level() {
    let track = TrackGain::new();
    assert_eq!(track.norm_gain().to_bits(), UNMEASURED_START_GAIN.to_bits());
    assert_eq!(
        track.norm_level().to_bits(),
        UNMEASURED_START_GAIN.to_bits()
    );
    assert!(!track.level_heard());
    // A const block checks the two constants once, when the test binary is compiled.
    const { assert!(UNMEASURED_START_GAIN < truepeak_core::CEILING) };
}

/// A late gain moves the level up and down by at most the owner's limit after a sample was heard.
#[test]
fn a_late_gain_moves_the_level_up_and_down_at_no_more_than_one_decibel_per_second() {
    let mut gain = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    // Hear one second at the starting gain so the track is no longer unheard.
    let heard_at = process_one_second(&mut gain, FULL_VOLUME, START_GAIN);
    assert_eq!(heard_at, START_GAIN, "the starting gain is settled");
    assert!(gain.has_heard());

    let mut rose = false;
    for _ in 0..ENOUGH_SECONDS {
        let before = gain.current_gain();
        let after = process_one_second(&mut gain, FULL_VOLUME, LATE_GAIN);
        let change = decibels_between(before, after);
        assert!(
            change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
            "one second rose {change} dB; limit {LIMIT_DB_PER_SECOND}"
        );
        assert!(
            change >= -DB_EPSILON,
            "the rising target never lowers the level"
        );
        if change > DB_EPSILON {
            rose = true;
        }
    }
    assert!(rose, "the level moved toward the higher late gain");
    assert_eq!(
        gain.current_gain(),
        LATE_GAIN,
        "the movement ends exactly at the higher gain"
    );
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
        assert!(
            change <= DB_EPSILON,
            "the falling target never raises the level"
        );
        if change < -DB_EPSILON {
            fell = true;
        }
    }
    assert!(fell, "the level moved toward the lower late gain");
    assert_eq!(
        gain.current_gain(),
        START_GAIN,
        "the movement ends exactly at the lower gain"
    );
}

/// A gain that arrives before the first sample is the level the track starts at at once.
#[test]
fn a_gain_before_the_first_sample_is_the_level_the_track_starts_at() {
    let mut gain = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut first_frame: Vec<f32> = one_frame();
    gain.process_block(&mut first_frame, FULL_VOLUME, LATE_GAIN);
    assert_eq!(gain.current_gain(), LATE_GAIN);
    assert_all_samples_use(&first_frame, LATE_GAIN);
    assert!(gain.has_heard());
}

/// A gain that arrives after the first sample moves by at most the limit instead of snapping.
#[test]
fn a_gain_after_the_first_sample_moves_at_the_one_decibel_limit() {
    let mut gain = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut first_frame: Vec<f32> = one_frame();
    gain.process_block(&mut first_frame, FULL_VOLUME, START_GAIN);
    assert_all_samples_use(&first_frame, START_GAIN);
    assert!(gain.has_heard(), "one played frame marks the track heard");

    let before = gain.current_gain();
    let after = process_one_second(&mut gain, FULL_VOLUME, LATE_GAIN);
    let change = decibels_between(before, after);
    assert!(change > DB_EPSILON, "the level moved toward the late gain");
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "one second moved {change} dB; limit {LIMIT_DB_PER_SECOND}"
    );
    assert!(
        after < LATE_GAIN,
        "the first second did not jump to the late gain"
    );
}

/// A seek before the first Play starts the track at the gain that arrived while it stood paused.
#[test]
fn a_seek_before_the_first_play_plays_the_late_gain_at_once() {
    let track = TrackGain::new();
    track.store_track_starting_gain(START_GAIN);
    track.store_normalization_gain(LATE_GAIN);
    assert!(!track.level_heard(), "the paused track heard no sample yet");

    // A seek rebuilds the output from the slots the control block published.
    let mut rebuilt = track.callback_for_output(SAMPLE_RATE, CHANNELS, FULL_VOLUME);
    let mut first_frame: Vec<f32> = one_frame();
    track.process_block(&mut rebuilt, &mut first_frame, FULL_VOLUME);
    assert_all_samples_use(&first_frame, LATE_GAIN);
    assert_eq!(track.norm_level(), LATE_GAIN);
    assert!(track.level_heard());
}

/// A rebuilt output before the first sample uses the gain that arrived while nothing played.
#[test]
fn a_rebuilt_output_before_the_first_sample_starts_at_the_late_gain() {
    let mut rebuilt = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        LATE_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut first_frame: Vec<f32> = one_frame();
    rebuilt.process_block(&mut first_frame, FULL_VOLUME, LATE_GAIN);
    assert_eq!(rebuilt.current_gain(), LATE_GAIN);
    assert_all_samples_use(&first_frame, LATE_GAIN);
}

/// A rebuilt output after a sample was heard continues from the level that was heard.
#[test]
fn a_rebuilt_output_after_the_first_sample_continues_from_the_heard_level() {
    let mut moving = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let _ = process_one_second(&mut moving, FULL_VOLUME, START_GAIN);
    let saved_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    assert!(
        saved_level > START_GAIN && saved_level < LATE_GAIN,
        "the track is mid movement"
    );

    let mut rebuilt = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        saved_level,
        LATE_GAIN,
        true,
        FULL_VOLUME,
    );
    assert_eq!(
        rebuilt.current_gain(),
        saved_level,
        "the rebuilt output starts at the saved level"
    );
    let mut first_frame: Vec<f32> = one_frame();
    rebuilt.process_block(&mut first_frame, FULL_VOLUME, LATE_GAIN);
    assert_all_samples_use(&first_frame, saved_level);
    let after_level = process_one_second(&mut rebuilt, FULL_VOLUME, LATE_GAIN);
    let change = decibels_between(saved_level, after_level);
    assert!(
        change > DB_EPSILON,
        "the movement continues toward the target after the seek"
    );
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "the continued second moves at most the limit; moved {change} dB"
    );
}

/// A new track loaded while the first plays starts at its own gain and not the first track's level.
#[test]
fn a_second_track_loaded_while_the_first_plays_starts_at_its_own_gain() {
    let mut moving = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let _ = process_one_second(&mut moving, FULL_VOLUME, START_GAIN);
    let mid_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    assert!(
        mid_level > START_GAIN && mid_level < LATE_GAIN,
        "the first track is mid movement"
    );

    // The worker stores the new load's starting gain after the old output closed, and the rebuilt
    // output seeds its callback from those slots.
    let mut next_track = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        NEXT_TRACK_GAIN,
        NEXT_TRACK_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut first_block: Vec<f32> = one_frame();
    next_track.process_block(&mut first_block, FULL_VOLUME, NEXT_TRACK_GAIN);
    assert_eq!(next_track.current_gain(), NEXT_TRACK_GAIN);
    assert_all_samples_use(&first_block, NEXT_TRACK_GAIN);
    let later = process_one_second(&mut next_track, FULL_VOLUME, NEXT_TRACK_GAIN);
    assert_eq!(
        later, NEXT_TRACK_GAIN,
        "the old target does not reach the new track"
    );
}

/// A new load clears the previous track's heard state,
/// so its own early gain snaps into place.
#[test]
fn a_new_track_starts_unheard_after_the_previous_track_played() {
    let track = TrackGain::new();
    track.store_track_starting_gain(START_GAIN);
    let mut first = track.callback_for_output(SAMPLE_RATE, CHANNELS, FULL_VOLUME);
    let mut played: Vec<f32> = vec![UNIT_SAMPLE; SAMPLES_PER_SECOND];
    track.process_block(&mut first, &mut played, FULL_VOLUME);
    assert!(track.level_heard(), "the first track heard sound");
    assert_eq!(track.norm_level(), START_GAIN);

    track.store_track_starting_gain(NEXT_TRACK_GAIN);
    assert!(!track.level_heard(), "a new load clears the heard state");
    assert_eq!(track.norm_level(), NEXT_TRACK_GAIN);
    assert_eq!(track.norm_gain(), NEXT_TRACK_GAIN);

    // A gain that arrives before the second track's first sample becomes its starting level.
    track.store_normalization_gain(LATE_GAIN);
    let mut second = track.callback_for_output(SAMPLE_RATE, CHANNELS, FULL_VOLUME);
    let mut first_frame: Vec<f32> = one_frame();
    track.process_block(&mut second, &mut first_frame, FULL_VOLUME);
    assert_all_samples_use(&first_frame, LATE_GAIN);
    assert_eq!(track.norm_level(), LATE_GAIN);
    assert!(track.level_heard());
}

/// Pausing plays no frames,
/// so the level stands still and continues from there on resume.
#[test]
fn a_pause_keeps_the_level_where_it_is_during_a_movement() {
    let mut moving = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let _ = process_one_second(&mut moving, FULL_VOLUME, START_GAIN);
    let paused_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    let mut paused_block: [f32; 0] = [];
    for _ in 0..ENOUGH_SECONDS {
        moving.process_block(&mut paused_block, FULL_VOLUME, LATE_GAIN);
    }
    assert_eq!(
        moving.current_gain(),
        paused_level,
        "a paused output advances no level"
    );
    let resumed_level = process_one_second(&mut moving, FULL_VOLUME, LATE_GAIN);
    let change = decibels_between(paused_level, resumed_level);
    assert!(change > DB_EPSILON, "the movement resumes after the pause");
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "the first resumed second moves at most the limit; moved {change} dB"
    );
}

/// An empty block before the first sample does not mark the track heard.
#[test]
fn a_paused_block_before_the_first_sample_leaves_the_track_unheard() {
    let mut gain = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut empty: [f32; 0] = [];
    gain.process_block(&mut empty, FULL_VOLUME, LATE_GAIN);
    assert!(!gain.has_heard(), "an empty block plays no sample");
    let mut first_frame: Vec<f32> = one_frame();
    gain.process_block(&mut first_frame, FULL_VOLUME, LATE_GAIN);
    assert_all_samples_use(&first_frame, LATE_GAIN);
}

/// A volume change moves through the shared stage over a hundredth of a second while the level keeps its slow path.
#[test]
fn a_volume_change_reaches_its_target_within_a_hundredth_of_a_second_while_the_level_moves() {
    let mut full = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let mut half = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let _ = process_one_second(&mut full, FULL_VOLUME, START_GAIN);
    let _ = process_one_second(&mut half, FULL_VOLUME, START_GAIN);
    let _ = process_one_second(&mut full, FULL_VOLUME, LATE_GAIN);
    let _ = process_one_second(&mut half, FULL_VOLUME, LATE_GAIN);
    assert_eq!(
        full.current_gain(),
        half.current_gain(),
        "both states reached the same level"
    );
    let level_before_full: f32 = full.current_gain();
    let frames: usize = (SAMPLE_RATE / 100) as usize;
    let mut full_samples: Vec<f32> = vec![UNIT_SAMPLE; frames * usize::from(CHANNELS)];
    let mut half_samples: Vec<f32> = vec![UNIT_SAMPLE; frames * usize::from(CHANNELS)];
    full.process_block(&mut full_samples, FULL_VOLUME, LATE_GAIN);
    half.process_block(&mut half_samples, HALF_VOLUME, LATE_GAIN);
    assert!(half_samples[0] < full_samples[0]);
    assert!(half_samples[0] > level_before_full * 0.99);
    let full_last: f32 = *full_samples.last().expect("a frame");
    let half_last: f32 = *half_samples.last().expect("a frame");
    assert!(
        (half_last / full_last - HALF_VOLUME).abs() <= 0.001,
        "the half volume reached its target after a hundredth of a second"
    );
    let change = decibels_between(level_before_full, half.current_gain());
    assert!(
        (0.0..=LIMIT_DB_PER_SECOND + DB_EPSILON).contains(&change),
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

/// The late gain the worker receives becomes the target the callback's state moves toward after sound.
#[test]
fn a_late_gain_stored_by_the_worker_drives_the_callback_movement() {
    let mut gain = CallbackGain::for_output(
        SAMPLE_RATE,
        CHANNELS,
        START_GAIN,
        START_GAIN,
        false,
        FULL_VOLUME,
    );
    let _ = process_one_second(&mut gain, FULL_VOLUME, START_GAIN);
    let target = FakeTarget {
        target: Cell::new(START_GAIN),
    };
    apply_late_gain(&target, LATE_GAIN);
    let before = gain.current_gain();
    let after = process_one_second(&mut gain, FULL_VOLUME, target.target.get());
    let change = decibels_between(before, after);
    assert!(change > DB_EPSILON, "the stored late gain moves the level");
    assert!(
        change <= LIMIT_DB_PER_SECOND + DB_EPSILON,
        "the movement obeys the limit"
    );
}
