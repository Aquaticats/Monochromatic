// What:     Unit tests for controller peak-swap state, pulled in by
//           `#[cfg(test)] #[path = "controller_tests.rs"] mod tests;` at the
//           bottom of `controller.rs`.
// Why:      Keep tests beside the controller without inflating production code.

// What:     `use super::*;`. Import the parent controller module's private and
//           crate-visible items into this child test module.
// Why:      Tests directly inspect `Controller` fields and helper methods.
use super::*;

// What:     `use crate::command::Command;`. The UI-to-engine message enum the
//           dispatch tests send into `handle_command`.
// Why:      Those tests name `Command` directly, and the controller module no
//           longer imports it: the dispatch moved to `controller/command_dispatch.rs`.
use crate::command::Command;

// What:     `use std::path::PathBuf;`. Owned filesystem path buffer.
// Why:      The skip-current sweep test builds a queue of owned fixture paths.
use std::path::PathBuf;

// What:     `use std::sync::mpsc;`. Import Rust's channel module.
// Why:      Tests build manual pending peak receivers without spawning decoder threads.
use std::sync::mpsc;

// What:     `use std::time::Duration;`. A monotonic span of time.
// Why:      Tests pass a tiny timeout instead of waiting the production one-second window.
use std::time::Duration;

// What:     `use std::time::{SystemTime, UNIX_EPOCH};`. Clock plus 1970 epoch reference.
// Why:      Build unique disposable cache filenames.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

// What:     `use crate::peak_swap::{...};`. Import fallback gain, pending wrapper,
//           and manual result type from the peak-swap module.
// Why:      Tests need to seed pending state and assert gain changes.
use crate::peak_swap::{
    PeakGainResult,
    PendingPeakMeasurement,
    fallback_track_gain,
};

// What:     `use crate::peakcache;`. Import the peak-cache module. `CacheHandle` arrives via
//           `use super::*` (the controller re-imports it).
// Why:      The skip-current sweep test computes fingerprints and opens a temp-backed cache.
use crate::peakcache;

// What:     `fn approx_eq(a: f32, b: f32) -> bool`. Float comparison helper.
// Why:      Peak gains are f32 values, so tests compare with a small tolerance.
fn approx_eq(
    a: f32,
    b: f32,
) -> bool {
    // What:     `const TOLERANCE: f32 = 1e-6;`. Small allowed float difference.
    // Why:      Avoid exact equality on floating point values.
    const TOLERANCE: f32 = 1e-6;
    // What:     `(a - b).abs() < TOLERANCE`. Difference-based comparison. Tail
    //           expression returns the boolean.
    // Why:      Values that differ only by f32 rounding count as equal.
    return (a - b).abs() < TOLERANCE;
}

// What:     `fn test_controller() -> Controller`. Build a controller with no audio
//           output, a no-op update callback, and a degraded (no-disk) cache.
// Why:      Peak-swap state does not need PipeWire/cpal or UI machinery, and tests must never
//           open or create the real peaks.db.
fn test_controller() -> Controller {
    // What:     `Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded())`.
    //           Construct the controller; `Box::new` heap-boxes the callback closure, `None`
    //           means silent mode, and the degraded cache touches no disk.
    // Why:      Give tests a real controller without an audio device or real cache state.
    return Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
}

// What:     `fn temp_cache(tag: &str) -> PathBuf`. Build a fresh disposable cache path.
// Why:      Tests must never touch the user's real peak cache.
fn temp_cache(tag: &str) -> PathBuf {
    // What:     `let nanos = ...as_nanos();`. Current time since 1970 in nanoseconds.
    // Why:      Make a collision-resistant filename for parallel test runs.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    // What:     `crate::test_scratch::scratch_root().join(format!(...))`. Join a formatted filename
    //           under the system temp directory. Tail expression returns it.
    // Why:      Keep disposable cache state out of the repo and real config dir.
    return crate::test_scratch::scratch_root().join(format!(
        "mp-controller-{}-{}-{}.json",
        std::process::id(),
        nanos,
        tag
    ));
}

// What:     `#[test]` marks the next function as a Rust unit test.
// Why:      The test runner discovers and runs this case.
/// What:
/// `fn test_decision(gain: f32) -> Decision` builds a placeholder decision for the pending-peak results.
/// Why:
/// the result carries the decision,
/// and these tests only check the gain.
fn test_decision(gain: f32) -> truepeak_core::Decision {
    return truepeak_core::Decision {
        gain,
        kind: truepeak_core::DecisionKind::ShortFullScan,
        measured_peak: 0.5,
        duration_secs: 1.0,
    };
}

#[test]
fn unfinished_measurement_keeps_fallback_then_later_result_swaps_gain() {
    // What:     `let mut controller = test_controller();`. Build mutable test state.
    // Why:      The wait and poll helpers mutate peak fields.
    let mut controller = test_controller();
    // What:     `controller.peak_generation = 1;`. Seed the current track generation.
    // Why:      The manual result below must match this generation to be accepted.
    controller.peak_generation = 1;
    // What:     `let fallback = fallback_track_gain();`. Read the unknown-level start gain.
    // Why:      Assert the timeout path leaves it unchanged.
    let fallback = fallback_track_gain();
    // What:     `controller.gain_change.start_track(48_000, 2, fallback);`. Seed current gain to fallback.
    // Why:      This is the state after loading an uncached track.
    controller.audio.start_track(48_000, 2, fallback);
    // What:     `let (sender, receiver) = mpsc::channel();`. Create a manual one-shot
    //           channel for a future peak result.
    // Why:      Keep measurement pending through the short timeout, then send a result.
    let (sender, receiver) = mpsc::channel();
    // What:     `controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));`.
    //           Wrap the receiver in `Some` and store it on the controller.
    // Why:      Simulate an in-flight current-track measurement.
    controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));

    // What:     `assert!(!controller.poll_pending_peak());`. Poll with no value sent yet.
    // Why:      A measurement that has not landed must leave the fallback gain and the pending handle alone.
    assert!(!controller.poll_pending_peak());
    assert!(controller.pending_peak.is_some());

    // What:     `assert!(approx_eq(controller.gain_change.current_gain(), fallback));`. Gain stayed fallback.
    // Why:      Timeout must not invent or clear a measured gain.
    assert!(approx_eq(controller.audio.current_gain(), fallback));
    // What:     `assert!(controller.pending_peak.is_some());`. Pending receiver remains.
    // Why:      A later measurement result should still be able to swap gain.
    assert!(controller.pending_peak.is_some());

    // What:     Send a matching-generation measured gain through the channel.
    // Why:      The next poll should accept it and replace fallback.
    sender
        .send(PeakGainResult {
            fingerprint: None,
            generation: 1,
            gain: 0.5,
            path: PathBuf::from("/music/current.flac"),
            decision: test_decision(0.5),
        })
        .expect("pending peak receiver should remain connected");
    // What:     `assert!(controller.poll_pending_peak());`. Poll and expect a live
    //           current-track result to apply.
    // Why:      Confirms late results still swap future decoded samples.
    assert!(controller.poll_pending_peak());
    // What:     `assert!(approx_eq(controller.gain_change.target_gain(), 0.5));`. The measured gain landed.
    // Why:      Future decoded samples now use the measured value.
    assert!(approx_eq(controller.audio.target_gain(), 0.5));
    // What:     `assert!(controller.pending_peak.is_none());`. Receiver was consumed.
    // Why:      The current measurement is complete.
    assert!(controller.pending_peak.is_none());
}

// What:     `#[test]` marks the next function as a Rust unit test.
// Why:      The test runner discovers and runs this case.
#[test]
fn stale_generation_result_is_ignored() {
    // What:     `let mut controller = test_controller();`. Build mutable test state.
    // Why:      The poll helper mutates pending state.
    let mut controller = test_controller();
    // What:     `controller.peak_generation = 2;`. Current track has generation 2.
    // Why:      The result below pretends to belong to an older track.
    controller.peak_generation = 2;
    // What:     `let fallback = fallback_track_gain();`. Read fallback gain.
    // Why:      Assert stale result does not change it.
    let fallback = fallback_track_gain();
    // What:     `controller.gain_change.start_track(48_000, 2, fallback);`. Seed fallback state.
    // Why:      Stale result should leave this value untouched.
    controller.audio.start_track(48_000, 2, fallback);
    // What:     `let (sender, receiver) = mpsc::channel();`. Create a manual channel.
    // Why:      Feed one stale result to the controller.
    let (sender, receiver) = mpsc::channel();
    // What:     `controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));`.
    //           Store the pending receiver.
    // Why:      Make `poll_pending_peak` read the stale result.
    controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
    // What:     Send an older generation.
    // Why:      This simulates a previous track finishing after the current one loaded.
    sender
        .send(PeakGainResult {
            fingerprint: None,
            generation: 1,
            gain: 0.5,
            path: PathBuf::from("/music/current.flac"),
            decision: test_decision(0.5),
        })
        .expect("pending peak receiver should remain connected");

    // What:     `assert!(!controller.poll_pending_peak());`. Poll returns false because
    //           the result was not applied.
    // Why:      Stale generation must be ignored.
    assert!(!controller.poll_pending_peak());
    // What:     `assert!(approx_eq(controller.gain_change.current_gain(), fallback));`. Gain stayed fallback.
    // Why:      Old track results must not affect the current track.
    assert!(approx_eq(controller.audio.current_gain(), fallback));
    // What:     `assert!(controller.pending_peak.is_none());`. The stale pending result
    //           was consumed and cleared.
    // Why:      There is no useful result left in that receiver.
    assert!(controller.pending_peak.is_none());
}

// What:     `#[test]` marks the next function as a Rust unit test.
// Why:      The test runner discovers and runs this case.
#[test]
fn play_start_does_not_wait_for_pending_peak() {
    // What:     `let mut controller = test_controller();`. Build mutable test state.
    // Why:      `set_playing` mutates gain and playing fields.
    let mut controller = test_controller();
    // What:     `controller.peak_generation = 3;`. Seed the current track generation.
    // Why:      The later manual result must match this generation to be applied.
    controller.peak_generation = 3;
    // What:     `controller.gain_change.start_track(48_000, 2, fallback_track_gain());`. Seed the fallback gain.
    // Why:      This is the state of a track whose measurement is still in flight.
    controller
        .audio
        .start_track(48_000, 2, fallback_track_gain());
    // What:     `let (sender, receiver) = mpsc::channel();`. Create a manual channel and keep the sender open.
    // Why:      The measurement stays pending when playback starts. The old start path blocked on it for one second.
    let (sender, receiver) = mpsc::channel();
    // What:     `controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));`.
    //           Store the pending receiver on the controller.
    // Why:      Simulate a cache miss at the moment of a Play command.
    controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));

    // What:     `let started = std::time::Instant::now();`. Start a stopwatch around the call.
    // Why:      The assertion below bounds how long the start path may take.
    let started = std::time::Instant::now();
    // What:     `controller.set_playing(true);`. Start playback while the measurement is pending.
    // Why:      This is the path that used to wait up to the one-second swap window.
    controller.set_playing(true);
    // What:     `let blocked_for = started.elapsed();`. Read the elapsed time once.
    // Why:      Compare it with the bound without reading the clock twice.
    let blocked_for = started.elapsed();

    // What:     `assert!(controller.playing);`. Playback is on.
    // Why:      Starting must not be refused because the gain is not known yet.
    assert!(controller.audio.is_playing());
    // What:     `assert!(blocked_for < Duration::from_millis(500));`. The start returned well inside the old one-second wait.
    // Why:      A timing bound is the only way to tell a blocking start from a non-blocking one, since both leave the same state.
    assert!(
        blocked_for < Duration::from_millis(500),
        "set_playing blocked for {blocked_for:?}"
    );
    // What:     `assert!(approx_eq(controller.gain_change.current_gain(), fallback_track_gain()));`. Fallback gain stays in place.
    // Why:      Playback starts with the unknown-level start gain until the exact gain arrives.
    assert!(approx_eq(
        controller.audio.current_gain(),
        fallback_track_gain()
    ));
    // What:     `assert!(controller.pending_peak.is_some());`. The measurement is still pending.
    // Why:      Nothing has been dropped; the engine loop will poll it.
    assert!(controller.pending_peak.is_some());

    // What:     `sender.send(PeakGainResult { ... })`. The measurement lands after playback started.
    // Why:      The exact gain must replace the fallback on the next poll.
    sender
        .send(PeakGainResult {
            fingerprint: None,
            generation: 3,
            gain: 0.5,
            path: PathBuf::from("/music/current.flac"),
            decision: test_decision(0.5),
        })
        .expect("pending peak receiver should remain connected");
    // What:     `assert!(controller.poll_pending_peak());`. The engine loop's poll applies it.
    // Why:      The swap happens after start, not during it.
    assert!(controller.poll_pending_peak());
    assert!(approx_eq(controller.audio.target_gain(), 0.5));
    assert!(controller.pending_peak.is_none());
}

#[test]
fn background_sweep_skips_current_track() {
    // What:     `let cache_path = temp_cache("skip-current");`. Disposable cache file path.
    // Why:      Keep the test away from real config state.
    let cache_path = temp_cache("skip-current");
    // What:     `let mut controller = test_controller();`. Build mutable controller.
    // Why:      The test replaces its cache and queue.
    let mut controller = test_controller();
    // What:     `controller.peaks = CacheHandle::open_at(cache_path.clone());`. Replace the
    //           controller's peak cache with a temp-backed handle.
    // Why:      Background sweep writes to disposable state.
    controller.peaks = CacheHandle::open_at(cache_path.clone());
    // What:     `let current = PathBuf::from("fixture/tone.flac");`. First queue track.
    // Why:      Queue starts at index 0, so this is the current track to skip.
    let current = PathBuf::from("fixture/tone.flac");
    // What:     `let other = PathBuf::from("fixture/tone.mp3");`. Second queue track.
    // Why:      Background sweep should measure this non-current track.
    let other = PathBuf::from("fixture/tone.mp3");
    // What:     `controller.queue.set_tracks(vec![current.clone(), other.clone()]);`.
    //           Replace queue with two owned fixture paths.
    // Why:      Establish current plus non-current tracks.
    controller
        .queue
        .set_tracks(vec![current.clone(), other.clone()]);

    // What:     `controller.start_queue_measurement();`. Launch background sweep.
    // Why:      Exercise its skip-current filtering.
    controller.start_queue_measurement();

    // What:     `let current_key = peakcache::fingerprint(&current).unwrap();`. Key for
    //           the current track.
    // Why:      Assert it stays uncached by this sweep.
    // What:     the end of the wait is far away on purpose.
    // Why:      it only ends a sweep that hangs; how long a sweep takes on a busy machine is no fault of it.
    let hang: std::time::Instant =
        std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while controller.peaks.get_path(&other).is_none() {
        assert!(
            std::time::Instant::now() < hang,
            "the sweep never measured the other track"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(controller.peaks.get_path(&current).is_none());
    let _ = std::fs::remove_dir_all(&cache_path);
}

// What:     `#[test] fn rescan_reflects_disk_and_preserves_selection_by_path()`. Drive the
//           `Command::Rescan` reconcile over a real disposable directory.
// Why:      The live-update core must reflect added/removed files and keep the Selected
//           Track selected by path (clearing it only when its file leaves the root).
#[test]
fn rescan_reflects_disk_and_preserves_selection_by_path() {
    // What:     `let nanos = ...as_nanos();`. A unique suffix for a throwaway directory.
    // Why:      Each run gets its own scratch root (THR: verify on a throwaway).
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    // What:     `let dir = crate::test_scratch::scratch_root().join(format!("mp_rescan_{nanos}"));`. The
    //           disposable Source Root.
    // Why:      A real directory so `expand_paths` actually scans it.
    let dir = crate::test_scratch::scratch_root().join(format!("mp_rescan_{nanos}"));
    // What:     Create the disposable source root.
    // Why:      The root must exist before scanning.
    std::fs::create_dir_all(&dir).expect("source fixture directory should be created");
    // What:     two audio-extension files written with one byte each.
    // Why:      `expand_paths` keeps only audio extensions; content is irrelevant here.
    let a = dir.join("a.flac");
    let b = dir.join("b.flac");
    std::fs::write(&a, b"x").expect("first source fixture should be written");
    std::fs::write(&b, b"x").expect("second source fixture should be written");

    // What:     build a silent controller and point its Source Root at the scratch dir.
    // Why:      Drive the real `Rescan` handler without audio or UI.
    let mut controller = test_controller();
    controller.source_root = Some(dir.clone());
    // What:     `let sweep_reports = Arc::new(std::sync::Mutex::new(Vec::new()));`. Make a
    //           shared, lockable list for the background sweep's reports.
    // Why:      The sweep runs on another thread; the test waits for its end before removing
    //           a file that thread may still hold open.
    let sweep_reports: Arc<std::sync::Mutex<Vec<crate::sweep_report::SweepReport>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    // What:     `let report_sink = Arc::clone(&sweep_reports);`. Share the list with the
    //           controller's sweep callback.
    // Why:      The controller owns its sink while the test reads the same list.
    let report_sink = Arc::clone(&sweep_reports);
    // What:     Store a callback that pushes each sweep report into the shared list.
    // Why:      The test reads the sweep's own terminal progress report from it.
    controller.sweep_sink = Arc::new(move |report| {
        report_sink
            .lock()
            .expect("the sweep reports should not be poisoned")
            .push(report);
    });
    // What:     `controller.handle_command(Command::Rescan);`. Run the reconcile.
    // Why:      Build the queue from the directory.
    controller.handle_command(Command::Rescan);
    // What:     Wait until the sweep that the rescan started reports every one of its
    //           tracks as done.
    // Why:      Wine keeps a deleted file's directory name listed while a handle to it is
    //           open. Removing `b` before the sweep's workers close it leaves `b` visible to
    //           the next rescan, so wait for the sweep's own end rather than a fixed pause.
    let sweep_end = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        // What:     `let finished = ...;`. Ask whether the shared list holds the sweep's
        //           terminal progress report for the generation this rescan started.
        // Why:      That report is sent after every worker of the sweep has ended and its
        //           files are closed.
        let finished = sweep_reports
            .lock()
            .expect("the sweep reports should not be poisoned")
            .iter()
            .any(|report| {
                return matches!(
                    report,
                    crate::sweep_report::SweepReport::Progress {
                        generation,
                        done,
                        total,
                    } if *generation == controller.analysis_generation
                        && *total > 0
                        && *done == *total
                );
            });
        if finished {
            break;
        }
        assert!(
            std::time::Instant::now() < sweep_end,
            "the sweep of the first rescan did not finish"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // What:     both files present after the scan.
    // Why:      The queue mirrors the directory.
    assert_eq!(controller.queue.tracks().len(), 2);
    assert!(controller.queue.tracks().contains(&a));
    assert!(controller.queue.tracks().contains(&b));

    // What:     select `b` by its scanned position.
    // Why:      Establish a Selected Track to preserve across the next rescan.
    let bi = controller
        .queue
        .tracks()
        .iter()
        .position(|p| return *p == b)
        .unwrap();
    controller.queue.play_index(bi);
    assert_eq!(controller.queue.current_path(), Some(&b));

    // What:     add a file that sorts before the others, then rescan.
    // Why:      Adding a file shifts `b`'s index; the selection must follow by path.
    let zero = dir.join("0.flac");
    std::fs::write(&zero, b"x").expect("new source fixture should be written");
    controller.handle_command(Command::Rescan);
    // What:     the new file is in the queue and `b` is still the selection.
    // Why:      Live add is reflected; selection preserved by path despite the index shift.
    assert!(controller.queue.tracks().contains(&zero));
    assert_eq!(controller.queue.current_path(), Some(&b));

    // What:     remove the selected file `b`, then rescan.
    // Why:      The Selected Track's file left the root, so the selection must clear.
    std::fs::remove_file(&b).expect("selected fixture should be removed");
    controller.handle_command(Command::Rescan);
    // What:     `b` is gone from the queue and nothing is selected.
    // Why:      Live remove is reflected; the missing selection is cleared.
    assert!(!controller.queue.tracks().contains(&b));
    assert_eq!(controller.queue.current_path(), None);

    // What:     `std::fs::remove_dir_all(&dir).ok();`. Best-effort cleanup of the scratch dir.
    // Why:      Leave no test droppings.
    std::fs::remove_dir_all(&dir).ok();
}

// What:     `fn a_plain_open_measures_the_first_track_too()`. Open a folder with no preselected file and wait for the sweep.
// Why:      LS9: `set_tracks` leaves the cursor on the first track until the open clears it, and a sweep started before
//           the clear skipped that track as "current". A plain open selects nothing, so every track must be measured.
#[test]
fn a_plain_open_measures_the_first_track_too() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let root = crate::test_scratch::scratch_root()
        .join(format!("mp-open-sweep-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the scratch library is created");
    let first = root.join("a.flac");
    let second = root.join("b.mp3");
    std::fs::copy("fixture/tone.flac", &first).expect("the first fixture is copied");
    std::fs::copy("fixture/tone.mp3", &second).expect("the second fixture is copied");
    let cache_path = temp_cache("open-sweep");
    let mut controller = test_controller();
    controller.peaks = CacheHandle::open_at(cache_path.clone());

    controller.handle_command(Command::OpenRoot {
        root: root.clone(),
        select: None,
        play: false,
    });
    assert_eq!(
        controller.queue.current_path(),
        None,
        "a plain open selects nothing"
    );

    let hang: std::time::Instant =
        std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while controller.peaks.get_path(&first).is_none()
        || controller.peaks.get_path(&second).is_none()
    {
        assert!(
            std::time::Instant::now() < hang,
            "the sweep measured the first track as well as the second"
        );
        std::thread::sleep(Duration::from_millis(50));
    }

    let _ = std::fs::remove_file(&cache_path);
    std::fs::remove_dir_all(&root).ok();
}

/// Deliver on both sides of a skip and ignore results for a different version of the old track.
#[test]
fn skipped_measurements_clear_only_the_matching_failure_and_never_change_gain() {
    let path = PathBuf::from("fixture/tone.flac");
    let stamp = peakcache::fingerprint(&path).expect("fixture fingerprint");
    for (fingerprint, before, cleared) in [
        (stamp, false, true),
        (stamp, true, true),
        (stamp.wrapping_add(1), false, false),
    ] {
        let mut controller = test_controller();
        controller.queue.set_tracks(vec![path.clone()]);
        controller.report_unplayable_once(vec![path.clone()]);
        let (sender, receiver) = mpsc::channel();
        controller.pending_peak = Some(PendingPeakMeasurement::from_receiver(receiver));
        if before {
            controller.retire_pending_peak();
            assert!(!controller.poll_pending_peak());
            assert_eq!(controller.previous_peaks.len(), 1);
        }
        let original_gain = controller.audio.current_gain();
        let decision = test_decision(original_gain / 2.0);
        sender
            .send(PeakGainResult {
                generation: controller.peak_generation,
                path: path.clone(),
                fingerprint: Some(fingerprint),
                gain: decision.gain,
                decision,
            })
            .expect("the measurement is still observed after skipping");
        controller.retire_pending_peak();
        assert!(!controller.poll_pending_peak());
        assert!(controller.previous_peaks.is_empty());
        assert_eq!(controller.audio.current_gain(), original_gain);
        assert_eq!(
            controller
                .reported_unplayable
                .lock()
                .expect("history")
                .contains_key(&path),
            !cleared,
        );
    }
}

/// A page of a restore that nobody waits for any more brings the names of its tracks with it:
/// the controller's thread,
/// which feeds the sound,
/// does not free them.
#[test]
fn a_restore_page_nobody_waits_for_is_freed_on_another_thread() {
    let mut controller: Controller = test_controller();
    let tracks: Vec<PathBuf> = (0..100)
        .map(|track| return PathBuf::from(format!("/library/A/{track}.flac")))
        .collect();
    let list = crate::prepared_track_list::PreparedList::prepare(
        tracks,
        Some(std::path::Path::new("/library")),
    );
    let _before: u64 = crate::walked::taken();
    controller.on_restore_page(7, list);
    assert_eq!(
        crate::walked::taken(),
        0,
        "the page was let go of on the controller's thread"
    );
}
