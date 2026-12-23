//! What:
//!     Unit tests for the caller-owned late gain change,
//!     its one-decibel-per-second limit,
//!     its exact arrival and degenerate inputs.
//! Why:
//!     The Android realtime audio callback relies on this state to move a late gain without
//!     jumps,
//!     allocations or locks,
//!     and the design's checks require the limit up and down at every listed sample rate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // deno test file for late_gain_change.ts
//! ```

/// Import everything the late gain module exposes to its tests.
/// What:
///     `super::*` brings the constant and the `LateGainChange` type into this child test module.
/// Why:
///     Tests drive the same public surface a caller uses while sitting beside the module it tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lateGain from "./late_gain_change.ts";
/// ```
use super::*;

/// A small relative slack for reading a gain through `f32` samples.
/// What:
///     `relative_tolerance` returns a ratio tolerance of several `f32` ulps,
///     derived from `f32::EPSILON` rather than a typed measurement result.
/// Why:
///     Output samples are `f32`,
///     so their rounded readings can differ from an exact `f64` ratio by a few ulps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tolerance = 8 * Number.EPSILON;
/// ```
fn relative_tolerance() -> f64 {
    return 8.0 * f64::from(f32::EPSILON);
}

/// The largest linear ratio one second of sound may move.
/// What:
///     `max_second_ratio` turns `MAX_LEVEL_CHANGE_DB_PER_SECOND` into the linear gain ratio
///     that one second of played sound can cover.
/// Why:
///     Tests compare ratios without calling a logarithm on every frame,
///     and the expectation comes from the named design limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maxRatio = 10 ** (MAX_LEVEL_CHANGE_DB_PER_SECOND / 20);
/// ```
fn max_second_ratio() -> f64 {
    return 10.0_f64.powf(MAX_LEVEL_CHANGE_DB_PER_SECOND / DB_PER_LINEAR_FACTOR);
}

/// The linear ratio one played frame moves at a given sample rate.
/// What:
///     `per_frame_ratio` turns the per-frame share of the named limit into a linear ratio.
/// Why:
///     Tests check that each frame advances by one even decibel step derived from rate and
///     limit,
///     never a typed result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const perFrameRatio = 10 ** ((MAX_LEVEL_CHANGE_DB_PER_SECOND / rate) / 20);
/// ```
fn per_frame_ratio(rate: u32) -> f64 {
    return 10.0_f64.powf(
        (MAX_LEVEL_CHANGE_DB_PER_SECOND / f64::from(rate)) / DB_PER_LINEAR_FACTOR,
    );
}

/// No window of one second moves by more than the named limit,
/// up or down,
/// at every listed rate.
/// What:
///     `no_one_second_window_exceeds_the_limit` runs a ramp through one-second sliding windows
///     at 8000,
/// 44100,
/// 48000,
/// 96000 and 192000 frames per second in both directions.
/// Why:
///     The owner's limit is the core safety requirement for a late gain arriving mid-song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const rate of [8000, 44100, 48000, 96000, 192000]) {
///   // check every one-second window's ratio in both directions
/// }
/// ```
#[test]
fn no_one_second_window_exceeds_the_limit() {
    let rates: [u32; 5] = [8000, 44100, 48000, 96000, 192000];
    let low_gain: f32 = 0.5;
    let high_gain: f32 = 0.7;
    let max_ratio = max_second_ratio();
    let tolerance = relative_tolerance();
    let span_db = DB_PER_LINEAR_FACTOR
        * (f64::from(high_gain) / f64::from(low_gain)).log10();
    for rate in rates {
        let rate_frames = usize::try_from(rate).expect("sample rate fits usize");
        let frames_needed = (span_db / MAX_LEVEL_CHANGE_DB_PER_SECOND
            * f64::from(rate))
        .ceil() as usize;
        let total_frames = frames_needed + rate_frames + 2;
        let expected_per_frame = per_frame_ratio(rate);
        for rising in [true, false] {
            let start_gain = if rising { low_gain } else { high_gain };
            let target_gain = if rising { high_gain } else { low_gain };
            let mut change = LateGainChange::new(rate, 1, start_gain);
            change.set_target(target_gain);
            let mut gains: Vec<f32> = Vec::with_capacity(total_frames);
            for _ in 0..total_frames {
                let mut frame = [1.0_f32];
                change.process(&mut frame, 1.0);
                gains.push(frame[0]);
            }
            for index in 0..gains.len() - rate_frames {
                let earlier = f64::from(gains[index]);
                let later = f64::from(gains[index + rate_frames]);
                let ratio = if rising {
                    later / earlier
                } else {
                    earlier / later
                };
                assert!(
                    ratio <= max_ratio * (1.0 + tolerance),
                    "rate {rate}, rising {rising}, window at frame {index}: ratio {ratio} exceeds {max_ratio}"
                );
            }
            let first_ratio = if rising {
                f64::from(gains[rate_frames]) / f64::from(gains[0])
            } else {
                f64::from(gains[0]) / f64::from(gains[rate_frames])
            };
            assert!(
                (first_ratio / max_ratio - 1.0).abs() <= tolerance,
                "rate {rate}, rising {rising}: one second moved ratio {first_ratio}, expected {max_ratio}"
            );
            let first_step_ratio = if rising {
                f64::from(gains[1]) / f64::from(gains[0])
            } else {
                f64::from(gains[0]) / f64::from(gains[1])
            };
            assert!(
                (first_step_ratio / expected_per_frame - 1.0).abs() <= tolerance,
                "rate {rate}, rising {rising}: first frame moved ratio {first_step_ratio}, expected {expected_per_frame}"
            );
            for pair in gains.windows(2) {
                if rising {
                    assert!(pair[1] >= pair[0], "rate {rate} rose non-monotonically");
                } else {
                    assert!(pair[1] <= pair[0], "rate {rate} fell non-monotonically");
                }
            }
            let last_gain = gains[gains.len() - 1];
            assert_eq!(
                last_gain.to_bits(),
                target_gain.to_bits(),
                "rate {rate}, rising {rising}: ought to arrive exactly at the target"
            );
        }
    }
}

/// The level reaches the target exactly and stays there,
/// up and down.
/// What:
///     `arrival_at_target_is_exact_and_stays` runs a full ramp in both directions at 48000
///     frames per second and inspects the arrival frame and a later settled block.
/// Why:
///     The design asks that the change ends exactly at the measured gain,
///     never a step short or past it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(afterRamp).toBe(target);
/// expect(laterBlock).toEqual(Array(filled).fill(target));
/// ```
#[test]
fn arrival_at_target_is_exact_and_stays() {
    let rate: u32 = 48000;
    let low_gain: f32 = 0.5;
    let high_gain: f32 = 1.0;
    let span_db = DB_PER_LINEAR_FACTOR * (f64::from(high_gain) / f64::from(low_gain)).log10();
    let frames = ((span_db / MAX_LEVEL_CHANGE_DB_PER_SECOND + 1.0) * f64::from(rate)).ceil()
        as usize;
    for rising in [true, false] {
        let start_gain = if rising { low_gain } else { high_gain };
        let target_gain = if rising { high_gain } else { low_gain };
        let mut change = LateGainChange::new(rate, 1, start_gain);
        change.set_target(target_gain);
        let mut samples = vec![1.0_f32; frames];
        change.process(&mut samples, 1.0);
        for sample in &samples {
            if rising {
                assert!(*sample >= start_gain && *sample <= target_gain);
            } else {
                assert!(*sample <= start_gain && *sample >= target_gain);
            }
        }
        assert_eq!(
            samples[samples.len() - 1].to_bits(),
            target_gain.to_bits(),
            "rising {rising}: last frame of the ramp"
        );
        assert_eq!(change.current_gain().to_bits(), target_gain.to_bits());
        assert_eq!(change.target_gain().to_bits(), target_gain.to_bits());
        let mut settled = vec![1.0_f32; 256];
        change.process(&mut settled, 1.0);
        for sample in settled {
            assert_eq!(
                sample.to_bits(),
                target_gain.to_bits(),
                "rising {rising}: a settled frame moved"
            );
        }
    }
}

/// One block and many small blocks produce the same output sample for sample.
/// What:
///     `one_block_and_small_blocks_match_bit_for_bit` processes the same stereo moving ramp
///     once as one buffer and once in odd small frame blocks.
/// Why:
///     The Android callback gets arbitrary block sizes and must not change the level's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(smallBlocks.map(toBits)).toEqual(oneBlock.map(toBits));
/// ```
#[test]
fn one_block_and_small_blocks_match_bit_for_bit() {
    let rate: u32 = 8000;
    let channels: usize = 2;
    let frames = usize::try_from(rate).expect("rate fits usize") * 2 + 137;
    let input: Vec<f32> = (0..frames * channels)
        .map(|index| return ((index % 23) as f32 - 11.0) / 16.0)
        .collect();
    let mut whole = input.clone();
    let mut small = input;
    let mut one_block = LateGainChange::new(rate, 2, 1.0);
    let mut small_blocks = LateGainChange::new(rate, 2, 1.0);
    one_block.set_target(0.5);
    small_blocks.set_target(0.5);
    one_block.process(&mut whole, 0.7);
    let block_frames: [usize; 6] = [1, 2, 3, 5, 7, 11];
    let mut offset = 0usize;
    let mut block_index = 0usize;
    while offset < frames {
        let take = block_frames[block_index % block_frames.len()].min(frames - offset);
        let start = offset * channels;
        let end = (offset + take) * channels;
        small_blocks.process(&mut small[start..end], 0.7);
        offset += take;
        block_index += 1;
    }
    for (one, many) in whole.iter().zip(small.iter()) {
        assert_eq!(one.to_bits(), many.to_bits());
    }
    assert_eq!(
        one_block.current_gain().to_bits(),
        small_blocks.current_gain().to_bits()
    );
}

/// A target changed during a movement redirects from the level held at that moment.
/// What:
///     `target_changed_midway_starts_from_the_current_level` moves down for two seconds,
///     reverses to a higher target,
///     and checks the first applied gain and the next second's movement.
/// Why:
///     The design says a late gain arriving during a movement starts from where the level is now,
///     not from a jump or from the previous track's starting level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(firstFrameAfterRetarget).toBe(levelBeforeRetarget);
/// expect(levelAfterOneMoreSecond / levelBeforeRetarget).toBeCloseTo(maxRatio);
/// ```
#[test]
fn target_changed_midway_starts_from_the_current_level() {
    let rate: u32 = 8000;
    let rate_frames = usize::try_from(rate).expect("rate fits usize");
    let mut change = LateGainChange::new(rate, 1, 1.0);
    change.set_target(0.5);
    let mut first_move = vec![1.0_f32; rate_frames * 2];
    change.process(&mut first_move, 1.0);
    let level_before_retarget = change.current_gain();
    assert!(level_before_retarget < 1.0);
    assert!(level_before_retarget > 0.5);
    change.set_target(1.0);
    let mut after_retarget = vec![1.0_f32; rate_frames];
    change.process(&mut after_retarget, 1.0);
    assert_eq!(
        after_retarget[0].to_bits(),
        level_before_retarget.to_bits(),
        "the first frame after the new target applies the level it held"
    );
    let level_after_one_second = change.current_gain();
    let ratio = f64::from(level_after_one_second) / f64::from(level_before_retarget);
    let max_ratio = max_second_ratio();
    assert!(
        (ratio / max_ratio - 1.0).abs() <= relative_tolerance(),
        "ratio {ratio} should equal one second's limit {max_ratio}"
    );
    assert!(
        after_retarget[after_retarget.len() - 1] > after_retarget[0],
        "the reversed movement ought to rise from the held level"
    );
}

/// A new track applies its starting gain at once,
/// whatever the old track was doing.
/// What:
///     `new_track_starts_at_its_gain_without_movement` interrupts a downward movement,
///     starts a mono 44100 Hz track at another gain,
///     and feeds settled frames.
/// Why:
///     The design says a new track begins at its own starting gain at once with no movement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(track.currentGain).toBe(0.25);
/// expect(frames.every(sample => sample === 0.25)).toBe(true);
/// ```
#[test]
fn new_track_starts_at_its_gain_without_movement() {
    let old_rate: u32 = 48000;
    let old_frames = usize::try_from(old_rate).expect("rate fits usize");
    let mut change = LateGainChange::new(old_rate, 2, 1.0);
    change.set_target(0.5);
    let mut old_buffer = vec![1.0_f32; old_frames * 2];
    change.process(&mut old_buffer, 1.0);
    assert!(change.current_gain() < 1.0);
    change.start_track(44100, 1, 0.25);
    assert_eq!(change.current_gain().to_bits(), 0.25_f32.to_bits());
    assert_eq!(change.target_gain().to_bits(), 0.25_f32.to_bits());
    let mut new_track = vec![1.0_f32; 1024];
    change.process(&mut new_track, 1.0);
    for sample in new_track {
        assert_eq!(sample.to_bits(), 0.25_f32.to_bits());
    }
    change.start_track(8000, 1, 1.0);
    let mut louder_track = vec![1.0_f32; 1024];
    change.process(&mut louder_track, 1.0);
    for sample in louder_track {
        assert_eq!(sample.to_bits(), 1.0_f32.to_bits());
    }
}

/// A paused output advances nothing and resumes from the same level.
/// What:
///     `paused_output_holds_the_level` feeds an empty buffer between moving frames and checks
///     that the level and the next applied gain stay put.
/// Why:
///     The design says the level stands still while playback is paused and advances only by
///     the frames it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = change.currentGain();
/// change.process([], 1.0);
/// expect(change.currentGain()).toBe(before);
/// ```
#[test]
fn paused_output_holds_the_level() {
    let rate: u32 = 8000;
    let mut change = LateGainChange::new(rate, 1, 1.0);
    change.set_target(0.5);
    let mut warmup = vec![1.0_f32; 100];
    change.process(&mut warmup, 1.0);
    let before_pause = change.current_gain();
    let mut empty: [f32; 0] = [];
    change.process(&mut empty, 1.0);
    assert_eq!(change.current_gain().to_bits(), before_pause.to_bits());
    let mut next_frame = [1.0_f32];
    change.process(&mut next_frame, 1.0);
    assert_eq!(next_frame[0].to_bits(), before_pause.to_bits());
    assert!(change.current_gain() < before_pause);
}

/// Mono and stereo get one gain on every channel of each frame.
/// What:
///     `mono_and_stereo_share_one_gain_per_frame` compares a mono ramp with a stereo ramp whose
///     channels carry different sample values.
/// Why:
///     The design says every channel of one frame gets the same gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stereoLeft).toEqual(mono);
/// expect(stereoRight).toEqual(stereoLeft.map(x => x * -2));
/// ```
#[test]
fn mono_and_stereo_share_one_gain_per_frame() {
    let rate: u32 = 8000;
    let frames = 1000usize;
    let mut mono = LateGainChange::new(rate, 1, 1.0);
    let mut stereo = LateGainChange::new(rate, 2, 1.0);
    mono.set_target(0.5);
    stereo.set_target(0.5);
    let mut mono_samples = vec![1.0_f32; frames];
    mono.process(&mut mono_samples, 1.0);
    let mut stereo_samples = vec![0.0_f32; frames * 2];
    for frame_index in 0..frames {
        stereo_samples[frame_index * 2] = 1.0;
        stereo_samples[frame_index * 2 + 1] = -2.0;
    }
    stereo.process(&mut stereo_samples, 1.0);
    for frame_index in 0..frames {
        let left = stereo_samples[frame_index * 2];
        let right = stereo_samples[frame_index * 2 + 1];
        assert_eq!(left.to_bits(), mono_samples[frame_index].to_bits());
        assert_eq!(right.to_bits(), (left * -2.0).to_bits());
    }
    assert!(mono_samples[0] > mono_samples[frames - 1]);
}

/// User volume applies at once and is not limited to one decibel per second.
/// What:
///     `user_volume_is_not_rate_limited` checks a doubled volume while settled and while the
///     track gain is moving.
/// Why:
///     The design says the late gain applies only to the track gain and never touches the
///     volume control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(settled.apply(1.0, volume = 2)).toBe(1.0);
/// expect(movingFrame0 / movingFrame1).toBeCloseTo(perFrameRatio);
/// ```
#[test]
fn user_volume_is_not_rate_limited() {
    let rate: u32 = 8000;
    let mut settled = LateGainChange::new(rate, 1, 0.5);
    let mut settled_sample = [1.0_f32];
    settled.process(&mut settled_sample, 2.0);
    assert_eq!(settled_sample[0].to_bits(), 1.0_f32.to_bits());
    let mut moving = LateGainChange::new(rate, 1, 1.0);
    moving.set_target(0.5);
    let mut moved = [1.0_f32; 2];
    moving.process(&mut moved, 2.0);
    let ratio = f64::from(moved[0]) / f64::from(moved[1]);
    let expected = per_frame_ratio(rate);
    assert!(
        (ratio / expected - 1.0).abs() <= relative_tolerance(),
        "ratio {ratio} should equal the track gain's per-frame step {expected}"
    );
}

/// Gain 1.0 with volume 1.0 leaves samples bit-identical,
/// settled from the start and after arrival.
/// What:
///     `unity_gain_and_volume_leave_samples_bit_identical` scales a set of finite samples with
///     gain 1.0 and volume 1.0 in both settled situations.
/// Why:
///     The design and brief require unity gain plus unity volume to pass samples through
///     unchanged to the last bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.map(toBits)).toEqual(input.map(toBits));
/// ```
#[test]
fn unity_gain_and_volume_leave_samples_bit_identical() {
    let rate: u32 = 8000;
    let input: [f32; 8] = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.3,
        -0.7,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
    ];
    let mut settled = LateGainChange::new(rate, 1, 1.0);
    let mut settled_samples = input;
    settled.process(&mut settled_samples, 1.0);
    for (before, after) in input.iter().zip(settled_samples.iter()) {
        assert_eq!(before.to_bits(), after.to_bits());
    }
    let mut arriving = LateGainChange::new(rate, 1, 0.5);
    arriving.set_target(1.0);
    let frames = usize::try_from(rate).expect("rate fits usize") * 8;
    let mut ramp = vec![1.0_f32; frames];
    arriving.process(&mut ramp, 1.0);
    assert_eq!(arriving.current_gain().to_bits(), 1.0_f32.to_bits());
    let mut arrived_samples = input;
    arriving.process(&mut arrived_samples, 1.0);
    for (before, after) in input.iter().zip(arrived_samples.iter()) {
        assert_eq!(before.to_bits(), after.to_bits());
    }
}

/// Degenerate gains,
/// sample rates,
/// channels and partial frames neither panic nor poison the state.
/// What:
///     `degenerate_inputs_do_not_panic` checks zero,
/// negative,
/// `NaN` and infinite gains,
///     a zero sample rate,
/// zero channels and a trailing partial frame.
/// Why:
///     The realtime callback must never panic,
///     and callers need to know exactly what these boundary values do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(new LateGainChange(48000, 1, 0).currentGain).toBe(CEILING);
/// expect(noPanic(() => change.process(...))).toBe(true);
/// ```
#[test]
fn degenerate_inputs_do_not_panic() {
    let rate: u32 = 48000;
    for bad_gain in [0.0_f32, -0.25, f32::NAN, f32::INFINITY] {
        let change = LateGainChange::new(rate, 1, bad_gain);
        assert_eq!(change.current_gain().to_bits(), CEILING.to_bits());
        assert_eq!(change.target_gain().to_bits(), CEILING.to_bits());
    }
    let loud = LateGainChange::new(rate, 1, 2.0);
    assert_eq!(loud.current_gain().to_bits(), 1.0_f32.to_bits());
    let mut targeted = LateGainChange::new(rate, 1, 0.5);
    for bad_target in [0.0_f32, -0.25, f32::NAN, f32::NEG_INFINITY] {
        targeted.set_target(bad_target);
        assert_eq!(targeted.target_gain().to_bits(), 0.5_f32.to_bits());
        assert_eq!(targeted.current_gain().to_bits(), 0.5_f32.to_bits());
    }
    targeted.set_target(2.0);
    assert_eq!(targeted.target_gain().to_bits(), 1.0_f32.to_bits());
    let mut zero_rate = LateGainChange::new(0, 1, 1.0);
    zero_rate.set_target(0.5);
    assert_eq!(zero_rate.current_gain().to_bits(), 0.5_f32.to_bits());
    let mut zero_rate_sample = [1.0_f32];
    zero_rate.process(&mut zero_rate_sample, 1.0);
    assert_eq!(zero_rate_sample[0].to_bits(), 0.5_f32.to_bits());
    let mut zero_channels = LateGainChange::new(rate, 0, 1.0);
    zero_channels.set_target(0.5);
    let mut untouched = [1.0_f32, 2.0];
    zero_channels.process(&mut untouched, 1.0);
    assert_eq!(untouched[0].to_bits(), 1.0_f32.to_bits());
    assert_eq!(untouched[1].to_bits(), 2.0_f32.to_bits());
    assert_eq!(zero_channels.current_gain().to_bits(), 1.0_f32.to_bits());
    let mut partial = LateGainChange::new(rate, 2, 0.5);
    let mut partial_samples = [1.0_f32, 1.0, 1.0];
    partial.process(&mut partial_samples, 1.0);
    assert_eq!(partial_samples[0].to_bits(), 0.5_f32.to_bits());
    assert_eq!(partial_samples[1].to_bits(), 0.5_f32.to_bits());
    assert_eq!(partial_samples[2].to_bits(), 1.0_f32.to_bits());
    let mut short = LateGainChange::new(rate, 2, 0.5);
    let mut shorter_than_frame = [1.0_f32];
    short.process(&mut shorter_than_frame, 1.0);
    assert_eq!(shorter_than_frame[0].to_bits(), 1.0_f32.to_bits());
}
