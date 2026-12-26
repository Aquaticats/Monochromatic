//! A lost output is opened again:
//! the next sample,
//! the pause,
//! the settle time,
//! the waits and the report.
//! Every test hands in its own points in time,
//! so none waits.

use super::super::test_output::{
    FakeSpeaker,
    TRACK_RATE,
    wav_track,
};
use super::super::{
    handle_load,
    handle_seek,
    pump,
};
use super::*;
use std::time::Duration;

/// One step of the samples of [`rising_track`],
/// as the decoder reads it.
const STEP: f32 = 1.0 / 32768.0;

/// The gain every track here is loaded with.
const GAIN: f32 = 0.5;

/// A track whose sample number `n` (from 1) is `n` steps loud,
/// so a block says where it was read.
fn rising_track() -> std::fs::File {
    let samples: Vec<i16> = (1..=64).collect();
    return wav_track(&samples);
}

/// The four samples from number `first` on,
/// at the gain.
fn block_from(first: u16) -> Vec<f32> {
    return (first..first + 4)
        .map(|number| return f32::from(number) * STEP * GAIN)
        .collect();
}

/// A worker that has loaded the rising track,
/// its stand-in and its control block.
fn loaded(play: bool) -> (WorkerState<FakeSpeaker>, FakeSpeaker, Arc<Control>) {
    let speaker = FakeSpeaker::default();
    let mut state = WorkerState::new(speaker.clone());
    let control = Arc::new(Control::new());
    control.playing.store(play, Ordering::Release);
    handle_load(&mut state, &control, rising_track(), GAIN);
    while pump(&mut state, &control) {}
    return (state, speaker, control);
}

/// How long one millisecond before the given wait is over.
fn just_before(wait: Duration) -> Duration {
    return wait - Duration::from_millis(1);
}

#[test]
fn a_lost_output_goes_on_with_the_next_sample_after_the_settle_time() {
    let (mut state, speaker, control) = loaded(true);
    assert_eq!(speaker.pull(4), Some(block_from(1)));
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    tend_output(
        &mut state,
        &control,
        lost_at + just_before(SETTLE_AFTER_LOSS),
    );
    // Nothing is open while the track is to play and the settle time runs.
    assert!(state.stream.is_none());
    assert_eq!(speaker.pull(4), None);
    assert_eq!(speaker.opened().len(), 1);
    tend_output(&mut state, &control, lost_at + SETTLE_AFTER_LOSS);
    assert_eq!(speaker.opened().len(), 2);
    assert_eq!(speaker.pull(4), Some(block_from(5)));
    assert_eq!(control.frames_played.load(Ordering::Acquire), 8);
    assert!(!control.ended.load(Ordering::Acquire));
}

#[test]
fn a_paused_track_whose_output_is_lost_is_silent_and_plays_at_the_next_play() {
    let (mut state, speaker, control) = loaded(false);
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    assert_eq!(speaker.pull(4), Some(vec![0.0; 4]));
    control.playing.store(true, Ordering::Release);
    ask_for_output(&mut state, &control, lost_at);
    assert_eq!(speaker.pull(4), Some(block_from(1)));
}

#[test]
fn a_pause_that_arrives_in_the_settle_time_leaves_nothing_to_sound() {
    // Headphones pulled out: the output is lost first, Kotlin's pause arrives after.
    let (mut state, speaker, control) = loaded(true);
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    assert_eq!(speaker.pull(4), None);
    control.playing.store(false, Ordering::Release);
    tend_output(&mut state, &control, lost_at + Duration::from_millis(10));
    assert_eq!(speaker.pull(4), Some(vec![0.0; 4]));
    tend_output(&mut state, &control, lost_at + SETTLE_AFTER_LOSS);
    assert_eq!(speaker.pull(4), Some(vec![0.0; 4]));
}

#[test]
fn a_seek_in_the_settle_time_waits_for_its_end() {
    let (mut state, speaker, control) = loaded(true);
    // The loop has not looked at the output yet when the seek arrives.
    speaker.disconnect();
    handle_seek(&mut state, &control, 0.0);
    assert!(state.stream.is_none());
    assert_eq!(speaker.opened().len(), 1);
}

#[test]
fn an_output_that_stays_away_is_tried_with_growing_waits_and_told_once() {
    let (mut state, speaker, control) = loaded(true);
    speaker.refuse_openings();
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    assert!(!control.output_refused.load(Ordering::Acquire));
    let mut due = lost_at + SETTLE_AFTER_LOSS;
    let mut wait = FIRST_RETRY_WAIT;
    let mut refused = 0;
    while due.duration_since(lost_at) < TELL_AFTER {
        tend_output(&mut state, &control, due);
        refused += 1;
        assert_eq!(
            state
                .recovery
                .as_ref()
                .map(|recovery| return recovery.refusals()),
            Some(refused)
        );
        assert!(control.output_refused.load(Ordering::Acquire));
        assert_eq!(control.output_failures.load(Ordering::Acquire), 0);
        tend_output(&mut state, &control, due + just_before(wait));
        assert_eq!(
            state
                .recovery
                .as_ref()
                .map(|recovery| return recovery.refusals()),
            Some(refused)
        );
        due += wait;
        wait = (wait * 2).min(LONGEST_RETRY_WAIT);
    }
    tend_output(&mut state, &control, due);
    assert_eq!(control.output_failures.load(Ordering::Acquire), 1);
    // Nobody pressed anything, so the failure is for the system to tell.
    assert!(!control.output_failure_asked.load(Ordering::Acquire));
    tend_output(&mut state, &control, due + LONGEST_RETRY_WAIT);
    assert_eq!(control.output_failures.load(Ordering::Acquire), 1);
    // The track and its place are kept, and the next attempt that succeeds goes on from them.
    speaker.accept_openings();
    tend_output(&mut state, &control, due + LONGEST_RETRY_WAIT * 2);
    assert!(!control.output_refused.load(Ordering::Acquire));
    assert_eq!(speaker.pull(4), Some(block_from(1)));
}

#[test]
fn a_paused_track_whose_output_was_refused_waits_for_a_play_and_is_tried_at_once() {
    let (mut state, speaker, control) = loaded(false);
    speaker.refuse_openings();
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    speaker.accept_openings();
    tend_output(&mut state, &control, lost_at + LONGEST_RETRY_WAIT);
    assert!(state.stream.is_none());
    control.playing.store(true, Ordering::Release);
    ask_for_output(&mut state, &control, lost_at);
    assert_eq!(speaker.pull(4), Some(block_from(1)));
}

#[test]
fn a_failure_after_a_play_is_marked_as_asked_for() {
    let (mut state, speaker, control) = loaded(true);
    speaker.refuse_openings();
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    let asked_at = lost_at + SETTLE_AFTER_LOSS;
    ask_for_output(&mut state, &control, asked_at);
    tend_output(&mut state, &control, asked_at + TELL_AFTER);
    assert_eq!(control.output_failures.load(Ordering::Acquire), 1);
    assert!(control.output_failure_asked.load(Ordering::Acquire));
}

#[test]
fn a_seek_whose_output_is_refused_keeps_the_track_and_the_new_place() {
    let (mut state, speaker, control) = loaded(true);
    // Two seconds at one level, then one at another.
    let second = TRACK_RATE as usize;
    let mut samples = vec![i16::MAX / 2 + 1; second * 2];
    samples.extend(vec![-(i16::MAX / 4 + 1); second]);
    handle_load(&mut state, &control, wav_track(&samples), GAIN);
    speaker.refuse_openings();
    handle_seek(&mut state, &control, 2.5);
    while pump(&mut state, &control) {}
    assert!(state.source.is_some());
    assert!(control.output_refused.load(Ordering::Acquire));
    assert_eq!(
        control.start_frame.load(Ordering::Acquire),
        u64::from(TRACK_RATE) * 5 / 2
    );
    speaker.accept_openings();
    ask_for_output(&mut state, &control, Instant::now());
    assert_eq!(speaker.pull(4), Some(vec![-0.25 * GAIN; 4]));
}

#[test]
fn a_load_while_the_output_is_away_keeps_the_new_track() {
    let (mut state, speaker, control) = loaded(true);
    speaker.refuse_openings();
    speaker.disconnect();
    let lost_at = Instant::now();
    tend_output(&mut state, &control, lost_at);
    tend_output(&mut state, &control, lost_at + SETTLE_AFTER_LOSS);
    handle_load(&mut state, &control, rising_track(), GAIN);
    while pump(&mut state, &control) {}
    assert_eq!(control.failed_load.load(Ordering::Acquire), 0);
    assert!(state.source.is_some());
    speaker.accept_openings();
    ask_for_output(&mut state, &control, Instant::now() + SETTLE_AFTER_LOSS);
    assert_eq!(speaker.pull(4), Some(block_from(1)));
}

#[test]
fn a_load_that_arrives_before_the_loss_is_noticed_waits_for_the_settle_time() {
    let (mut state, speaker, control) = loaded(true);
    speaker.disconnect();
    handle_load(&mut state, &control, rising_track(), GAIN);
    assert!(state.stream.is_none());
    assert_eq!(speaker.opened().len(), 1);
}

#[test]
fn a_load_that_fails_while_the_output_is_away_opens_nothing() {
    let (mut state, speaker, control) = loaded(true);
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    handle_load(
        &mut state,
        &control,
        std::fs::File::open("/dev/null").expect("an empty file"),
        GAIN,
    );
    tend_output(&mut state, &control, Instant::now() + SETTLE_AFTER_LOSS);
    assert_eq!(control.failed_load.load(Ordering::Acquire), 2);
    assert!(state.stream.is_none());
    assert_eq!(speaker.opened().len(), 1);
    // With no track there is no output to miss.
    assert!(!control.output_refused.load(Ordering::Acquire));
}
