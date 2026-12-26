// What:     Unit tests for `controller_measures.rs`, pulled in by `#[cfg(test)] #[path = "controller_measures_tests.rs"] mod tests;`.
// Why:      Reports from a replaced queue must never reach the window, the folder name must be sent for each state,
//           and nothing offers a manual re-analysis (D113).

// What:     `use super::*;` brings the controller methods and their imports into the test scope.
// Why:      The tests drive the methods on a real controller built with a recording callback.
use super::*;

use std::path::PathBuf;
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};

use ringbuf::HeapRb;
use ringbuf::traits::{
    Consumer,
    Split,
};
use truepeak_core::{
    DecisionKind,
    KeystoreAnswer,
};

use crate::controller::Controller;
use crate::peakcache::CacheHandle;
use crate::track_measure::TrackMeasure;

// What:     `fn recording_controller() -> (Controller, Arc<Mutex<Vec<String>>>)` builds a controller whose updates are recorded as short tags.
// Why:      `Update` has no `Debug`, so each update is reduced to a tag the assertions can compare.
fn recording_controller() -> (Controller, Arc<Mutex<Vec<String>>>) {
    let log: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_log = Arc::clone(&log);
    let controller = Controller::new(
        Box::new(move |update| {
            let tag = match update {
                Update::CachedMeasures(measures) => format!("metadata:{}", measures.len()),
                Update::Measures(measures) => format!("measures:{}", measures.len()),
                Update::Analysis {
                    done,
                    total,
                } => format!("analysis:{done}/{total}"),
                Update::SourceRoot(name) => format!("root:{name:?}"),
                _ => "other".to_string(),
            };
            sink_log.lock().expect("update log lock").push(tag);
        }),
        None,
        CacheHandle::open_degraded(),
    );
    return (controller, log);
}

// What:     `fn tags(log) -> Vec<String>` copies the recorded tags out of the log.
// Why:      Each assertion compares the whole list, so the lock is released before the comparison.
fn tags(log: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    return log.lock().expect("update log lock").clone();
}

#[test]
fn progress_from_the_newest_generation_reaches_the_window() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 2;
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 2,
        done: 1,
        total: 3,
    });
    assert_eq!(tags(&log), vec!["analysis:1/3".to_string()]);
}

#[test]
fn finished_progress_asks_the_facts_to_flush() {
    let (mut controller, _log) = recording_controller();
    controller.analysis_generation = 2;
    controller.music_folder_start.flush_wanted = false;
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 2,
        done: 1,
        total: 3,
    });
    assert!(!controller.music_folder_start.flush_wanted);
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 2,
        done: 3,
        total: 3,
    });
    assert!(
        controller.music_folder_start.flush_wanted,
        "the end of a measuring run asks for a facts write at once"
    );
}

#[test]
fn progress_from_a_replaced_queue_is_dropped() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 2;
    controller.handle_sweep_report(SweepReport::Progress {
        generation: 1,
        done: 1,
        total: 3,
    });
    assert!(tags(&log).is_empty());
}

#[test]
fn measures_from_the_newest_generation_reach_the_window() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 4;
    let measure = (
        PathBuf::from("/music/a.flac"),
        crate::track_measure::TrackMeasure::default(),
    );
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 4,
        measures: vec![measure],
    });
    assert_eq!(tags(&log), vec!["measures:1".to_string()]);
}

#[test]
fn measures_from_a_replaced_queue_are_dropped() {
    let (mut controller, log) = recording_controller();
    controller.analysis_generation = 4;
    let measure = (
        PathBuf::from("/music/a.flac"),
        crate::track_measure::TrackMeasure::default(),
    );
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 3,
        measures: vec![measure],
    });
    assert!(tags(&log).is_empty());
}

#[test]
fn source_root_without_a_folder_says_none() {
    let (controller, log) = recording_controller();
    controller.emit_source_root();
    assert_eq!(tags(&log), vec!["root:None".to_string()]);
}

#[test]
fn source_root_names_the_folder_by_its_last_component() {
    let (mut controller, log) = recording_controller();
    controller.source_root = Some(PathBuf::from("/music/Albums"));
    controller.emit_source_root();
    assert_eq!(tags(&log), vec!["root:Some(\"Albums\")".to_string()]);
}

#[test]
fn source_root_of_a_filesystem_root_uses_the_whole_path() {
    assert_eq!(display_name_of(Path::new("/")), "/");
}

#[test]
fn decision_measure_of_the_playing_track_is_published() {
    let (controller, log) = recording_controller();
    let decision = truepeak_core::Decision {
        gain: 0.5,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.5,
        duration_secs: 20.0,
    };
    controller.publish_decision_measure(Path::new("/music/a.flac"), &decision);
    assert_eq!(tags(&log), vec!["measures:1".to_string()]);
}

/// What:
/// `poison` panics while holding `mutex`,
/// leaving the lock poisoned for the test's recovery path.
/// Why:
/// a mutex only becomes poisoned after a real panic in a holder.
fn poison<T>(mutex: &Mutex<T>) {
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("the fresh test mutex is not poisoned");
        panic!("poison the test mutex");
    }));
    assert!(poisoned.is_err(), "the test poisoned the lock");
}

#[test]
fn unplayable_reports_are_remembered_and_forgotten_under_a_poisoned_lock() {
    let (controller, log) = recording_controller();
    let path = PathBuf::from("/music/poisoned-unplayable.flac");
    poison(&controller.reported_unplayable);
    controller.report_unplayable_once(vec![path.clone()]);
    controller.report_unplayable_once(vec![path.clone()]);
    assert_eq!(
        tags(&log),
        vec!["other".to_string()],
        "the reported path is remembered so the second report is not repeated"
    );
    let measure = crate::track_measure::TrackMeasure {
        peak_dbtp: Some(0.0),
        ..crate::track_measure::TrackMeasure::default()
    };
    controller.forget_reports_of_decoded(&[(path.clone(), measure)]);
    assert!(
        !controller
            .reported_unplayable
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&path),
        "the decoded path is forgotten through the recovered lock"
    );
}

#[test]
fn opening_a_folder_clears_unplayable_reports_under_a_poisoned_lock() {
    let (mut controller, _log) = recording_controller();
    let path = PathBuf::from("/music/poisoned-reopen.flac");
    controller
        .reported_unplayable
        .lock()
        .expect("the fresh reported lock is not poisoned")
        .insert(path.clone(), None);
    poison(&controller.reported_unplayable);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    let root = crate::test_scratch::scratch_root().join(format!(
        "music-player-poison-root-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder is created");
    controller.scan_root_into_queue(root.clone());
    assert!(
        controller
            .reported_unplayable
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty(),
        "the reopened folder clears the old reports through the recovered lock"
    );
    std::fs::remove_dir_all(&root).ok();
}

/// An ordinary rescan can replace one bad file with another without an intervening successful scan.
#[test]
fn replacing_a_broken_track_allows_one_report_for_the_new_version() {
    let (controller, log) = recording_controller();
    let path = crate::identity::config_dir()
        .expect("disposable profile")
        .join("bad.mp4");
    assert!(path.starts_with(crate::test_scratch::scratch_root()));
    for bytes in [b"bad".as_slice(), b"changed".as_slice()] {
        std::fs::write(&path, bytes).expect("replace broken track");
        controller.report_unplayable_once(vec![path.clone(), path.clone()]);
        controller.report_unplayable_once(vec![path.clone()]);
    }
    assert_eq!(tags(&log), ["other", "other"]);
}

/// A header or an exact peak from another run does not establish that today's decoder can read the file.
#[test]
fn metadata_is_published_only_for_the_current_library_and_cannot_clear_a_failure() {
    let (mut controller, log) = recording_controller();
    let path = PathBuf::from("/invented/unreadable.m4a");
    controller.report_unplayable_once(vec![path.clone()]);
    let current = controller.analysis_generation;
    for generation in [current.wrapping_add(1), current] {
        let cached = crate::track_measure::TrackMeasure {
            peak_dbtp: Some(-3.0),
            peak_exact: true,
            ..crate::track_measure::TrackMeasure::default()
        };
        controller.handle_sweep_report(SweepReport::Peeked {
            generation,
            measures: vec![(path.clone(), cached)],
        });
    }
    controller.report_unplayable_once(vec![path]);
    assert_eq!(tags(&log), ["other", "metadata:1"]);
}

/// Duration added per seeded row so each row's measure names its own path.
const ROW_DURATION_BASE_SECS: f64 = 120.0;
/// Linear peak stored in every seeded exact decision.
const SEEDED_DECISION_PEAK: f32 = 0.8;
/// Linear gain stored in every seeded exact decision.
const SEEDED_DECISION_GAIN: f32 = 0.5;
/// Peak of the measure already shown on a row before a locked lookup.
const EXISTING_ROW_PEAK_DBTP: f64 = -3.0;
/// Capacity of the test ring buffer in samples.
const TEST_RING_SAMPLES: usize = 4_096;
/// Upper bound for the visible lookup to return while the actor is held busy.
const LOOKUP_RETURN_BOUND: Duration = Duration::from_millis(500);
/// Deadline for the watchdog that releases a held actor if the test is blocked.
const HOLD_WATCHDOG_TIMEOUT: Duration = Duration::from_secs(3);
/// Deadline for an asynchronous lookup answer to reach the test.
const LOOKUP_WAIT_TIMEOUT: Duration = Duration::from_secs(5);
/// Number of actor lookup requests a burst of scroll requests may send:
/// first in flight plus newest waiting.
const BURST_REQUESTS_REACHING_ACTOR: u64 = 2;
/// Poll interval while waiting for an asynchronous answer in a test.
const WAIT_POLL_INTERVAL: Duration = Duration::from_millis(10);
/// Long fallback park a wake test uses to notice a missing unpark.
const WAKE_PARK_TIMEOUT: Duration = Duration::from_secs(3);
/// Upper bound for the actor's unpark to end that park.
const WAKE_RETURN_BOUND: Duration = Duration::from_millis(500);

/// What:
/// `unique_visible_root` names a fresh scratch folder for one visible-row lookup test.
/// Why:
/// each test writes its own files and cache store so nothing touches real state.
fn unique_visible_root(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| return elapsed.as_nanos());
    return crate::test_scratch::scratch_root()
        .join(format!("mp-visible-{}-{nanos}-{tag}", std::process::id()));
}

/// What:
/// `write_visible_tracks` writes one album folder of fake audio files whose sizes differ per row.
/// Why:
/// distinct sizes give each row its own cache listing while no decoder is needed for row lookups.
fn write_visible_tracks(
    root: &Path,
    count: usize,
) -> Vec<PathBuf> {
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the fixture album folder is created");
    let mut tracks: Vec<PathBuf> = Vec::with_capacity(count);
    for index in 0..count {
        let path = album.join(format!("Track {index:03}.flac"));
        std::fs::write(&path, vec![(index % 251) as u8; 64 + index])
            .expect("the fixture track is written");
        tracks.push(path);
    }
    return tracks;
}

/// What:
/// `visible_decision` builds one exact cached decision whose duration names row `index`.
/// Why:
/// a row receiving another row's duration shows the pairing went wrong.
fn visible_decision(index: usize) -> Decision {
    return Decision {
        gain: SEEDED_DECISION_GAIN,
        kind: DecisionKind::FullScanExact,
        measured_peak: SEEDED_DECISION_PEAK,
        duration_secs: ROW_DURATION_BASE_SECS + index as f64,
    };
}

/// What:
/// `visible_recording_controller` builds a controller that records emitted cached measures and its shared log.
/// Why:
/// assertions read the paths and measures the window would receive from the visible-row update.
fn visible_recording_controller(
    cache: CacheHandle
) -> (Controller, Arc<Mutex<Vec<(PathBuf, TrackMeasure)>>>) {
    let recorded: Arc<Mutex<Vec<(PathBuf, TrackMeasure)>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&recorded);
    let controller = Controller::new(
        Box::new(move |update| {
            if let Update::CachedMeasures(measures) = update {
                sink.lock()
                    .expect("the recorded measures lock")
                    .extend(measures);
            }
        }),
        None,
        cache,
    );
    return (controller, recorded);
}

/// What:
/// `scan_visible_root` walks a fixture root into the controller's queue and waits for the cache actor's listing.
/// Why:
/// page lookups need the catalog rows the scan reports before the seeded decisions can be found.
fn scan_visible_root(
    controller: &mut Controller,
    cache: &CacheHandle,
    root: &Path,
) {
    controller.scan_root_into_queue(root.to_path_buf());
    let _ = cache.read_stats();
}

/// What:
/// `wait_for_recorded_measures` polls the controller until the recorded list reaches `wanted` measures.
/// Why:
/// the controller loop delivers visible-row answers asynchronously and the test must not wait forever.
fn wait_for_recorded_measures(
    controller: &mut Controller,
    recorded: &Arc<Mutex<Vec<(PathBuf, TrackMeasure)>>>,
    wanted: usize,
) {
    let deadline = Instant::now() + LOOKUP_WAIT_TIMEOUT;
    loop {
        controller.poll_visible_track_lookup();
        let recorded_len = recorded.lock().expect("the recorded measures lock").len();
        if recorded_len >= wanted {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the visible-row lookup answer did not arrive in time"
        );
        std::thread::sleep(WAIT_POLL_INTERVAL);
    }
}

/// What:
/// `assert_lookup_leaves_rows_for_cache` checks that a lookup on a locked or closed cache emits no update.
/// Why:
/// both cache states answer with no decisions and must leave the rows already shown untouched.
fn assert_lookup_leaves_rows_for_cache(
    tag: &str,
    locked: bool,
) {
    let root = unique_visible_root(tag);
    let tracks = write_visible_tracks(&root, 2);
    let cache_dir = root.join("cache");
    let cache = if locked {
        CacheHandle::open_at_with_answer(
            cache_dir,
            KeystoreAnswer::NeedsYou,
            crate::peakcache_events::noop_keystore_notice_sink(),
        )
    } else {
        CacheHandle::open_degraded()
    };
    let (mut controller, recorded) = visible_recording_controller(cache.clone());
    scan_visible_root(&mut controller, &cache, &root);
    let existing = TrackMeasure {
        duration_secs: Some(ROW_DURATION_BASE_SECS),
        peak_dbtp: Some(EXISTING_ROW_PEAK_DBTP),
        peak_exact: true,
    };
    let first_path = tracks[0].clone();
    let generation = controller.analysis_generation;
    controller.handle_sweep_report(SweepReport::Peeked {
        generation,
        measures: vec![(first_path.clone(), existing)],
    });
    assert_eq!(
        recorded.lock().expect("the recorded measures lock").len(),
        1,
        "the existing row measure was recorded before the lookup"
    );
    let rows: Vec<usize> = (0..tracks.len()).collect();
    controller.lookup_visible_tracks(&rows);
    let deadline = Instant::now() + LOOKUP_WAIT_TIMEOUT;
    loop {
        if controller.poll_visible_track_lookup() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the locked or closed lookup answer did not arrive in time"
        );
        std::thread::sleep(WAIT_POLL_INTERVAL);
    }
    let shown = recorded.lock().expect("the recorded measures lock").clone();
    assert_eq!(
        shown,
        vec![(first_path, existing)],
        "a locked or closed cache left the rows as they were"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn visible_lookup_returns_and_audio_pumps_while_cache_actor_is_held_then_answer_fills_rows() {
    let root = unique_visible_root("held-actor");
    let album = root.join("Album");
    std::fs::create_dir_all(&album).expect("the audio fixture folder is created");
    let track = album.join("tone.flac");
    std::fs::copy("fixture/tone.flac", &track).expect("the playable fixture is copied");
    let cache_dir = root.join("cache");
    let cache = CacheHandle::open_at(cache_dir);
    let (mut controller, recorded) = visible_recording_controller(cache.clone());
    scan_visible_root(&mut controller, &cache, &root);
    let seeded = visible_decision(0);
    cache.upsert_path(&track, seeded.clone());
    cache.flush();
    controller.queue.set_tracks(vec![track.clone()]);
    controller.queue.play_index(0);
    controller.audio.set_playing(true);
    assert!(
        controller.load_current(),
        "the fixture track loads for pumping"
    );
    let (producer, mut consumer) = HeapRb::<f32>::new(TEST_RING_SAMPLES).split();
    controller.audio.set_producer(Some(producer));

    let hold = cache.hold_actor_for_test();
    let watchdog_hold = hold.clone();
    let (checked_tx, checked_rx) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        let _ = checked_rx.recv_timeout(HOLD_WATCHDOG_TIMEOUT);
        let _ = watchdog_hold.send(());
    });
    let started = Instant::now();
    controller.lookup_visible_tracks(&[0]);
    let lookup_elapsed = started.elapsed();
    assert!(
        lookup_elapsed < LOOKUP_RETURN_BOUND,
        "visible lookup waited {lookup_elapsed:?} while the cache actor was held"
    );
    assert!(
        recorded
            .lock()
            .expect("the recorded measures lock")
            .is_empty(),
        "no visible answer arrived before the held actor was released"
    );
    assert!(
        !controller.poll_visible_track_lookup(),
        "the lookup stays pending while the actor is held"
    );
    assert!(
        controller.pump_audio(),
        "audio pumping ran while the cache actor was held"
    );
    assert!(
        consumer.try_pop().is_some(),
        "pumped audio reached the ring while the cache actor was held"
    );
    let _ = hold.send(());
    let _ = checked_tx.send(());
    watchdog.join().expect("the hold watchdog finished");

    wait_for_recorded_measures(&mut controller, &recorded, 1);
    assert_eq!(
        recorded.lock().expect("the recorded measures lock").clone(),
        vec![(track, crate::track_measure::measure_from_decision(&seeded))],
        "the late answer filled the requested row with its measure"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cache_answer_wakes_the_thread_waiting_for_a_visible_lookup() {
    let root = unique_visible_root("wake");
    let tracks = write_visible_tracks(&root, 1);
    let cache = CacheHandle::open_at(root.join("cache"));
    let hold = cache.hold_actor_for_test();
    let worker_cache = cache.clone();
    let path = tracks[0].clone();
    let (requested_tx, requested_rx) = mpsc::channel::<()>();
    let worker = std::thread::spawn(move || {
        let answer = worker_cache
            .request_page_lookup_with_fit(std::slice::from_ref(&path), std::thread::current())
            .expect("the open cache accepts a visible lookup request");
        let _ = requested_tx.send(());
        let started = Instant::now();
        std::thread::park_timeout(WAKE_PARK_TIMEOUT);
        let waited = started.elapsed();
        let lookup = answer
            .recv_timeout(LOOKUP_WAIT_TIMEOUT)
            .expect("the visible lookup answer arrives on its channel");
        return (waited, lookup.decisions.len());
    });
    requested_rx
        .recv_timeout(LOOKUP_WAIT_TIMEOUT)
        .expect("the worker queued its visible lookup request");
    let _ = hold.send(());
    let (waited, decision_count) = worker.join().expect("the waiting thread finished");
    assert!(
        waited < WAKE_RETURN_BOUND,
        "the cache actor woke the waiting thread after {waited:?}"
    );
    assert_eq!(
        decision_count,
        tracks.len(),
        "the answer carries one slot per requested row"
    );
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn visible_lookup_of_a_locked_cache_leaves_rows_unchanged() {
    assert_lookup_leaves_rows_for_cache("locked-rows", true);
}

#[test]
fn visible_lookup_of_a_closed_cache_leaves_rows_unchanged() {
    assert_lookup_leaves_rows_for_cache("closed-rows", false);
}

#[test]
fn a_visible_lookup_answer_fills_its_own_tracks_after_the_list_changed() {
    let root = unique_visible_root("changed-list");
    let tracks = write_visible_tracks(&root, 3);
    let cache_dir = root.join("cache");
    let cache = CacheHandle::open_at(cache_dir);
    let (mut controller, recorded) = visible_recording_controller(cache.clone());
    scan_visible_root(&mut controller, &cache, &root);
    for (index, path) in tracks.iter().enumerate() {
        cache.upsert_path(path, visible_decision(index));
    }
    cache.flush();
    let rows: Vec<usize> = (0..tracks.len()).collect();
    controller.lookup_visible_tracks(&rows);
    let _ = cache.read_stats();
    let mut reordered = tracks.clone();
    reordered.reverse();
    controller.queue.set_tracks(reordered);
    assert!(
        controller.poll_visible_track_lookup(),
        "the answer was read"
    );
    let expected: Vec<(PathBuf, crate::track_measure::TrackMeasure)> = tracks
        .iter()
        .enumerate()
        .map(|(index, path)| {
            return (
                path.clone(),
                crate::track_measure::measure_from_decision(&visible_decision(index)),
            );
        })
        .collect();
    assert_eq!(
        recorded.lock().expect("the recorded measures lock").clone(),
        expected,
        "each track keeps its own measure whatever its place in the new list"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn newer_visible_lookup_request_wins_and_bursts_do_not_pile_up() {
    let root = unique_visible_root("newer-burst");
    let tracks = write_visible_tracks(&root, 4);
    let cache_dir = root.join("cache");
    let cache = CacheHandle::open_at(cache_dir);
    let (mut controller, recorded) = visible_recording_controller(cache.clone());
    scan_visible_root(&mut controller, &cache, &root);
    for (index, path) in tracks.iter().enumerate() {
        cache.upsert_path(path, visible_decision(index));
    }
    cache.flush();
    let before = cache.read_stats();
    for index in 0..tracks.len() {
        controller.lookup_visible_tracks(&[index]);
    }
    let after_requests = cache.read_stats();
    assert_eq!(
        after_requests.page_lookups - before.page_lookups,
        1,
        "only the first request of the burst reached the actor before an answer"
    );
    assert!(
        controller.poll_visible_track_lookup(),
        "the old answer was read and replaced by the newest request"
    );
    assert!(
        recorded
            .lock()
            .expect("the recorded measures lock")
            .is_empty(),
        "the replaced older answer filled no row"
    );
    wait_for_recorded_measures(&mut controller, &recorded, 1);
    let final_stats = cache.read_stats();
    assert_eq!(
        final_stats.page_lookups - before.page_lookups,
        BURST_REQUESTS_REACHING_ACTOR,
        "the burst sent only the first and newest requests to the actor"
    );
    let newest_index = tracks.len() - 1;
    let expected = visible_decision(newest_index);
    assert_eq!(
        recorded.lock().expect("the recorded measures lock").clone(),
        vec![(
            tracks[newest_index].clone(),
            crate::track_measure::measure_from_decision(&expected),
        )],
        "the newest visible request filled its own rows"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// The startable message carries the current track and visible rows,
/// never every path on the open page.
/// What:
///     `the_startable_message_carries_only_the_current_track_and_visible_rows` counts the paths the actor received.
/// Why:
///     Copying every page path on the controller's thread made a scroll and a start grow with page and library size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Queue 120 tracks with all 120 on the open page, send 4 visible rows, count carried path entries == 5.
/// ```
#[test]
fn the_startable_message_carries_only_the_current_track_and_visible_rows() {
    const PAGE_TRACKS: usize = 120;
    const VISIBLE_ROWS: usize = 4;
    let root = unique_visible_root("startable-paths");
    let cache = CacheHandle::open_at(root.join("cache"));
    let mut controller = Controller::new(Box::new(|_| {}), None, cache.clone());
    let tracks: Vec<PathBuf> = (0..PAGE_TRACKS)
        .map(|index| return root.join(format!("track{index:03}.flac")))
        .collect();
    controller.queue.set_tracks(tracks.clone());
    controller.queue.play_index(10);
    controller.queue.set_page_scope((0..PAGE_TRACKS).collect());
    controller.visible_paths = tracks[20..20 + VISIBLE_ROWS].to_vec();
    let before = cache.read_stats();
    controller.tell_startable_tracks();
    let after = cache.read_stats();
    assert_eq!(
        after.startable_path_entries_received - before.startable_path_entries_received,
        (1 + VISIBLE_ROWS) as u64,
        "the compact message carries one current track and the visible rows only"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// A sweep of an earlier folder that was still reading when another folder was opened
/// reports what it finds under the newest generation.
#[test]
fn a_report_of_the_earlier_folders_file_tells_nothing_about_the_open_folder() {
    let scratch = unique_visible_root("earlier-folder");
    let (earlier, open) = (scratch.join("earlier"), scratch.join("open"));
    std::fs::create_dir_all(&earlier).expect("the earlier folder");
    std::fs::create_dir_all(&open).expect("the open folder");
    let (old_file, new_file) = (earlier.join("old.flac"), open.join("new.flac"));
    let (mut controller, log) = recording_controller();
    controller.source_root = Some(open.clone());
    controller.analysis_generation = 2;
    let measure = |path: &Path| {
        return (
            path.to_path_buf(),
            crate::track_measure::TrackMeasure::default(),
        );
    };
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 2,
        measures: vec![measure(&old_file)],
    });
    controller.handle_sweep_report(SweepReport::Unreadable {
        generation: 2,
        versions: vec![Some(1)],
        files: vec![old_file.clone()],
    });
    assert_eq!(
        tags(&log),
        Vec::<String>::new(),
        "nothing of the earlier folder reaches the window"
    );
    assert!(
        controller.waiting_failures.unreadable.is_empty(),
        "nothing waits to be told"
    );
    assert!(
        controller
            .reported_unplayable
            .lock()
            .expect("the reports")
            .is_empty(),
        "nothing is recorded as told"
    );
    // The control: the open folder's own files still arrive, also beside the earlier one's.
    controller.handle_sweep_report(SweepReport::Measures {
        generation: 2,
        measures: vec![measure(&old_file), measure(&new_file)],
    });
    controller.handle_sweep_report(SweepReport::Unreadable {
        generation: 2,
        versions: vec![Some(1), Some(2)],
        files: vec![old_file.clone(), new_file.clone()],
    });
    let mut told: Vec<PathBuf> = controller
        .reported_unplayable
        .lock()
        .expect("the reports")
        .keys()
        .cloned()
        .collect();
    told.extend(
        controller
            .waiting_failures
            .unreadable
            .iter()
            .map(|(path, _version)| return path.clone()),
    );
    assert_eq!(
        told,
        vec![new_file],
        "only the open folder's file is told as broken"
    );
    assert!(
        tags(&log).iter().any(|tag| return tag == "measures:1"),
        "{:?}",
        tags(&log)
    );
    std::fs::remove_dir_all(&scratch).ok();
}
