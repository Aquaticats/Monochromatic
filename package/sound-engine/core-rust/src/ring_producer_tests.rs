//! Tests of `ring_producer.rs` that need no player and no audio device.

// What:     `use super::*;` brings the part's names into the test scope.
// Why:      Tests build and drive one `RingProducer`.
use super::*;
// What:     `use ringbuf::traits::Consumer;` brings `try_pop` on the ring's read end.
// Why:      Tests read back what the producer pushed.
use ringbuf::traits::Consumer;
/// What:
///     `use sound_output_recovery::RingHome;` names the shared home of the ring's read end.
/// Why:
///     The test takes the read end out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RingHome } from "sound-output-recovery";
/// ```
use sound_output_recovery::RingHome;

/// What:
///     `fn spec() -> AudioSpec` builds a small eight-sample-per-second test format.
/// Why:
///     A tiny rate makes a full ring reachable in a handful of samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spec(): AudioSpec { return { rate: 8, channels: 1, durationSecs: 1 }; }
/// ```
fn spec() -> AudioSpec {
    return AudioSpec {
        rate: 8,
        channels: 1,
        duration_secs: 1.0,
    };
}

/// What:
///     `fn start_with_ring(producer: &mut RingProducer) -> HeapCons<f32>` makes a ring and takes its read end.
/// Why:
///     Tests need the read end the output would hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithRing(producer: RingProducer) { producer.newRing(spec()); return producer.consumer; }
/// ```
fn start_with_ring(producer: &mut RingProducer) -> ringbuf::HeapCons<f32> {
    // What:     `producer.new_ring(spec().rate as usize * spec().channels as usize)` stores the write end
    //           and returns the read end's shared home.
    // Why:      That home is what the keeper stores for an output.
    let home: RingHome = producer.new_ring(spec().rate as usize * spec().channels as usize);
    // What:     `.lock().expect(...)` takes the lock, `.take()` removes the read end and `.expect(...)` reaches it.
    // Why:      The test plays the output's part and reads the ring.
    return home
        .lock()
        .expect("the ring home lock is not poisoned")
        .take()
        .expect("the read end is in its home");
}

#[test]
fn new_ring_holds_a_write_end_and_hands_the_read_end_home() {
    let mut producer = RingProducer::new();
    // `has_producer()` is false before a ring exists.
    assert!(!producer.has_producer());
    let mut consumer = start_with_ring(&mut producer);
    assert!(producer.has_producer());
    // What:     `producer.push_chunk(vec![0.5, 0.5])` writes two samples as they are into the ring.
    // Why:      The read end then holds them.
    let push = producer.push_chunk(vec![0.5, 0.5]);
    assert_eq!(push.pushed_samples, 2);
    assert!(!push.ring_is_full);
    assert_eq!(consumer.try_pop(), Some(0.5));
    assert_eq!(consumer.try_pop(), Some(0.5));
}

#[test]
fn a_full_ring_keeps_the_unpushed_tail_and_finishes_it_next_push() {
    let mut producer = RingProducer::new();
    // The format says how many samples make a frame.
    producer.set_spec(spec());
    let mut consumer = start_with_ring(&mut producer);
    // What:     A chunk of ten samples into an eight-sample ring leaves two waiting.
    // Why:      The carryover holds exactly the tail.
    let push = producer.push_chunk(vec![0.25; 10]);
    assert_eq!(push.pushed_samples, 8);
    assert!(push.ring_is_full);
    assert!(producer.has_pending());
    assert_eq!(producer.pending_len(), 10);
    assert_eq!(producer.pending_pos(), 8);
    // `producer.pending_unpushed_frames()` counts the two waiting samples as frames.
    assert_eq!(producer.pending_unpushed_frames(), 2);
    // What:     The output takes six samples, freeing room for the two waiting ones.
    // Why:      The next `push_pending` finishes the tail and clears the carryover.
    for _ in 0..6 {
        assert_eq!(consumer.try_pop(), Some(0.25));
    }
    let tail_push = producer.push_pending();
    assert_eq!(tail_push.pushed_samples, 2);
    assert!(!tail_push.ring_is_full);
    assert!(!producer.has_pending());
    assert_eq!(producer.pending_len(), 0);
}

#[test]
fn level_chunk_gains_and_clamps_and_push_chunk_writes_the_chunk_as_it_is() {
    let mut producer = RingProducer::new();
    producer.set_spec(spec());
    producer.start_track(spec().rate, spec().channels, 0.5);
    let mut consumer = start_with_ring(&mut producer);
    // What:     `producer.level_chunk` scales by the track's level and clamps each sample.
    // Why:      The desktop player's chunks pass through level then push.
    let mut chunk = vec![1.0_f32, 2.0_f32];
    producer.level_chunk(&mut chunk);
    let push = producer.push_chunk(chunk);
    assert_eq!(push.pushed_samples, 2);
    assert_eq!(consumer.try_pop(), Some(0.5));
    assert_eq!(consumer.try_pop(), Some(1.0));
    // What:     `producer.push_chunk(vec![0.75])` leaves the sample unchanged by any gain.
    // Why:      Android's callback applies the level on the read end.
    let raw = producer.push_chunk(vec![0.75]);
    assert_eq!(raw.pushed_samples, 1);
    assert_eq!(consumer.try_pop(), Some(0.75));
}

#[test]
fn a_measured_gain_after_sound_moves_the_level_slowly() {
    let mut producer = RingProducer::new();
    producer.set_spec(spec());
    // What:     `producer.start_track(spec().rate, spec().channels, 0.5)` starts the track at half level.
    // Why:      The first frame then plays at that gain.
    producer.start_track(spec().rate, spec().channels, 0.5);
    // `producer.set_measured_gain(0.2)` asks for a lower level after sound began.
    let mut block = vec![1.0_f32; 8];
    producer.process(&mut block, 1.0);
    producer.set_measured_gain(0.2);
    // One frame moves the level no more than the one-decibel-per-second limit.
    let before = producer.current_gain();
    let mut one_frame = [1.0_f32];
    producer.process(&mut one_frame, 1.0);
    let after = producer.current_gain();
    assert!(after < before);
    assert!(after > 0.2);
    // What:     The target reports what the measurement asked for.
    // Why:      The level keeps moving toward it.
    assert_eq!(producer.target_gain(), 0.2);
}

#[test]
fn a_staged_song_returns_to_the_previous_level_and_format_on_a_seek() {
    let mut producer = RingProducer::new();
    producer.set_spec(spec());
    producer.start_track(spec().rate, spec().channels, 0.6);
    // What:     `producer.set_target(0.3)` starts a slow movement before staging.
    // Why:      The previous level state is saved while it is still moving.
    producer.set_target(0.3);
    let mut block = vec![1.0_f32; 8];
    producer.process(&mut block, 1.0);
    let moving = producer.current_gain();
    // `producer.clone_gain_change()` saves the movement for the staged record.
    let saved = producer.clone_gain_change();
    let next_spec = AudioSpec {
        rate: 8,
        channels: 2,
        duration_secs: 2.0,
    };
    assert!(producer.stage_next(7, next_spec, saved));
    assert!(producer.has_staged());
    // What:     The audible format is the previous one while the next song is staged.
    // Why:      The seek bar belongs to the track being heard.
    assert_eq!(
        producer.audible_spec().map(|spec| return spec.channels),
        Some(1)
    );
    // `producer.return_to_previous(0)` restores the format and the level saved before staging.
    let previous = producer.return_to_previous(0).expect("a song was staged");
    assert_eq!(previous.channels, 1);
    assert_eq!(producer.spec().map(|spec| return spec.channels), Some(1));
    assert!(!producer.has_staged());
    assert!((producer.current_gain() - moving).abs() < 1e-3);
}

#[test]
fn a_staged_song_that_became_audible_is_the_one_a_later_seek_returns_to() {
    let mut producer = RingProducer::new();
    producer.set_spec(spec());
    let stereo = AudioSpec {
        rate: 8,
        channels: 2,
        duration_secs: 2.0,
    };
    let saved = producer.clone_gain_change();
    assert!(producer.stage_next(7, stereo, saved));
    // `producer.take_staged_crossing()` hands the ticket and format back once.
    let crossing = producer.take_staged_crossing().expect("a song was staged");
    assert_eq!(crossing.song, 7);
    assert_eq!(crossing.spec.channels, 2);
    assert!(!producer.has_staged());
    // What:     A third song in the first format is staged behind the stereo one.
    // Why:      What is heard now is the stereo song, so a seek goes back to its format and not to the first one's.
    let saved_again = producer.clone_gain_change();
    assert!(producer.stage_next(8, spec(), saved_again));
    let previous = producer.return_to_previous(0).expect("a song was staged");
    assert_eq!(previous.channels, 2);
    assert_eq!(producer.spec().map(|spec| return spec.channels), Some(2));
}

#[test]
fn clear_track_forgets_the_ring_the_format_and_the_carryover() {
    let mut producer = RingProducer::new();
    let _consumer = start_with_ring(&mut producer);
    producer.set_spec(spec());
    assert!(producer.push_chunk(vec![0.1; 10]).ring_is_full);
    // `producer.clear_track()` forgets the format, ring and carryover.
    producer.clear_track();
    assert!(producer.spec().is_none());
    assert!(!producer.has_producer());
    assert!(!producer.has_pending());
    assert_eq!(producer.pending_len(), 0);
    assert_eq!(producer.pending_pos(), 0);
}
