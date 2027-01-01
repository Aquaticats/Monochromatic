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

/// What:
///     A worker still decoding a long track,
///     so its output is neither draining nor done.
fn loaded_still_decoding(play: bool) -> (WorkerState<FakeSpeaker>, FakeSpeaker, Arc<Control>) {
    let speaker = FakeSpeaker::default();
    let mut state = WorkerState::new(speaker.clone());
    let control = Arc::new(Control::new());
    control.playing.store(play, Ordering::Release);
    let samples: Vec<i16> = (1..=64).cycle().take(TRACK_RATE as usize * 10).collect();
    handle_load(&mut state, &control, wav_track(&samples), GAIN);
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
    assert!(speaker.is_resting(), "a paused load opens a resting stream");
    let lost_at = Instant::now();
    speaker.disconnect();
    tend_output(&mut state, &control, lost_at);
    assert!(
        speaker.is_resting(),
        "an output opened again while paused rests too"
    );
    assert_eq!(
        speaker.pull(4),
        None,
        "the device is not called while resting"
    );
    control.playing.store(true, Ordering::Release);
    ask_for_output(&mut state, &control, lost_at);
    assert!(speaker.is_started(), "play starts the resting stream");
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
    assert!(
        speaker.is_resting(),
        "the reopened stream rests after the pause"
    );
    assert_eq!(speaker.pull(4), None);
    tend_output(&mut state, &control, lost_at + SETTLE_AFTER_LOSS);
    assert!(speaker.is_resting());
    assert_eq!(speaker.pull(4), None);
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

#[test]
fn an_output_that_stops_asking_is_lost_after_one_second_and_opens_again() {
    let (mut state, speaker, control) = loaded_still_decoding(true);
    assert_eq!(speaker.pull(4), Some(block_from(1)));
    let last_ask = Instant::now();
    tend_output(&mut state, &control, last_ask);
    tend_output(
        &mut state,
        &control,
        last_ask + just_before(NOT_ASKED_FOR_SAMPLES_FOR_LOSS),
    );
    assert!(state.stream.is_some());
    assert!(state.recovery.is_none());
    tend_output(
        &mut state,
        &control,
        last_ask + NOT_ASKED_FOR_SAMPLES_FOR_LOSS,
    );
    assert!(state.stream.is_none());
    assert!(state.recovery.is_some());
    assert_eq!(speaker.opened().len(), 1);
    tend_output(
        &mut state,
        &control,
        last_ask + NOT_ASKED_FOR_SAMPLES_FOR_LOSS + SETTLE_AFTER_LOSS,
    );
    assert_eq!(speaker.opened().len(), 2);
    assert_eq!(speaker.pull(4), Some(block_from(5)));
}

#[test]
fn an_output_that_asks_slowly_but_regularly_is_not_lost() {
    let (mut state, speaker, control) = loaded_still_decoding(true);
    let start = Instant::now();
    let mut now = start;
    for _ in 0..5 {
        assert!(speaker.pull(4).is_some());
        tend_output(&mut state, &control, now);
        assert!(state.stream.is_some(), "lost at {now:?}");
        now += Duration::from_millis(900);
    }
    // The gap stays under the second at every turn, even over several seconds.
    assert!(state.stream.is_some());
    assert!(state.recovery.is_none());
    let last_ask = now - Duration::from_millis(900);
    tend_output(&mut state, &control, last_ask + Duration::from_millis(999));
    assert!(state.stream.is_some());
    tend_output(
        &mut state,
        &control,
        last_ask + NOT_ASKED_FOR_SAMPLES_FOR_LOSS,
    );
    assert!(state.stream.is_none());
}

#[test]
fn a_paused_stream_is_not_lost_for_minutes_without_asking() {
    let (mut state, speaker, control) = loaded_still_decoding(false);
    assert!(speaker.is_resting());
    let start = Instant::now();
    tend_output(&mut state, &control, start);
    let mut now = start;
    for _ in 0..120 {
        now += Duration::from_secs(30);
        tend_output(&mut state, &control, now);
        assert!(state.stream.is_some());
        assert!(state.recovery.is_none());
        assert!(speaker.is_resting(), "still resting, never called lost");
    }
    assert_eq!(speaker.opened().len(), 1);
    control.playing.store(true, Ordering::Release);
    tend_output(&mut state, &control, now);
    assert!(speaker.is_started(), "play starts the resting stream");
    // A stream gets a fresh second once it starts; one turn notes that second's start.
    tend_output(&mut state, &control, now);
    tend_output(
        &mut state,
        &control,
        now + just_before(NOT_ASKED_FOR_SAMPLES_FOR_LOSS),
    );
    assert!(state.stream.is_some());
    tend_output(&mut state, &control, now + NOT_ASKED_FOR_SAMPLES_FOR_LOSS);
    assert!(state.stream.is_none());
}

#[test]
fn a_new_output_gets_a_full_second_before_it_is_lost() {
    let (mut state, speaker, control) = loaded_still_decoding(true);
    let start = Instant::now();
    tend_output(&mut state, &control, start);
    tend_output(
        &mut state,
        &control,
        start + just_before(NOT_ASKED_FOR_SAMPLES_FOR_LOSS),
    );
    assert!(state.stream.is_some());
    assert!(state.recovery.is_none());
    tend_output(&mut state, &control, start + NOT_ASKED_FOR_SAMPLES_FOR_LOSS);
    assert!(state.stream.is_none());
    assert!(state.recovery.is_some());
    assert_eq!(speaker.opened().len(), 1);
}

#[test]
fn a_track_change_that_waits_long_starts_a_fresh_second() {
    let (mut state, speaker, control) = loaded_still_decoding(true);
    let last_ask = Instant::now();
    assert_eq!(speaker.pull(4), Some(block_from(1)));
    tend_output(&mut state, &control, last_ask);
    // A track change that takes a long time must not carry the old output's clock.
    let after_the_wait = last_ask + Duration::from_secs(30);
    handle_load(&mut state, &control, rising_track(), GAIN);
    tend_output(&mut state, &control, after_the_wait);
    tend_output(
        &mut state,
        &control,
        after_the_wait + just_before(NOT_ASKED_FOR_SAMPLES_FOR_LOSS),
    );
    assert!(state.stream.is_some());
    assert!(state.recovery.is_none());
    tend_output(
        &mut state,
        &control,
        after_the_wait + NOT_ASKED_FOR_SAMPLES_FOR_LOSS,
    );
    assert!(state.stream.is_none());
    assert_eq!(speaker.opened().len(), 2);
}

#[test]
fn a_draining_stream_is_not_lost_when_it_stops_being_called() {
    let (mut state, speaker, control) = loaded(true);
    assert!(control.decode_done.load(Ordering::Acquire));
    let start = Instant::now();
    tend_output(&mut state, &control, start);
    tend_output(&mut state, &control, start + Duration::from_secs(60));
    assert!(state.stream.is_some());
    assert!(state.recovery.is_none());
    assert_eq!(speaker.opened().len(), 1);
}

#[test]
fn a_stream_stalled_on_a_slow_drive_is_not_lost_while_it_keeps_asking() {
    let speaker = FakeSpeaker::default();
    let mut state = WorkerState::new(speaker.clone());
    let control = Arc::new(Control::new());
    control.playing.store(true, Ordering::Release);
    let samples = vec![i16::MAX / 4; TRACK_RATE as usize * 3];
    handle_load(&mut state, &control, wav_track(&samples), GAIN);
    while pump(&mut state, &control) {}
    assert!(!control.decode_done.load(Ordering::Acquire));
    let mut now = Instant::now();
    // The ring runs empty while the slow drive has not answered; the output still asks.
    assert!(speaker.pull(8192).is_some());
    tend_output(&mut state, &control, now);
    for _ in 0..6 {
        now += Duration::from_millis(900);
        assert!(speaker.pull(4).is_some());
        tend_output(&mut state, &control, now);
        assert!(state.stream.is_some());
        assert!(state.recovery.is_none());
    }
}
