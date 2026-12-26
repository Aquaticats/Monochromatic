//! Controller tests for the in-memory gain table and the one-dB-per-second late gain.
//!
//! What:
//! These tests drive the controller's start path,
//! the late-gain movement,
//! the staged next track,
//! pause and seek during a movement,
//! and the audio pump's gain stage.
//! Why:
//! A start must never wait for the cache actor,
//! and a late measured gain must move the level smoothly while a new track begins at its own level.

// What:     `use super::*;`. Import the parent controller module's types and helpers.
// Why:      Tests inspect the controller fields directly.
use super::*;

// What:     `use std::sync::atomic::{AtomicBool, Ordering};`. A thread-safe test flag.
// Why:      The held-actor guard thread reports whether it had to release the actor after a timeout.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
// What:     `use std::sync::mpsc;`. One-shot channels for manual peak results.
// Why:      Tests feed a late result without a real measurement worker.
use std::sync::mpsc;
// What:     `use std::thread;`. The guard thread that releases a held actor.
// Why:      A blocking start would hang forever without that release.
use std::thread;
// What:     `use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};`. Timing and unique names.
// Why:      Tests bound waits and build disposable paths.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};
// What:     `use ringbuf::traits::{Consumer, Split};`. Ring buffer helpers.
// Why:      The pump test builds a ring and reads its first samples.
use ringbuf::traits::{
    Consumer,
    Split,
};
// What:     `use crate::peak_swap::{PeakGainResult, PendingPeakMeasurement, fallback_track_gain};`.
// Why:      The manual late result and the ceiling gain are the test's inputs.
use crate::peak_swap::{
    PeakGainResult,
    PendingPeakMeasurement,
    fallback_track_gain,
};
// What:     `use crate::pump_sound_for_tests::pump_all;`. Pump until the ring is full and no part of a song is awaited.
// Why:      The next track is read by a thread of its own, which has to have its turn before it can be staged.
use crate::pump_sound_for_tests::pump_all;
// What:     `use truepeak_core::{CEILING, Decision, DecisionKind};`. Shared gain and decision types.
// Why:      Tests compare the ceiling and build placeholder decisions.
use truepeak_core::{
    CEILING,
    Decision,
    DecisionKind,
};

// What:     `const RATE: u32 = 8_000;`. The test stream rate.
// Why:      One second is 8000 samples, so a one-second block is small.
const RATE: u32 = 8_000;

/// Runs `action` while the cache actor is held,
/// releasing the actor only after `action` has returned.
/// A start that waits for the actor is released at `A_HANG` and fails there,
/// so no limit on a loaded machine decides the test.
fn without_waiting_for_the_held_actor(
    what: &str,
    hold: mpsc::Sender<()>,
    action: impl FnOnce(),
) {
    let timed_out = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&timed_out);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = thread::spawn(move || {
        if stop_rx
            .recv_timeout(crate::time_limits_for_tests::A_HANG)
            .is_err()
        {
            flag.store(true, Ordering::SeqCst);
            let _ = hold.send(());
        }
    });
    action();
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread should finish");
    assert!(!timed_out.load(Ordering::SeqCst), "{what}");
}

// What:     `fn approx_eq(a: f32, b: f32) -> bool`. Float comparison with a small tolerance.
// Why:      Late-gain movement and f32 rounding need a tolerance.
fn approx_eq(
    a: f32,
    b: f32,
) -> bool {
    // What:     `(a - b).abs() < 1e-3`. Tail expression returns the comparison.
    // Why:      One-thousandth is well below one decibel's linear step.
    return (a - b).abs() < 1e-3;
}

// What:     `fn spec(rate: u32, channels: u16) -> AudioSpec`. Build a stream descriptor.
// Why:      The start path takes the track's rate and channel count.
fn spec(
    rate: u32,
    channels: u16,
) -> AudioSpec {
    // What:     Return the descriptor with a short duration. Tail expression.
    // Why:      The gain path only reads rate and channels.
    return AudioSpec {
        rate,
        channels,
        duration_secs: 3.0,
    };
}

// What:     `fn test_decision(gain: f32) -> Decision`. Build a placeholder decision.
// Why:      Peak results carry a decision the controller publishes.
fn test_decision(gain: f32) -> Decision {
    // What:     Return the decision with the given gain. Tail expression.
    // Why:      Only its gain matters to the gain path.
    return Decision {
        gain,
        kind: DecisionKind::ShortFullScan,
        measured_peak: 0.5,
        duration_secs: 3.0,
    };
}

// What:     `fn temp_cache(tag: &str) -> PathBuf`. Build a fresh disposable cache directory.
// Why:      Tests must never touch the real peak cache.
fn temp_cache(tag: &str) -> PathBuf {
    // What:     Build a unique directory name from the process id and clock.
    // Why:      Parallel tests must not share cache state.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after epoch")
        .as_nanos();
    let dir = crate::test_scratch::scratch_root().join(format!(
        "mp-gain-{}-{}-{}",
        std::process::id(),
        tag,
        nanos
    ));
    // What:     Create the directory.
    // Why:      The cache open expects its parent to exist.
    std::fs::create_dir_all(&dir).expect("the cache directory should be created");
    return dir;
}

// What:     `fn controller_with_cache(cache: CacheHandle) -> Controller`.
// Why:      Build a silent controller with no-op updates around a chosen cache.
fn controller_with_cache(cache: CacheHandle) -> Controller {
    return Controller::new(Box::new(|_| {}), None, cache);
}

// What:     `fn write_short_wav(path: &Path, seconds: u32)`. Write a short mono 16-bit WAV.
// Why:      Seek and pump tests need a real decoder source.
fn write_short_wav(
    path: &Path,
    seconds: u32,
) {
    let frames = RATE * seconds;
    let data_bytes = frames * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for n in 0..frames {
        let phase = 2.0 * std::f64::consts::PI * 220.0 * f64::from(n) / f64::from(RATE);
        bytes.extend_from_slice(&((phase.sin() * 8_000.0) as i16).to_le_bytes());
    }
    std::fs::write(path, bytes).expect("the test wav should be writable");
}

/// What:
///     `write_level_wav` writes a mono 16-bit WAV whose every sample has the same value.
/// Why:
///      A constant sample lets a played sample divided by the decoded reference give the
///           exact gain that was applied to the frame taken out of the ring.
fn write_level_wav(
    path: &Path,
    seconds: u32,
) {
    let frames = RATE * seconds;
    let data_bytes = frames * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for _ in 0..frames {
        bytes.extend_from_slice(&16_384_i16.to_le_bytes());
    }
    std::fs::write(path, bytes).expect("the test wav should be writable");
}

/// What:
///     `first_decoded_sample` opens a track and returns its first decoded sample.
/// Why:
///      The reference amplitude converts a sample taken from the ring back into its applied gain.
fn first_decoded_sample(path: &Path) -> f32 {
    let mut source = crate::decode::open(path).expect("the reference track should open");
    let chunk = source
        .next_chunk()
        .expect("the reference track should decode");
    assert!(!chunk.is_empty(), "the reference track should hold audio");
    return chunk[0];
}

/// What:
///     `consume` pops up to `samples` samples from the ring like the output callback.
/// Why:
///      Only the consumer's read index says which frames were actually heard.
fn consume(
    consumer: &mut ringbuf::HeapCons<f32>,
    samples: usize,
) -> Vec<f32> {
    let mut taken = Vec::new();
    while taken.len() < samples {
        match consumer.try_pop() {
            Some(sample) => taken.push(sample),
            None => break,
        }
    }
    return taken;
}

/// What:
///     `FailingSeekSource` wraps a real decoder but refuses every seek.
/// Why:
///      A seek that fails must leave the old audio and all controller state untouched.
struct FailingSeekSource {
    inner: Box<dyn crate::decode::Source>,
}

/// The wrapper reports the wrapped decoder's format and chunks and rejects seeks.
impl crate::decode::Source for FailingSeekSource {
    /// What:
    ///     Delegate the track format to the wrapped decoder.
    /// Why:
    ///      The rest of the controller reads the same spec as the real file.
    fn spec(&self) -> AudioSpec {
        return self.inner.spec();
    }

    /// What:
    ///     Delegate decoding to the wrapped decoder.
    /// Why:
    ///      Pumping still produces the real track's samples.
    fn next_chunk(&mut self) -> Result<Vec<f32>, crate::error::PlayerError> {
        return self.inner.next_chunk();
    }

    /// What:
    ///     Reject every seek with a test error.
    /// Why:
    ///      Exercises the failed-seek path that must not rewind or clear anything.
    fn seek(
        &mut self,
        _secs: f64,
    ) -> Result<(), crate::error::PlayerError> {
        return Err(crate::error::PlayerError::Audio(
            "seek refused by the test source".to_string(),
        ));
    }
}

#[test]
fn a_start_returns_while_the_cache_actor_is_held_busy() {
    let dir = temp_cache("held-actor");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let hold = cache.hold_actor_for_test();
    let mut controller = controller_with_cache(cache);
    let path = dir.join("track.flac");
    without_waiting_for_the_held_actor(
        "prepare_peak_for_path waited for the held cache actor",
        hold,
        || {
            controller.prepare_peak_for_path(&path, spec(RATE, 1));
            assert!(approx_eq(
                controller.audio.current_gain(),
                fallback_track_gain()
            ));
        },
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_measured_track_starts_at_its_gain_with_no_later_change() {
    let dir = temp_cache("measured");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.flac");
    cache.seed_gain_for_test(&path, 0.42);
    let mut controller = controller_with_cache(cache);
    controller.prepare_peak_for_path(&path, spec(RATE, 1));
    assert!(approx_eq(controller.audio.current_gain(), 0.42));
    assert!(approx_eq(controller.audio.target_gain(), 0.42));
    assert!(
        controller.pending_peak.is_none(),
        "a hit asks for no measurement"
    );
    let mut block = vec![1.0_f32; RATE as usize];
    controller.audio.process(&mut block, 1.0);
    assert!(
        block.iter().all(|sample| return approx_eq(*sample, 0.42)),
        "the level changed during the song"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unmeasured_track_starts_at_the_ceiling_and_moves_by_at_most_one_db_per_second() {
    let dir = temp_cache("movement");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let mut controller = controller_with_cache(cache);
    for target in [0.5_f32, 1.0_f32] {
        controller.peak_generation = 1;
        controller.audio.start_track(RATE, 1, fallback_track_gain());
        assert!(approx_eq(controller.audio.current_gain(), CEILING));
        // What:     Play one frame before the measurement arrives.
        // Why:      Only a level that has been heard moves slowly; before any sound the gain is taken at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // controller.gainChange.process(new Float32Array([1]), 1);
        // ```
        controller.audio.process(&mut [1.0_f32], 1.0);
        let (sender, receiver) = mpsc::channel();
        controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
        sender
            .send(PeakGainResult {
                fingerprint: None,
                generation: 1,
                gain: target,
                path: PathBuf::from("/music/late.flac"),
                decision: test_decision(target),
            })
            .expect("the pending channel should stay open");
        assert!(controller.poll_pending_peak());
        assert!(approx_eq(controller.audio.target_gain(), target));
        assert!(
            !approx_eq(controller.audio.current_gain(), target),
            "a late gain must not jump straight to its target"
        );
        let mut block = vec![1.0_f32; RATE as usize];
        let mut previous = controller.audio.current_gain();
        let mut steps = 0;
        while !approx_eq(controller.audio.current_gain(), target) {
            controller.audio.process(&mut block, 1.0);
            let current = controller.audio.current_gain();
            let change_db = 20.0 * (f64::from(current) / f64::from(previous)).abs().log10();
            assert!(
                change_db <= 1.0001,
                "one second moved by {change_db} dB toward {target}"
            );
            let moving_away = (target > previous && current < previous)
                || (target < previous && current > previous);
            assert!(!moving_away, "the level moved away from its target");
            previous = current;
            steps += 1;
            assert!(steps < 20, "the movement did not reach {target}");
        }
        assert!(approx_eq(controller.audio.current_gain(), target));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_skip_in_the_middle_of_a_movement_starts_at_the_next_tracks_own_gain() {
    let dir = temp_cache("skip");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let second = dir.join("second.flac");
    cache.seed_gain_for_test(&second, 0.77);
    let mut controller = controller_with_cache(cache);
    controller.peak_generation = 1;
    controller.audio.start_track(RATE, 1, fallback_track_gain());
    controller.audio.set_target(0.5);
    let mut block = vec![1.0_f32; RATE as usize];
    controller.audio.process(&mut block, 1.0);
    let moving = controller.audio.current_gain();
    assert!(moving < fallback_track_gain() && moving > 0.5);
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(approx_eq(controller.audio.current_gain(), 0.77));
    assert!(approx_eq(controller.audio.target_gain(), 0.77));
    assert!(controller.pending_peak.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_reload_starts_at_its_own_gain_at_once_in_the_middle_of_a_movement() {
    let dir = temp_cache("reload");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.flac");
    let mut controller = controller_with_cache(cache);
    controller.peak_generation = 1;
    controller.audio.start_track(RATE, 1, fallback_track_gain());
    controller.audio.set_target(0.4);
    let mut block = vec![1.0_f32; RATE as usize];
    controller.audio.process(&mut block, 1.0);
    let moving = controller.audio.current_gain();
    assert!(moving < fallback_track_gain() && moving > 0.4);
    controller.peaks.seed_gain_for_test(&path, 0.63);
    controller.prepare_peak_for_path(&path, spec(RATE, 1));
    assert!(approx_eq(controller.audio.current_gain(), 0.63));
    assert!(approx_eq(controller.audio.target_gain(), 0.63));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_staged_next_track_keeps_its_gain_when_the_previous_tracks_measurement_arrives() {
    let dir = temp_cache("staged");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let first = dir.join("first.flac");
    let second = dir.join("second.flac");
    cache.seed_gain_for_test(&second, 0.8);
    let mut controller = controller_with_cache(cache);
    controller.peak_generation = 1;
    controller.audio.start_track(RATE, 1, fallback_track_gain());
    let (sender, receiver) = mpsc::channel();
    controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(approx_eq(controller.audio.current_gain(), 0.8));
    sender
        .send(PeakGainResult {
            fingerprint: None,
            generation: 1,
            gain: 0.35,
            path: first,
            decision: test_decision(0.35),
        })
        .expect("the previous measurement channel should stay open");
    // What:     Drop the request for the peak to show, which the start above sent to the cache actor.
    // Why:      Its answer counts as work in `poll_pending_peak` and lands whenever the actor gets to it;
    //           only the previous track's measurement is under test here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.pendingStartDecision = null;
    // ```
    controller.pending_start_decision = None;
    assert!(!controller.poll_pending_peak());
    assert!(approx_eq(controller.audio.current_gain(), 0.8));
    assert!(approx_eq(controller.audio.target_gain(), 0.8));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pause_and_seek_keep_the_movement_level_where_it_is() {
    let dir = temp_cache("controls");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.wav");
    write_short_wav(&path, 3);
    cache.seed_gain_for_test(&path, 0.5);
    let mut controller = controller_with_cache(cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    controller.audio.set_target(0.2);
    let mut warmup = vec![1.0_f32; 400];
    controller.audio.process(&mut warmup, 1.0);
    let before_seek = controller.audio.current_gain();
    assert!(before_seek < 0.5 && before_seek > 0.2);
    controller.seek(1.0);
    assert_eq!(controller.audio.current_gain(), before_seek);
    assert!(approx_eq(controller.audio.target_gain(), 0.2));
    controller.set_playing(false);
    assert!(!controller.pump_audio());
    assert_eq!(controller.audio.current_gain(), before_seek);
    controller.set_playing(true);
    let mut one_frame = [1.0_f32];
    let before_frame = controller.audio.current_gain();
    controller.audio.process(&mut one_frame, 1.0);
    assert!(
        approx_eq(one_frame[0], before_frame),
        "the track gain alone applies"
    );
    assert!(!approx_eq(controller.audio.current_gain(), 0.2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pump_audio_applies_the_gain_through_late_gain_change_and_clamps() {
    let dir = temp_cache("pump");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.wav");
    write_short_wav(&path, 3);
    cache.seed_gain_for_test(&path, 0.5);
    let mut controller = controller_with_cache(cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    assert!(controller.pump_audio());
    let mut played: Vec<f32> = Vec::new();
    while played.len() < 64 {
        match consumer.try_pop() {
            Some(sample) => played.push(sample),
            None => break,
        }
    }
    assert!(!played.is_empty(), "the pump should have buffered a chunk");
    let mut source = crate::decode::open(&path).expect("the test wav should open");
    let reference = source.next_chunk().expect("the test wav should decode");
    for (index, sample) in played.iter().enumerate() {
        let expected = monochromatic_sound_engine::process_sample(reference[index], 0.5);
        assert!(
            (sample - expected).abs() < 1e-5,
            "sample {index} was {sample}, expected {expected}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two file names that differ only in invalid bytes start at their own saved gains.
/// What:
///     `starts_at_own_gain_for_names_that_differ_only_in_invalid_bytes` seeds two such paths and starts each.
/// Why:
///     Keying by lossy text would let one track start at the other track's gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // On Unix, Path names are byte strings; seed 0.3 and 0.7 then start each and check its own level.
/// ```
#[cfg(unix)]
#[test]
fn starts_at_own_gain_for_names_that_differ_only_in_invalid_bytes() {
    // What:     Import the Unix extension that builds an OsString from raw bytes.
    // Why:      File names can hold byte values that are not valid UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node Buffer paths can hold arbitrary bytes.
    // ```
    use std::os::unix::ffi::OsStringExt;
    let dir = temp_cache("invalid-bytes");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    // What:     Build two names with different invalid bytes but the same lossy text.
    // Why:      The test needs two distinct tracks that `to_string_lossy` maps to one string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = path.join("track-\xff.flac"); const second = path.join("track-\xfe.flac");
    // ```
    let first = dir.join(std::ffi::OsString::from_vec(b"track-\xFF.flac".to_vec()));
    let second = dir.join(std::ffi::OsString::from_vec(b"track-\xFE.flac".to_vec()));
    // What:     Assert the lossy texts are equal so the fixture proves the collision.
    // Why:      Without the equality the test could pass for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(first.toString()).toBe(second.toString());
    // ```
    assert_eq!(first.to_string_lossy(), second.to_string_lossy());
    cache.seed_gain_for_test(&first, 0.31);
    cache.seed_gain_for_test(&second, 0.73);
    let mut controller = controller_with_cache(cache);
    controller.prepare_peak_for_path(&first, spec(RATE, 1));
    assert!(
        approx_eq(controller.audio.current_gain(), 0.31),
        "the first invalid-byte name started at the second name's gain"
    );
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(
        approx_eq(controller.audio.current_gain(), 0.73),
        "the second invalid-byte name did not keep its own gain"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Seeking back while the next track is staged resumes the audible track's limited movement without a jump.
/// What:
///     `a_seek_during_hand_over_keeps_the_audible_tracks_level_moving` stages a next track while the first track moves late.
/// Why:
///     Restarting the audible track at its table gain would jump the level above the 1 dB/s limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Start first at 0.4 and move toward 0.2 for one second; stage second; seek back; check the current level and rate.
/// ```
#[test]
fn a_seek_during_hand_over_keeps_the_audible_tracks_level_moving() {
    let dir = temp_cache("seek-handover");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let first = dir.join("t1.wav");
    let second = dir.join("t2.wav");
    write_short_wav(&first, 3);
    write_short_wav(&second, 3);
    cache.seed_gain_for_test(&first, 0.4);
    cache.seed_gain_for_test(&second, 0.8);
    let mut controller = controller_with_cache(cache);
    controller
        .queue
        .set_tracks(vec![first.clone(), second.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    let (producer, _consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    // What:     Move the audible track from its table gain toward a lower target for one second.
    // Why:      The hand-over starts while the level is between the table gain and the target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.gainChange.startTrack(RATE, 1, 0.4); controller.gainChange.setTarget(0.2);
    // ```
    controller.audio.start_track(RATE, 1, 0.4);
    controller.audio.set_target(0.2);
    let mut block = vec![0.0_f32; RATE as usize];
    controller.audio.process(&mut block, 1.0);
    let moving = controller.audio.current_gain();
    assert!(
        moving < 0.4 && moving > 0.2,
        "the fixture must place the audible track mid-movement, got {moving}"
    );
    let end = Instant::now() + crate::time_limits_for_tests::A_HANG;
    while !controller.read_ahead.held()[0]
        .as_ref()
        .is_some_and(|(_, file)| return file.is_whole())
    {
        assert!(Instant::now() < end, "the playing track is read ahead");
        std::thread::sleep(Duration::from_millis(2));
    }
    controller.fetch_next_ahead();
    while !controller.read_ahead.held()[1]
        .as_ref()
        .is_some_and(|(_, file)| return file.is_whole())
    {
        assert!(Instant::now() < end, "the next track is read ahead");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        controller.stage_next_track(),
        "the next track should stage behind the audible one"
    );
    assert!(controller.audio.has_staged());
    assert_eq!(
        controller.unheard_frames_for_current_track(),
        0,
        "the fixture has no decoded tail to rewind"
    );
    // What:     Put the measured gain in the table, as the measurement that set the target does.
    // Why:      The return looks the track's gain up again, and the table never disagrees with the target in the app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.peaks.seedGainForTest(first, 0.2);
    // ```
    controller.peaks.seed_gain_for_test(&first, 0.2);
    assert!(controller.audio.has_staged(), "the next track is staged");
    let reopened = crate::decode::open(&first).expect("the audible track should reopen");
    controller.install_audible_after_staging(reopened);
    assert!(!controller.audio.has_staged());
    assert!(
        approx_eq(controller.audio.current_gain(), moving),
        "the audible track jumped from {moving} to {} instead of continuing",
        controller.audio.current_gain()
    );
    assert!(
        approx_eq(controller.audio.target_gain(), 0.2),
        "the audible track kept its late target"
    );
    let mut one_frame = [0.0_f32; 1];
    controller.audio.process(&mut one_frame, 1.0);
    let db_step: f64 = 20.0
        * (f64::from(controller.audio.current_gain()) / f64::from(moving))
            .abs()
            .log10();
    assert!(
        db_step.abs() <= truepeak_core::MAX_LEVEL_CHANGE_DB_PER_SECOND / f64::from(RATE) + 1e-9,
        "one frame moved the level by {db_step} dB, above the 1 dB/s limit"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A seek during a late level change returns the level to the last frame taken out of the ring.
/// What:
///     `a_seek_during_a_late_level_change_rewinds_by_the_unheard_ring_and_pending_frames`
///     fills a real ring and leaves a pending chunk while the level moves,
///     takes part of the ring out,
///     and compares the level after the seek with the sample of the last frame taken.
/// Why:
///     The decoder gains frames up to a second ahead of the speakers,
///     so seeking without going back would jump the level by what was decoded but not heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.gainChange.currentGain()).toBeCloseTo(lastHeardGain, 4);
/// ```
#[test]
fn a_seek_during_a_late_level_change_rewinds_by_the_unheard_ring_and_pending_frames() {
    let dir = temp_cache("seek-plain-unheard");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.wav");
    write_level_wav(&path, 3);
    let reference = first_decoded_sample(&path);
    cache.seed_gain_for_test(&path, 0.85);
    let mut controller = controller_with_cache(cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    controller.audio.set_target(0.5);
    pump_all(&mut controller);
    assert!(
        controller.audio.pending_len() > controller.audio.pending_pos(),
        "the fixture should leave a pending chunk tail"
    );
    let mut last_heard = 0.0_f32;
    for _ in 0..3_000 {
        last_heard = consumer
            .try_pop()
            .expect("the ring should hold part of the audio");
    }
    let last_heard_gain = f64::from(last_heard) / f64::from(reference);
    let before_seek = f64::from(controller.audio.current_gain());
    assert!(
        (before_seek / last_heard_gain - 1.0).abs() > 0.01,
        "the fixture should have decoded ahead of what was heard"
    );
    controller.seek(1.0);
    let after_seek = f64::from(controller.audio.current_gain());
    assert!(
        (after_seek / last_heard_gain - 1.0).abs() < 1e-4,
        "seek left the level at {after_seek} instead of the last heard frame's {last_heard_gain}"
    );
    assert!(approx_eq(controller.audio.target_gain(), 0.5));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A seek during a staged hand-over returns the old track's level by only its own unheard tail.
/// What:
///     `a_seek_during_a_staged_late_level_change_rewinds_only_the_old_tracks_unheard_frames`
///     stages the next track behind a moving old track,
///     leaves both old and next-track frames in the ring and a pending next-track chunk,
///     seeks back to the audible track,
///     and compares its level with the last old frame taken out of the ring.
/// Why:
///     The old track's cloned gain state was taken at its decoded end,
///     and only the old track's queued tail was decoded but not heard;
///     the next track's frames must not move its level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.staged).toBeNull();
/// expect(controller.gainChange.targetGain()).toBeCloseTo(0.5, 4);
/// expect(controller.gainChange.currentGain()).toBeCloseTo(lastOldHeardGain, 4);
/// ```
#[test]
fn a_seek_during_a_staged_late_level_change_rewinds_only_the_old_tracks_unheard_frames() {
    let dir = temp_cache("seek-staged-unheard");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let first = dir.join("t1.wav");
    let second = dir.join("t2.wav");
    write_level_wav(&first, 3);
    write_level_wav(&second, 3);
    let reference = first_decoded_sample(&first);
    cache.seed_gain_for_test(&first, 0.85);
    cache.seed_gain_for_test(&second, 0.7);
    let mut controller = controller_with_cache(cache);
    controller
        .queue
        .set_tracks(vec![first.clone(), second.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    controller.audio.set_target(0.5);
    let total_old_frames = RATE as usize * 3;
    let mut old_frames_consumed = 0usize;
    let mut last_old_sample = 0.0_f32;
    let mut guard = 0;
    while !controller.audio.has_staged() {
        pump_all(&mut controller);
        if controller.audio.has_staged() {
            break;
        }
        let taken = consume(&mut consumer, 1_000);
        for sample in &taken {
            old_frames_consumed += 1;
            last_old_sample = *sample;
        }
        guard += 1;
        assert!(guard < 200, "the old track should reach staging");
    }
    assert!(
        controller.audio.has_staged(),
        "the next track should be staged behind the old tail"
    );
    let old_tail = total_old_frames - old_frames_consumed;
    assert!(
        old_tail > 2,
        "the fixture should leave an old tail in the ring"
    );
    let take = old_tail / 2;
    let taken = consume(&mut consumer, take);
    assert_eq!(taken.len(), take, "the ring should hold the old tail");
    for sample in &taken {
        old_frames_consumed += 1;
        last_old_sample = *sample;
    }
    pump_all(&mut controller);
    let last_old_heard_gain = f64::from(last_old_sample) / f64::from(reference);
    assert!(controller.clock.has_boundary());
    let old_unheard = controller
        .clock
        .queued_frames_before_boundary(controller.ring_queued_frames())
        .expect("the staged join has a boundary");
    assert_eq!(
        old_unheard,
        (total_old_frames - old_frames_consumed) as u64,
        "the clock's boundary should name only the old track's queued tail"
    );
    // What:     Put the measured gain in the table, as the measurement that set the target does.
    // Why:      The return looks the track's gain up again, and the table never disagrees with the target in the app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.peaks.seedGainForTest(first, 0.5);
    // ```
    controller.peaks.seed_gain_for_test(&first, 0.5);
    controller.seek(1.0);
    assert!(
        !controller.audio.has_staged(),
        "the seek cancels the staged track"
    );
    assert!(approx_eq(controller.audio.target_gain(), 0.5));
    // What:     Go back past the whole change on a copy of the level's state.
    // Why:      The lookup found the gain the level was already moving to; giving it again would have made the
    //           change begin at the seek, and the next seek could not go back along it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = controller.gainChange.clone(); start.rewindFrames(Number.MAX_SAFE_INTEGER);
    // expect(start.currentGain()).toBeCloseTo(0.85);
    // ```
    let mut start_of_the_change = controller.audio.clone_gain_change();
    start_of_the_change.rewind_frames(u64::MAX);
    assert!(approx_eq(start_of_the_change.current_gain(), 0.85));
    let after_seek = f64::from(controller.audio.current_gain());
    assert!(
        (after_seek / last_old_heard_gain - 1.0).abs() < 1e-4,
        "seek left the old track's level at {after_seek} instead of {last_old_heard_gain}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A seek whose unheard frames are all in the settled plateau stays at the target.
/// What:
///     `a_seek_with_a_settled_level_and_no_change_in_reach_keeps_that_level`
///     lets a short late change arrive,
///     plays well past its arrival so the ring holds only settled frames,
///     and seeks.
/// Why:
///     A settled level with no ramp in reach must not be pulled back into the old change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.gainChange.currentGain()).toBe(target);
/// ```
#[test]
fn a_seek_with_a_settled_level_and_no_change_in_reach_keeps_that_level() {
    let dir = temp_cache("seek-settled");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.wav");
    write_level_wav(&path, 3);
    cache.seed_gain_for_test(&path, 0.85);
    let mut controller = controller_with_cache(cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    controller.audio.set_target(0.8);
    let mut consumed = 0usize;
    while consumed < RATE as usize * 2 {
        pump_all(&mut controller);
        let taken = consume(&mut consumer, 500);
        assert!(!taken.is_empty(), "the ring should keep producing audio");
        consumed += taken.len();
    }
    pump_all(&mut controller);
    assert_eq!(
        controller.audio.current_gain().to_bits(),
        0.8_f32.to_bits(),
        "the fixture change should have settled before the seek"
    );
    controller.seek(1.0);
    assert_eq!(
        controller.audio.current_gain().to_bits(),
        0.8_f32.to_bits(),
        "a seek whose unheard frames are all settled must stay at the target"
    );
    assert!(approx_eq(controller.audio.target_gain(), 0.8));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A rejected seek leaves the old audio's level,
/// ring,
/// pending chunk and clock untouched.
/// What:
///     `a_failed_seek_leaves_the_playing_level_ring_and_pending_unchanged` wraps the real
///     decoder in one that refuses seeks,
/// fills the ring mid-change,
/// seeks and compares state.
/// Why:
///     The brief requires a seek that fails while the old audio still plays to change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.gainChange.currentGain()).toBe(before);
/// expect(controller.pending).toEqual(beforePending);
/// ```
#[test]
fn a_failed_seek_leaves_the_playing_level_ring_and_pending_unchanged() {
    let dir = temp_cache("seek-failed");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join("track.wav");
    write_level_wav(&path, 3);
    cache.seed_gain_for_test(&path, 0.85);
    let mut controller = controller_with_cache(cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    controller.audio.set_target(0.5);
    pump_all(&mut controller);
    let _ = consume(&mut consumer, 1_000);
    let real_source = controller
        .source
        .take()
        .expect("the track should be loaded");
    controller.source = Some(Box::new(FailingSeekSource {
        inner: real_source,
    }));
    let before_current = controller.audio.current_gain();
    let before_target = controller.audio.target_gain();
    let before_ring = controller.ring_queued_frames();
    let before_pending_len = controller.audio.pending_len();
    let before_pending_pos = controller.audio.pending_pos();
    let before_clock = controller.clock;
    controller.seek(1.0);
    assert_eq!(
        controller.audio.current_gain().to_bits(),
        before_current.to_bits()
    );
    assert_eq!(
        controller.audio.target_gain().to_bits(),
        before_target.to_bits()
    );
    assert_eq!(controller.ring_queued_frames(), before_ring);
    assert_eq!(controller.audio.pending_len(), before_pending_len);
    assert_eq!(controller.audio.pending_pos(), before_pending_pos);
    assert_eq!(controller.clock, before_clock);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A table-hit start asks the cache actor for the cached decision by message and publishes its peak later.
/// What:
///     `a_table_hit_publishes_the_cached_peak_by_message_without_waiting` starts a track whose page was never opened.
/// Why:
///     The gain table holds only the gain;
/// dropping the decision measure would leave the deck peak blank before the sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Seed a cached decision and table gain, hold the actor, start the track, release, poll the emitted measure.
/// ```
#[test]
fn a_table_hit_publishes_the_cached_peak_by_message_without_waiting() {
    let dir = temp_cache("start-decision");
    let path = dir.join("never-opened.flac");
    std::fs::write(&path, b"payload").expect("the fixture track should be written");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let decision = Decision {
        gain: 0.37,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.83,
        duration_secs: 5.0,
    };
    cache.upsert_path(&path, decision);
    cache.flush();
    cache.seed_gain_for_test(&path, decision.gain);
    let recorded: std::sync::Arc<
        std::sync::Mutex<Vec<(PathBuf, crate::track_measure::TrackMeasure)>>,
    > = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = std::sync::Arc::clone(&recorded);
    let mut controller = Controller::new(
        Box::new(move |update| {
            if let Update::Measures(measures) = update {
                sink.lock()
                    .expect("the recorded measures lock")
                    .extend(measures);
            }
        }),
        None,
        cache.clone(),
    );
    let hold = cache.hold_actor_for_test();
    without_waiting_for_the_held_actor(
        "a table-hit start waited for the held cache actor",
        hold,
        || {
            controller.prepare_peak_for_path(&path, spec(RATE, 1));
            assert!(approx_eq(controller.audio.current_gain(), decision.gain));
            assert!(controller.pending_peak.is_none());
            assert!(controller.pending_start_decision.is_some());
            assert!(
                recorded
                    .lock()
                    .expect("the recorded measures lock")
                    .is_empty(),
                "no measure arrived before the held actor answered"
            );
        },
    );
    let deadline = Instant::now() + crate::time_limits_for_tests::A_HANG;
    loop {
        controller.poll_pending_peak();
        if !recorded
            .lock()
            .expect("the recorded measures lock")
            .is_empty()
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the start decision measure did not arrive in time"
        );
        thread::sleep(Duration::from_millis(10));
    }
    let shown = recorded.lock().expect("the recorded measures lock").clone();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, path);
    assert_eq!(
        shown[0].1,
        crate::track_measure::measure_from_decision(&decision),
        "the deck line received the cached decision's peak and duration"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A gain that arrives while a restored track waits paused is its starting level;
/// after the first sound it is not.
/// What:
///     `a_gain_that_arrives_before_any_sound_is_the_starting_level` lets one measurement arrive before a block is
///     processed and one after.
/// Why:
///     The saved track is loaded paused at launch,
///     and Play must not let its level slide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.gainChange.currentGain()).toBeCloseTo(0.35);
/// ```
#[test]
fn a_gain_that_arrives_before_any_sound_is_the_starting_level() {
    let dir = temp_cache("unheard");
    let path = dir.join("track.flac");
    for heard in [false, true] {
        let mut controller = controller_with_cache(CacheHandle::open_at(dir.join("peak-cache")));
        controller.prepare_peak_for_path(&path, spec(RATE, 1));
        let (sender, receiver) = mpsc::channel();
        controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
        if heard {
            controller.audio.process(&mut [1.0_f32], 1.0);
        }
        sender
            .send(PeakGainResult {
                fingerprint: None,
                generation: controller.peak_generation,
                gain: 0.35,
                path: path.clone(),
                decision: test_decision(0.35),
            })
            .expect("the measurement channel should stay open");
        assert!(controller.poll_pending_peak());
        let expected = if heard { fallback_track_gain() } else { 0.35 };
        assert!(
            approx_eq(controller.audio.current_gain(), expected),
            "heard: {heard}"
        );
        assert!(
            approx_eq(controller.audio.target_gain(), 0.35),
            "heard: {heard}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A seek back over a staged track finds the old track's gain,
/// whether it came in meanwhile or is still missing.
/// What:
///     `a_seek_back_over_a_staged_track_finds_the_old_tracks_gain_again` plays an unmeasured track until the next one
///     is staged,
///     then seeks once with the gain in the table and once with an empty table.
/// Why:
///     Staging retires the old track's measurement,
///     and without a new lookup it would play at the ceiling gain to its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controller.gainChange.targetGain()).toBeCloseTo(0.5); // or expect(controller.pendingPeak).toBeTruthy();
/// ```
#[test]
fn a_seek_back_over_a_staged_track_finds_the_old_tracks_gain_again() {
    for arrived in [true, false] {
        let dir = temp_cache(if arrived {
            "back-arrived"
        } else {
            "back-missing"
        });
        let first = dir.join("t1.wav");
        let second = dir.join("t2.wav");
        write_level_wav(&first, 3);
        write_level_wav(&second, 3);
        let cache = CacheHandle::open_at(dir.join("peak-cache"));
        cache.seed_gain_for_test(&first, 0.85);
        cache.seed_gain_for_test(&second, 0.7);
        let mut controller = controller_with_cache(cache);
        controller
            .queue
            .set_tracks(vec![first.clone(), second.clone()]);
        controller.queue.play_index(0);
        assert!(controller.load_current());
        controller.audio.start_track(RATE, 1, fallback_track_gain());
        controller.set_playing(true);
        let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
        controller.audio.set_producer(Some(producer));
        let mut rounds = 0;
        while !controller.audio.has_staged() {
            pump_all(&mut controller);
            let _ = consume(&mut consumer, 1_000);
            rounds += 1;
            assert!(rounds < 200, "the next track should be staged");
        }
        let later =
            CacheHandle::open_at(dir.join(if arrived { "with-gain" } else { "without-gain" }));
        if arrived {
            later.seed_gain_for_test(&first, 0.5);
        }
        controller.peaks = later;
        controller.seek(1.0);
        assert!(
            !controller.audio.has_staged(),
            "the seek cancels the staged track"
        );
        assert!(
            approx_eq(controller.audio.current_gain(), fallback_track_gain()),
            "the level goes on from what was heard"
        );
        if arrived {
            assert!(approx_eq(controller.audio.target_gain(), 0.5));
            assert!(controller.pending_peak.is_none());
        } else {
            assert!(
                controller.pending_peak.is_some(),
                "a missing gain is asked for again"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
