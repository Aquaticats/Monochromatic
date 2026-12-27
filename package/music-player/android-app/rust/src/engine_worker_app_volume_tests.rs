//! Host tests of the app-volume percentage on the samples that leave the worker.

use super::test_output::{
    FakeSpeaker,
    TRACK_RATE,
    wav_track,
};
use super::*;
use truepeak_core::app_volume::{
    FULL_APP_VOLUME,
    gain_of_app_volume,
};

/// A sample of a test track as 16-bit PCM and the value the decoder makes of it.
const HALF: i16 = i16::MAX / 2 + 1;
/// The decoded value of [HALF].
const HALF_VALUE: f32 = 0.5;
/// A second sample value,
/// told apart from the first by its sign.
const OTHER: i16 = -(HALF / 2);
/// The decoded value of [OTHER].
const OTHER_VALUE: f32 = -0.25;
/// The starting track-level gain the invented tracks use.
const TRACK_GAIN: f32 = 0.75;
/// The percentages whose samples are compared,
/// full volume first as the bit-for-bit reference.
const PERCENTAGES: [u8; 5] = [100, 40, 10, 1, 0];

/// A worker with nothing loaded,
/// the stand-in speaker,
/// and its control block.
fn idle_worker() -> (WorkerState<FakeSpeaker>, FakeSpeaker, Arc<Control>) {
    let speaker = FakeSpeaker::default();
    let state = WorkerState::new(speaker.clone());
    return (state, speaker, Arc::new(Control::new()));
}

/// Decodes until the ring takes no more or the track has no more.
fn fill(
    state: &mut WorkerState<FakeSpeaker>,
    control: &Control,
) {
    while pump(state, control) {}
}

/// Writes one app percentage into the control block as the shared Rust gain.
fn set_app_volume(
    control: &Control,
    percent: u8,
) {
    control
        .volume_bits
        .store(gain_of_app_volume(percent).to_bits(), Ordering::Relaxed);
}

/// One played block of [frames] mono samples.
fn pull(
    speaker: &FakeSpeaker,
    frames: usize,
) -> Vec<f32> {
    return speaker.pull(frames).expect("an output is open");
}

/// At 100% every sample is bit for bit the one an engine without the slider produces.
#[test]
fn full_app_volume_leaves_every_sample_bit_for_bit_as_without_the_slider() {
    let pattern: [i16; 8] = [HALF, OTHER, HALF, HALF, OTHER, OTHER, HALF, OTHER];
    let (mut plain_state, plain_speaker, plain_control) = idle_worker();
    let (mut full_state, full_speaker, full_control) = idle_worker();
    plain_control.playing.store(true, Ordering::Release);
    full_control.playing.store(true, Ordering::Release);
    set_app_volume(&full_control, FULL_APP_VOLUME);
    handle_load(
        &mut plain_state,
        &plain_control,
        wav_track(&pattern),
        TRACK_GAIN,
    );
    handle_load(
        &mut full_state,
        &full_control,
        wav_track(&pattern),
        TRACK_GAIN,
    );
    fill(&mut plain_state, &plain_control);
    fill(&mut full_state, &full_control);
    let plain = pull(&plain_speaker, pattern.len());
    let full = pull(&full_speaker, pattern.len());
    assert!(plain.iter().any(|sample| return *sample != 0.0));
    for (index, (plain_sample, full_sample)) in plain.iter().zip(full.iter()).enumerate() {
        assert_eq!(
            plain_sample.to_bits(),
            full_sample.to_bits(),
            "sample {index} differs at 100%"
        );
    }
}

/// Zero percent writes only positive zeros while the place and the end still advance.
#[test]
fn zero_app_volume_gives_only_zeros_while_the_place_goes_on() {
    let frames: usize = 16;
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    set_app_volume(&control, 0);
    handle_load(
        &mut state,
        &control,
        wav_track(&[HALF; 16]),
        TRACK_GAIN,
    );
    fill(&mut state, &control);
    let mut played: usize = 0;
    while played < frames {
        fill(&mut state, &control);
        let block = pull(&speaker, 4);
        for sample in &block {
            assert_eq!(*sample, 0.0);
            assert_eq!(sample.to_bits(), 0, "zero percent writes positive zeros");
        }
        played += block.len();
    }
    assert_eq!(control.frames_played.load(Ordering::Acquire), frames as u64);
    let _ = pull(&speaker, 4);
    assert!(control.ended.load(Ordering::Acquire));
}

/// The very first sample after a start already carries the kept app volume.
#[test]
fn the_first_sample_after_a_start_already_has_the_kept_volume() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    set_app_volume(&control, 40);
    handle_load(&mut state, &control, wav_track(&[HALF; 4]), 0.5);
    fill(&mut state, &control);
    let block = pull(&speaker, 4);
    let expected: f32 = (HALF_VALUE * 0.5f32) * gain_of_app_volume(40);
    for sample in &block {
        assert_eq!(*sample, expected);
    }
}

/// Crossing to the next song keeps the app percentage on its first sample too.
#[test]
fn crossing_to_the_next_song_keeps_the_app_volume() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    set_app_volume(&control, 40);
    handle_load(&mut state, &control, wav_track(&[HALF; 4]), TRACK_GAIN);
    fill(&mut state, &control);
    let first = pull(&speaker, 4);
    let expected: f32 = (HALF_VALUE * TRACK_GAIN) * gain_of_app_volume(40);
    assert_eq!(first[0], expected);
    handle_load(&mut state, &control, wav_track(&[OTHER; 4]), 0.5);
    fill(&mut state, &control);
    let second = pull(&speaker, 4);
    let expected_next: f32 = (OTHER_VALUE * 0.5f32) * gain_of_app_volume(40);
    assert_eq!(second[0], expected_next);
}

/// For every percentage the track level,
/// its crossing and a measurement stay the same,
/// while the samples
/// carry exactly the shared app gain.
#[test]
fn song_level_crossing_and_measurement_stay_same_at_every_percentage() {
    let interleaved: [f32; 8] = [0.5, -0.25, 0.25, -0.125, 0.5, -0.25, 0.25, -0.125];
    let measured = crate::truepeak::true_peak_interleaved(&interleaved, 2);
    let mut baseline: Option<Vec<f32>> = None;
    for percent in PERCENTAGES {
        let (mut state, speaker, control) = idle_worker();
        control.playing.store(true, Ordering::Release);
        set_app_volume(&control, percent);
        handle_load(
            &mut state,
            &control,
            wav_track(&[HALF, OTHER, HALF, OTHER]),
            TRACK_GAIN,
        );
        fill(&mut state, &control);
        let block = pull(&speaker, 4);
        let reference = baseline.get_or_insert_with(|| {
            return block.clone();
        });
        let gain = gain_of_app_volume(percent);
        for (index, sample) in block.iter().enumerate() {
            assert_eq!(
                *sample,
                reference[index] * gain,
                "percentage {percent} sample {index} carries the shared app gain"
            );
        }
        assert_eq!(control.norm.norm_gain(), TRACK_GAIN);
        assert_eq!(
            crate::truepeak::true_peak_interleaved(&interleaved, 2),
            measured
        );
        handle_load(&mut state, &control, wav_track(&[OTHER; 4]), 0.5);
        fill(&mut state, &control);
        let next = pull(&speaker, 4);
        let expected_next: f32 = (OTHER_VALUE * 0.5f32) * gain;
        assert_eq!(
            next[0], expected_next,
            "percentage {percent} keeps the app gain across the song crossing"
        );
    }
}

/// Zero percent silences a loud tone in 64-frame blocks within a hundredth of a second.
#[test]
fn zero_app_volume_silences_a_loud_tone_after_a_hundredth_of_a_second() {
    let (mut state, speaker, control) = idle_worker();
    control.playing.store(true, Ordering::Release);
    handle_load(&mut state, &control, wav_track(&vec![HALF; 256]), 1.0);
    fill(&mut state, &control);
    let before = pull(&speaker, 64);
    assert!(before.iter().any(|sample| return *sample != 0.0));
    set_app_volume(&control, 0);
    fill(&mut state, &control);
    let first = pull(&speaker, 64);
    assert!(
        first.iter().any(|sample| return *sample != 0.0),
        "the stage moves instead of jumping to zero"
    );
    fill(&mut state, &control);
    let second = pull(&speaker, 64);
    let after_hundredth: usize = (TRACK_RATE as usize / 100) - 64;
    for sample in &second[after_hundredth..] {
        assert_eq!(*sample, 0.0);
        assert_eq!(sample.to_bits(), 0, "silence is positive zero");
    }
    fill(&mut state, &control);
    let third = pull(&speaker, 64);
    assert!(third.iter().all(|sample| return sample.to_bits() == 0));
}
