//! Controller tests for the in-memory gain table and the one-dB-per-second late gain.
//!
//! What:
//! These tests drive the controller's start path,
//! the late-gain movement,
//! the staged next track,
//! pause,
//! seek and volume during a movement,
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

#[test]
fn a_start_returns_while_the_cache_actor_is_held_busy() {
    let dir = temp_cache("held-actor");
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let hold = cache.hold_actor_for_test();
    let mut controller = controller_with_cache(cache);
    let path = dir.join("track.flac");
    let timed_out = std::sync::Arc::new(AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&timed_out);
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let guard = thread::spawn(move || {
        if stop_rx.recv_timeout(Duration::from_secs(2)).is_err() {
            flag.store(true, Ordering::SeqCst);
        }
        drop(hold);
    });
    let started = Instant::now();
    controller.prepare_peak_for_path(&path, spec(RATE, 1));
    let elapsed = started.elapsed();
    let _ = stop_tx.send(());
    guard.join().expect("the guard thread should finish");
    assert!(
        !timed_out.load(Ordering::SeqCst),
        "prepare_peak_for_path waited for the held cache actor for {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_millis(500),
        "a start took {elapsed:?} while the actor was held"
    );
    assert!(approx_eq(controller.gain_change.current_gain(), fallback_track_gain()));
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
    assert!(approx_eq(controller.gain_change.current_gain(), 0.42));
    assert!(approx_eq(controller.gain_change.target_gain(), 0.42));
    assert!(controller.pending_peak.is_none(), "a hit asks for no measurement");
    let mut block = vec![1.0_f32; RATE as usize];
    controller.gain_change.process(&mut block, 1.0);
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
        controller.gain_change.start_track(RATE, 1, fallback_track_gain());
        assert!(approx_eq(controller.gain_change.current_gain(), CEILING));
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
        assert!(approx_eq(controller.gain_change.target_gain(), target));
        assert!(
            !approx_eq(controller.gain_change.current_gain(), target),
            "a late gain must not jump straight to its target"
        );
        let mut block = vec![1.0_f32; RATE as usize];
        let mut previous = controller.gain_change.current_gain();
        let mut steps = 0;
        while !approx_eq(controller.gain_change.current_gain(), target) {
            controller.gain_change.process(&mut block, 1.0);
            let current = controller.gain_change.current_gain();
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
        assert!(approx_eq(controller.gain_change.current_gain(), target));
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
    controller.gain_change.start_track(RATE, 1, fallback_track_gain());
    controller.gain_change.set_target(0.5);
    let mut block = vec![1.0_f32; RATE as usize];
    controller.gain_change.process(&mut block, 1.0);
    let moving = controller.gain_change.current_gain();
    assert!(moving < fallback_track_gain() && moving > 0.5);
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(approx_eq(controller.gain_change.current_gain(), 0.77));
    assert!(approx_eq(controller.gain_change.target_gain(), 0.77));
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
    controller.gain_change.start_track(RATE, 1, fallback_track_gain());
    controller.gain_change.set_target(0.4);
    let mut block = vec![1.0_f32; RATE as usize];
    controller.gain_change.process(&mut block, 1.0);
    let moving = controller.gain_change.current_gain();
    assert!(moving < fallback_track_gain() && moving > 0.4);
    controller.peaks.seed_gain_for_test(&path, 0.63);
    controller.prepare_peak_for_path(&path, spec(RATE, 1));
    assert!(approx_eq(controller.gain_change.current_gain(), 0.63));
    assert!(approx_eq(controller.gain_change.target_gain(), 0.63));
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
    controller.gain_change.start_track(RATE, 1, fallback_track_gain());
    let (sender, receiver) = mpsc::channel();
    controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(approx_eq(controller.gain_change.current_gain(), 0.8));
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
    assert!(approx_eq(controller.gain_change.current_gain(), 0.8));
    assert!(approx_eq(controller.gain_change.target_gain(), 0.8));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pause_seek_and_volume_keep_the_movement_level_where_it_is() {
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
    controller.gain_change.set_target(0.2);
    let mut warmup = vec![1.0_f32; 400];
    controller.gain_change.process(&mut warmup, 1.0);
    let before_seek = controller.gain_change.current_gain();
    assert!(before_seek < 0.5 && before_seek > 0.2);
    controller.seek(1.0);
    assert_eq!(controller.gain_change.current_gain(), before_seek);
    assert!(approx_eq(controller.gain_change.target_gain(), 0.2));
    controller.set_playing(false);
    assert!(!controller.pump_audio());
    assert_eq!(controller.gain_change.current_gain(), before_seek);
    controller.set_playing(true);
    let mut one_frame = [1.0_f32];
    let before_frame = controller.gain_change.current_gain();
    controller.gain_change.process(&mut one_frame, 0.5);
    assert!(
        approx_eq(one_frame[0], before_frame * 0.5),
        "the user's volume must apply immediately"
    );
    assert!(!approx_eq(controller.gain_change.current_gain(), 0.2));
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
    controller.producer = Some(producer);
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
        let expected = crate::playback::process_sample(reference[index], 0.5);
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
        approx_eq(controller.gain_change.current_gain(), 0.31),
        "the first invalid-byte name started at the second name's gain"
    );
    controller.prepare_peak_for_path(&second, spec(RATE, 1));
    assert!(
        approx_eq(controller.gain_change.current_gain(), 0.73),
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
    controller.queue.set_tracks(vec![first.clone(), second.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    let (producer, _consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.producer = Some(producer);
    // What:     Move the audible track from its table gain toward a lower target for one second.
    // Why:      The hand-over starts while the level is between the table gain and the target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.gainChange.startTrack(RATE, 1, 0.4); controller.gainChange.setTarget(0.2);
    // ```
    controller.gain_change.start_track(RATE, 1, 0.4);
    controller.gain_change.set_target(0.2);
    let mut block = vec![0.0_f32; RATE as usize];
    controller.gain_change.process(&mut block, 1.0);
    let moving = controller.gain_change.current_gain();
    assert!(
        moving < 0.4 && moving > 0.2,
        "the fixture must place the audible track mid-movement, got {moving}"
    );
    assert!(
        controller.stage_next_track(),
        "the next track should stage behind the audible one"
    );
    assert!(controller.staged.is_some());
    assert!(
        controller.return_to_audible_track(),
        "returning to the audible track should succeed"
    );
    assert!(
        approx_eq(controller.gain_change.current_gain(), moving),
        "the audible track jumped from {moving} to {} instead of continuing",
        controller.gain_change.current_gain()
    );
    assert!(
        approx_eq(controller.gain_change.target_gain(), 0.2),
        "the audible track kept its late target"
    );
    let mut one_frame = [0.0_f32; 1];
    controller.gain_change.process(&mut one_frame, 1.0);
    let db_step: f64 = 20.0
        * (f64::from(controller.gain_change.current_gain()) / f64::from(moving))
            .abs()
            .log10();
    assert!(
        db_step.abs() <= truepeak_core::MAX_LEVEL_CHANGE_DB_PER_SECOND / f64::from(RATE) + 1e-9,
        "one frame moved the level by {db_step} dB, above the 1 dB/s limit"
    );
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
    let recorded: std::sync::Arc<std::sync::Mutex<Vec<(PathBuf, crate::track_measure::TrackMeasure)>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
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
    let started = Instant::now();
    controller.prepare_peak_for_path(&path, spec(RATE, 1));
    let elapsed = started.elapsed();
    assert!(approx_eq(controller.gain_change.current_gain(), decision.gain));
    assert!(controller.pending_peak.is_none());
    assert!(controller.pending_start_decision.is_some());
    assert!(
        elapsed < Duration::from_millis(500),
        "a table-hit start waited {elapsed:?} for the held cache actor"
    );
    assert!(
        recorded.lock().expect("the recorded measures lock").is_empty(),
        "no measure arrived before the held actor answered"
    );
    let _ = hold.send(());
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        controller.poll_pending_peak();
        if !recorded.lock().expect("the recorded measures lock").is_empty() {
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
