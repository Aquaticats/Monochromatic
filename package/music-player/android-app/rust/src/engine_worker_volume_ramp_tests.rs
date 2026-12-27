//! Host tests of the app-volume ramp used by the audio callback.

use super::*;

/// Frames per second used by the invented stream.
const SAMPLE_RATE: u32 = 48_000;
/// Interleaved channels of the invented stereo stream.
const CHANNELS: u16 = 2;
/// Unit sample amplitude for observing the applied multiplier.
const UNIT_SAMPLE: f32 = 1.0;
/// A changed volume the ramp moves to.
const LOWER_VOLUME: f32 = 0.25;

/// One stereo frame of unit samples.
fn frame() -> Vec<f32> {
    return vec![UNIT_SAMPLE; usize::from(CHANNELS)];
}

/// A settled volume change snaps the first heard frame and ends its movement.
#[test]
fn a_snapped_change_uses_the_new_volume_on_the_next_frame() {
    let mut ramp = VolumeRamp::new(SAMPLE_RATE, 1.0);
    ramp.set_target(LOWER_VOLUME, true);
    let mut samples = frame();
    ramp.apply(&mut samples, CHANNELS);
    assert_eq!(samples, vec![LOWER_VOLUME; 2]);
}

/// A change after sound was heard starts at the old volume and reaches the target within the short ramp.
#[test]
fn a_change_after_sound_moves_over_the_short_ramp() {
    let mut ramp = VolumeRamp::new(SAMPLE_RATE, 1.0);
    let mut first = frame();
    ramp.apply(&mut first, CHANNELS);
    ramp.set_target(LOWER_VOLUME, false);
    let mut first_changed = frame();
    ramp.apply(&mut first_changed, CHANNELS);
    assert_eq!(first_changed, vec![1.0; 2], "the first frame does not jump");
    let ramp_frames: usize = (SAMPLE_RATE * VOLUME_RAMP_MILLIS / 1_000) as usize;
    let mut rest: Vec<f32> = vec![1.0; ramp_frames * usize::from(CHANNELS)];
    ramp.apply(&mut rest, CHANNELS);
    let last_frame = rest.len() - usize::from(CHANNELS);
    assert_eq!(
        rest[last_frame], LOWER_VOLUME,
        "the ramp reaches its target in five milliseconds"
    );
}

/// Zero percent produces only positive zeros.
#[test]
fn zero_volume_writes_only_positive_zeros() {
    let mut ramp = VolumeRamp::new(SAMPLE_RATE, 1.0);
    ramp.set_target(0.0, true);
    let mut samples: Vec<f32> = vec![-1.0, 0.75, -0.25, 0.5];
    ramp.apply(&mut samples, CHANNELS);
    assert!(samples.iter().all(|sample| return sample.to_bits() == 0));
}

/// An invalid volume leaves the previous one in place.
#[test]
fn a_non_finite_volume_is_ignored() {
    let mut ramp = VolumeRamp::new(SAMPLE_RATE, 0.5);
    ramp.set_target(f32::NAN, true);
    let mut samples = frame();
    ramp.apply(&mut samples, CHANNELS);
    assert_eq!(samples, vec![0.5; 2]);
}
