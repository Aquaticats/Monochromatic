// What:     Unit tests for `measure.rs`, pulled in by
//           `#[cfg(test)] #[path = "measure_tests.rs"] mod tests;` at
//           the bottom of `measure.rs`. Compiles only under
//           `cargo nextest run` / `cargo test`; reaches the module items
//           (including private ones) via `use super::*` because this file is
//           the `tests` CHILD of measure.
// Why:      Keep the tests beside the code without inflating
//           `measure.rs` or its max-lines budget (sibling
//           `*_tests.rs` files are exempt from the linter).

// What:     `use super::*;`. Bring the module's items into the test scope.
// Why:      Tests use `spawn_queue_measurement`, `CacheHandle`, `thread`, and helpers.
use super::*;
// What:     `use truepeak_core::Decision;`. The cached value the sweep stores.
// Why:      The poll collects a `Decision` and asserts on its measured peak.
use monochromatic_waiting_in_tests::wait_until;
use truepeak_core::Decision;
// What:     `use std::time::{Duration, SystemTime, UNIX_EPOCH};`. `Duration` for the poll
//           sleep (measure.rs no longer imports it), clock + epoch for unique names.
// Why:      Wait for the async sweep, and build a collision-free throwaway cache path.
use std::collections::HashSet;
use std::sync::{
    Mutex,
    PoisonError,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

// What:     `fn temp_cache(tag: &str) -> PathBuf`. A fresh throwaway cache-file path.
// Why:      Point the cache at disposable state, never the real config dir.
/// What:
/// `fn sweep_job(tracks, cache) -> SweepJob` builds a sweep with no current track and no sink.
/// Why:
/// the sweep tests check the cache,
/// not the reports,
/// so the reports go nowhere.
fn sweep_job(
    tracks: Vec<PathBuf>,
    cache: CacheHandle,
) -> SweepJob {
    return SweepJob {
        tracks,
        current: None,
        cache,
        sink: crate::sweep_report::noop_sink(),
        generation: 1,
        gate: Arc::new(SweepGate::new()),
        sweeps: Arc::default(),
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: None,
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        known_facts: Arc::default(),
    };
}

fn temp_cache(tag: &str) -> PathBuf {
    // What:     `let nanos = ...as_nanos();`. Nanoseconds since 1970 for uniqueness.
    // Why:      Avoid collisions across tests/runs.
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    // What:     build the path under the test scratch root in the build directory. Tail -> return.
    // Why:      Disposable location.
    return crate::test_scratch::scratch_root().join(format!(
        "mp-measure-{}-{}-{}.db",
        std::process::id(),
        nanos,
        tag
    ));
}

/// What:
/// `remove_cache_and_sidecars` deletes one temporary cache database and its Turso sidecar files.
/// Why:
/// a sweep's open database can leave `.db-wal` and `.db-shm` beside the `.db`,
/// so every test removes all three together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeCacheAndSidecars(path: string): void {
///   rmSync(path, { force: true });
///   rmSync(path.replace(/\.db$/u, '.db-wal'), { force: true });
///   rmSync(path.replace(/\.db$/u, '.db-shm'), { force: true });
/// }
/// ```
fn remove_cache_and_sidecars(path: &std::path::Path) {
    let _ = std::fs::remove_dir_all(path);
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(path.with_extension("db-wal"));
    let _ = std::fs::remove_file(path.with_extension("db-shm"));
}

// What:     `#[test]` for the shared cleanup helper.
// Why:      A sweep's cache can leave both Turso sidecars beside the database.
#[test]
fn remove_cache_and_sidecars_removes_the_database_and_both_turso_sidecars() {
    // What:     `let path = temp_cache("cleanup");`. A throwaway cache database path.
    // Why:      Point the cleanup at disposable files.
    let path = temp_cache("cleanup");
    // What:     the database path and both sidecar paths.
    // Why:      All three files are what a sweep can leave behind.
    let files = [
        path.clone(),
        path.with_extension("db-wal"),
        path.with_extension("db-shm"),
    ];
    // What:     write one file at each path.
    // Why:      Prove the cleanup deletes files that exist.
    for file in &files {
        std::fs::write(file, b"left by a sweep").expect("the cache file is written");
    }
    // What:     run the shared cleanup helper.
    // Why:      The tests use this same helper after each sweep.
    remove_cache_and_sidecars(&path);
    // What:     every database file must be gone.
    // Why:      A leftover sidecar is a dropping (issue 3703).
    for file in &files {
        assert!(!file.exists(), "{} was left behind", file.display());
    }
}

// What:     `#[test]` for the background sweep.
// Why:      Spawning over a track must populate the shared cache.
#[test]
fn spawn_queue_measurement_populates_cache() {
    // What:     `let path = temp_cache("sweep");`. Throwaway cache file.
    // Why:      Disposable state.
    let path = temp_cache("sweep");
    // What:     cache handle backed by the temp database.
    // Why:      The sweep writes here.
    let cache = CacheHandle::open_at(path.clone());
    // What:     `let fixture = PathBuf::from("fixture/tone.flac");`. The track to sweep.
    // Why:      A real file the sweep can measure.
    let fixture = PathBuf::from("fixture/tone.flac");

    // What:     `spawn_queue_measurement(vec![fixture.clone()], Arc::clone(&cache));`.
    //           Start the detached sweep over a one-track queue.
    // Why:      The behaviour under test.
    spawn_queue_measurement(sweep_job(vec![fixture.clone()], cache.clone()));

    let mut found: Option<Decision> = None;
    // What:     poll for the entry until it is there or the wait counts as a hang.
    // Why:      The sweep runs on another thread; wait for it without hanging forever.
    let hang = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while std::time::Instant::now() < hang {
        if let Some(decision) = cache.get_path(&fixture) {
            found = Some(decision);
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }

    // What:     `let decision = found.expect("background sweep did not populate the cache");`.
    //           Unwrap the polled value or fail with a message.
    // Why:      The sweep must have measured the fixture.
    let decision = found.expect("background sweep did not populate the cache");
    // What:     `assert!(decision.measured_peak > 0.05 && decision.measured_peak < 0.2, ...)`.
    //           The fixture's real level; warming full-scans, so it is the exact true peak.
    // Why:      Confirm a sane measured value, not garbage.
    assert!(
        decision.measured_peak > 0.05 && decision.measured_peak < 0.2,
        "peak was {}",
        decision.measured_peak
    );
    // What:     `assert_eq!(decision.kind, DecisionKind::ShortFullScan);`. The fixture is
    //           short, so warming's exact scan tags it short.
    // Why:      Confirm the warming path resolves an exact short decision.
    assert_eq!(decision.kind, truepeak_core::DecisionKind::ShortFullScan);

    // What:     clean up the temp cache file and its Turso sidecars.
    // Why:      No droppings.
    remove_cache_and_sidecars(&path);
}

// What:     `#[test]` parallel sweep over many tracks across codecs.
// Why:      Exercise the N-worker fan-out and the concurrent upsert path: every fingerprint
//           must land, with no worker dropping or duplicating a track.
#[test]
fn parallel_sweep_measures_every_track() {
    // What:     a throwaway cache database.
    // Why:      Disposable state.
    let path = temp_cache("parallel");
    // What:     cache handle backed by the temp database.
    // Why:      The sweep writes here.
    let cache = CacheHandle::open_at(path.clone());
    // What:     several real, decodable fixtures across codecs.
    // Why:      Give the workers enough distinct tracks to run concurrently.
    let tracks = vec![
        PathBuf::from("fixture/tone.flac"),
        PathBuf::from("fixture/tone.mp3"),
        PathBuf::from("fixture/tone.ogg"),
        PathBuf::from("fixture/tone.wav"),
        PathBuf::from("fixture/tone.opus"),
        PathBuf::from("fixture/tone.aac.m4a"),
        PathBuf::from("fixture/tone.alac.m4a"),
    ];

    // What:     run the parallel sweep over all tracks.
    // Why:      The behaviour under test.
    spawn_queue_measurement(sweep_job(tracks.clone(), cache.clone()));

    // What:     every track's fingerprint must become cached before the wait counts as a hang.
    // Why:      Confirm no worker dropped a track and every upsert landed.
    let hang = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    for track in &tracks {
        while cache.get_path(track).is_none() {
            assert!(
                std::time::Instant::now() < hang,
                "track not measured: {}",
                track.display()
            );
            thread::sleep(Duration::from_millis(25));
        }
    }

    // What:     clean up the temp database + Turso sidecars.
    // Why:      No droppings.
    remove_cache_and_sidecars(&path);
}

/// What:
/// `collecting_sink` builds a sink that keeps every report,
/// and the list it fills.
/// Why:
/// the gate tests read the progress reports to tell a finished sweep from a parked one.
fn collecting_sink() -> (SweepSink, Arc<Mutex<Vec<SweepReport>>>) {
    let reports = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&reports);
    let sink: SweepSink = Arc::new(move |report| {
        log.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(report);
    });
    return (sink, reports);
}

/// What:
/// `final_progress_seen` is true once the sweep has reported `done == total` for `total` tracks.
/// Why:
/// the coordinator sends that report after every worker has been joined,
/// so it marks the sweep's end.
fn final_progress_seen(
    reports: &Arc<Mutex<Vec<SweepReport>>>,
    total: usize,
) -> bool {
    return reports
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|report| return matches!(report, SweepReport::Progress { done, total: all, .. } if *done == total && *all == total));
}

/// What:
/// `three_fixture_tracks` lists three short decodable fixtures.
/// Why:
/// the gate tests need a few distinct tracks to claim.
fn three_fixture_tracks() -> Vec<PathBuf> {
    return vec![
        PathBuf::from("fixture/tone.flac"),
        PathBuf::from("fixture/tone.mp3"),
        PathBuf::from("fixture/tone.wav"),
    ];
}

// What: a sweep started while the gate is paused claims no track, and resuming lets it measure every track.
// Why: D107: pausing stops new claims and resume continues them. This is the guard test for the gate: without the
// admission check in `run_worker` the paused sweep measures at once and the first assertion fails.
#[test]
fn a_paused_sweep_claims_no_track_until_it_is_resumed() {
    let path = temp_cache("gate-pause");
    let cache = CacheHandle::open_at(path.clone());
    let tracks = three_fixture_tracks();
    let (sink, reports) = collecting_sink();
    let gate = Arc::new(SweepGate::new());
    gate.set_paused(true);
    spawn_queue_measurement(SweepJob {
        tracks: tracks.clone(),
        current: None,
        cache: cache.clone(),
        sink,
        generation: 1,
        gate: Arc::clone(&gate),
        sweeps: Arc::default(),
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: None,
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        known_facts: Arc::default(),
    });

    thread::sleep(Duration::from_millis(600));
    for track in &tracks {
        assert!(
            cache.get_path(track).is_none(),
            "a paused sweep measured {}",
            track.display()
        );
    }
    assert!(
        !final_progress_seen(&reports, tracks.len()),
        "a paused sweep finished"
    );

    gate.set_paused(false);
    wait_until("the resumed sweep finishes", || {
        return final_progress_seen(&reports, tracks.len());
    });
    for track in &tracks {
        wait_until("the resumed sweep measures the track", || {
            return cache.get_path(track).is_some();
        });
    }

    remove_cache_and_sidecars(&path);
}

// What: closing the gate while the sweep is parked ends the sweep without measuring anything.
// Why: shutdown while paused must not hang the coordinator that joins the workers.
#[test]
fn closing_the_gate_while_paused_ends_the_sweep_without_hanging() {
    let path = temp_cache("gate-close");
    let cache = CacheHandle::open_at(path.clone());
    let tracks = three_fixture_tracks();
    let (sink, reports) = collecting_sink();
    let gate = Arc::new(SweepGate::new());
    gate.set_paused(true);
    spawn_queue_measurement(SweepJob {
        tracks: tracks.clone(),
        current: None,
        cache: cache.clone(),
        sink,
        generation: 1,
        gate: Arc::clone(&gate),
        sweeps: Arc::default(),
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: None,
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        known_facts: Arc::default(),
    });

    thread::sleep(Duration::from_millis(300));
    assert!(!final_progress_seen(&reports, tracks.len()));
    gate.close();
    wait_until("the sweep finishes after the gate closes", || {
        return final_progress_seen(&reports, tracks.len());
    });
    for track in &tracks {
        assert!(
            cache.get_path(track).is_none(),
            "a closed gate still let {} be measured",
            track.display()
        );
    }

    remove_cache_and_sidecars(&path);
}

/// What:
/// `peak_reports_for` counts the measures with a true peak that the reports carry for tracks whose path ends with `name`.
/// Why:
/// one such measure is one decode of that file.
fn peak_reports_for(
    reports: &Arc<Mutex<Vec<SweepReport>>>,
    name: &str,
) -> usize {
    return reports
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|report| {
            return match report {
                SweepReport::Peeked {
                    measures,
                    ..
                }
                | SweepReport::Measures {
                    measures,
                    ..
                } => measures
                    .iter()
                    .filter(|(path, measure)| {
                        return path.ends_with(name) && measure.peak_dbtp.is_some();
                    })
                    .count(),
                _ => 0,
            };
        })
        .sum();
}

// What:     Two overlapping sweeps of one load decode each track once: the shared claims leave a track to whichever sweep took it.
// Why:      A report with a peak is either a decode or a peek at the cache. The sweep that is not quiet peeks the cache once,
//           before its workers start, and reports every hit. If the quiet sweep had already stored a track by then (a thread
//           that starts late, as on a loaded Windows runner, does that), the track was reported twice for one decode and the
//           count below was 2. The quiet sweep is therefore started only after the first sweep has finished its peek (its
//           first progress report comes right after it), so the cache is empty at the peek and every report is a decode.
#[test]
fn two_sweeps_of_one_load_decode_a_track_only_once() {
    let path = temp_cache("claims");
    let cache = CacheHandle::open_at(path.clone());
    let tracks = three_fixture_tracks();
    let (sink, reports) = collecting_sink();
    let sweeps: Arc<shared_by_sweeps::SharedBySweeps> = Arc::default();
    for quiet in [false, true] {
        spawn_queue_measurement(SweepJob {
            tracks: tracks.clone(),
            current: None,
            cache: cache.clone(),
            sink: Arc::clone(&sink),
            generation: 1,
            gate: Arc::new(SweepGate::new()),
            sweeps: Arc::clone(&sweeps),
            quiet,
            listed: false,
            announce: Vec::new(),
            pages: Vec::new(),
            refresh_id: None,
            on_measured: None,
            private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            known_facts: Arc::default(),
        });
        if !quiet {
            wait_until("the first sweep finishes its peek and begins", || {
                return reports
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .iter()
                    .any(|report| return matches!(report, SweepReport::Progress { .. }));
            });
        }
    }
    wait_until("the sweep of the load finishes", || {
        return final_progress_seen(&reports, tracks.len());
    });
    thread::sleep(Duration::from_millis(1_000));
    for name in ["tone.flac", "tone.mp3", "tone.wav"] {
        assert_eq!(
            peak_reports_for(&reports, name),
            1,
            "{name} was decoded once, not once per sweep"
        );
    }
    remove_cache_and_sidecars(&path);
}

#[test]
fn a_file_that_cannot_be_decoded_is_tried_again_by_the_next_sweep_of_the_same_load() {
    let path = temp_cache("retry");
    let cache = CacheHandle::open_at(path.clone());
    let broken = crate::test_scratch::scratch_root()
        .join(format!("music-player-broken-{}.flac", std::process::id()));
    std::fs::write(&broken, b"this is not audio").expect("the broken file is written");
    let (sink, reports) = collecting_sink();
    let sweeps: Arc<shared_by_sweeps::SharedBySweeps> = Arc::default();
    let unreadable = |log: &Arc<Mutex<Vec<SweepReport>>>| {
        return log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|report| return matches!(report, SweepReport::Unreadable { .. }))
            .count();
    };
    for (round, quiet) in [(1, false), (2, true)] {
        spawn_queue_measurement(SweepJob {
            tracks: vec![broken.clone()],
            current: None,
            cache: cache.clone(),
            sink: Arc::clone(&sink),
            generation: 1,
            gate: Arc::new(SweepGate::new()),
            sweeps: Arc::clone(&sweeps),
            quiet,
            listed: false,
            announce: Vec::new(),
            pages: Vec::new(),
            refresh_id: None,
            on_measured: None,
            private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            known_facts: Arc::default(),
        });
        wait_until("the sweep reports the broken file", || {
            return unreadable(&reports) >= round;
        });
    }
    let _ = std::fs::remove_file(&broken);
    remove_cache_and_sidecars(&path);
}

// A film without sound is not called unreadable and is not measured again while it stays unchanged.
#[test]
fn a_film_without_sound_is_not_reported_and_not_measured_again() {
    let path = temp_cache("no-sound");
    let cache = CacheHandle::open_at(path.clone());
    let film = PathBuf::from("fixture/picture-only.mkv");
    let (sink, reports) = collecting_sink();
    let sweeps: Arc<shared_by_sweeps::SharedBySweeps> = Arc::default();
    for round in 1..=2 {
        spawn_queue_measurement(SweepJob {
            tracks: vec![film.clone()],
            current: None,
            cache: cache.clone(),
            sink: Arc::clone(&sink),
            generation: 1,
            gate: Arc::new(SweepGate::new()),
            sweeps: Arc::clone(&sweeps),
            quiet: false,
            listed: false,
            announce: Vec::new(),
            pages: Vec::new(),
            refresh_id: None,
            on_measured: None,
            private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            known_facts: Arc::default(),
        });
        wait_until("the sweep of the film finishes", || {
            let seen = reports.lock().unwrap_or_else(PoisonError::into_inner);
            let ended = seen
                .iter()
                .filter(|report| {
                    return matches!(report, SweepReport::Progress { done, total, .. } if *done == 1 && *total == 1);
                })
                .count();
            return ended >= round;
        });
    }
    let seen = reports.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(
        !seen
            .iter()
            .any(|report| return matches!(report, SweepReport::Unreadable { .. })),
        "a film without sound is not unreadable"
    );
    let measures = seen
        .iter()
        .filter(|report| return matches!(report, SweepReport::Measures { .. }))
        .count();
    assert_eq!(
        measures, 1,
        "the unchanged film was measured once, not every sweep"
    );
    drop(seen);
    remove_cache_and_sidecars(&path);
}

// A file the system denies is the person's own setting: the sweep reports the broken file beside it alone.
#[test]
fn a_file_the_system_denies_is_not_reported_as_unreadable() {
    if crate::drive_answer::tests::rights_cannot_be_taken_away() {
        return;
    }
    let path = temp_cache("denied");
    let cache = CacheHandle::open_at(path.clone());
    let tree = crate::refresh_test_support::TempTree::new("sweep-denied");
    let denied: PathBuf = tree.path("denied.flac");
    let broken: PathBuf = tree.path("broken.flac");
    std::fs::copy("fixture/tone.flac", &denied).expect("the fixture is copied");
    std::fs::write(&broken, b"this is not audio").expect("the broken file is written");
    let _locked = crate::drive_answer::tests::Locked::new(&denied);
    let (sink, reports) = collecting_sink();
    spawn_queue_measurement(SweepJob {
        sink,
        ..sweep_job(vec![denied, broken.clone()], cache)
    });
    let told = || {
        return reports
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find_map(|report| {
                return match report {
                    SweepReport::Unreadable {
                        files,
                        ..
                    } => Some(files.clone()),
                    _ => None,
                };
            });
    };
    wait_until("the sweep reports the broken file", || {
        return told().is_some();
    });
    assert_eq!(told(), Some(vec![broken]));
    remove_cache_and_sidecars(&path);
}

/// What:
/// `lower_current_thread_to_idle` leaves the calling thread,
/// and only that thread,
/// in `SCHED_IDLE`.
/// Why:
/// musl's `sched_setscheduler` wrapper always fails with ENOSYS,
/// so a call through the C library would leave the sweep at normal priority on Alpine while still passing on glibc;
/// reading the policy back from the kernel
/// proves the direct system call took effect on whichever libc the test runs on.
#[cfg(target_os = "linux")]
#[test]
fn lower_current_thread_to_idle_puts_only_the_calling_thread_in_the_idle_class() {
    let policy_of_calling_thread = || {
        return unsafe { libc::syscall(libc::SYS_sched_getscheduler, 0) };
    };
    let before = policy_of_calling_thread();
    let lowered = std::thread::spawn(|| {
        lower_current_thread_to_idle();
        return unsafe { libc::syscall(libc::SYS_sched_getscheduler, 0) };
    })
    .join()
    .expect("the lowering thread finished");
    assert_eq!(
        lowered,
        libc::c_long::from(libc::SCHED_IDLE),
        "the lowered thread is in SCHED_IDLE"
    );
    assert_eq!(
        policy_of_calling_thread(),
        before,
        "the thread that spawned it keeps its own policy"
    );
}

/// What:
/// `poison` panics while holding `mutex`,
/// leaving the lock poisoned for the test's recovery path.
/// Why:
/// the sweep locks only become poisoned after a real panic in a holder.
fn poison<T>(mutex: &Mutex<T>) {
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("the fresh test mutex is not poisoned");
        panic!("poison the test mutex");
    }));
    assert!(poisoned.is_err(), "the test poisoned the lock");
}

/// What:
/// `a_sweep_whose_peek_found_the_cache_closed_asks_again_before_measuring` shows the sweep of an ordinary opening
/// skipping a saved level when the cache opened after its page peek.
/// Why:
/// a page lookup answered while the keystore answer is on its way carries no measures,
/// so a worker must ask once more before it measures.
#[test]
fn a_sweep_whose_peek_found_the_cache_closed_asks_again_before_measuring() {
    let path = temp_cache("peek-closed");
    let fixture = PathBuf::from("fixture/tone.flac");
    let first = CacheHandle::open_counting_answering(
        path.clone(),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        truepeak_core::KeystoreAnswer::Opened([0x11; 32]),
        crate::peakcache_events::noop_keystore_notice_sink(),
    );
    let saved = Decision {
        gain: 0.42,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.9,
        duration_secs: 0.1,
    };
    first.upsert_path(&fixture, saved);
    first.flush();
    first.close();
    let asks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let cache = CacheHandle::open_counting_answering_when_released(
        path.clone(),
        Arc::clone(&asks),
        truepeak_core::KeystoreAnswer::Opened([0x11; 32]),
        crate::peakcache_events::noop_keystore_notice_sink(),
        release_rx,
    );
    let (sink, reports) = collecting_sink();
    let measured: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let sink_measured = Arc::clone(&measured);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "Arc::new stores the callback past the call and the dyn Fn needs a static closure"
        )
    )]
    let notify: crate::sweep_report::MeasureNotify = Arc::new(
        move |measured_path: &Path,
              _stamp: crate::sweep_report::FileStamp,
              _decision: &Decision| {
            sink_measured
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(measured_path.to_path_buf());
        },
    );
    let gate = Arc::new(SweepGate::new());
    gate.set_paused(true);
    spawn_queue_measurement(SweepJob {
        tracks: vec![fixture.clone()],
        current: None,
        cache: cache.clone(),
        sink,
        generation: 1,
        gate: Arc::clone(&gate),
        sweeps: Arc::default(),
        quiet: false,
        listed: false,
        announce: Vec::new(),
        pages: Vec::new(),
        refresh_id: None,
        on_measured: Some(notify),
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        known_facts: Arc::default(),
    });
    wait_until("the page peek asks the keystore", || {
        return asks.load(std::sync::atomic::Ordering::SeqCst) >= 1;
    });
    release_tx.send(()).expect("the keystore answer waits");
    wait_until("the cache opens promptly with the saved level", || {
        return cache.get_path(&fixture).is_some();
    });
    gate.set_paused(false);
    wait_until("the sweep finishes", || {
        return final_progress_seen(&reports, 1);
    });
    assert!(
        !measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&fixture),
        "the sweep measured a song whose saved level the cache had once it opened"
    );
    let second_held = cache;
    second_held.close();
    remove_cache_and_sidecars(&path);
}

/// What:
/// `shared_for_poison_test` builds the sweep state with no tracks and the given sink.
/// Why:
/// the lock recovery tests call the claim,
/// failure and unreadable helpers directly.
fn shared_for_poison_test(sink: SweepSink) -> SweepShared {
    return SweepShared {
        tracks: Arc::from(Vec::<PathBuf>::new()),
        cursor: std::sync::atomic::AtomicUsize::new(0),
        visited: std::sync::atomic::AtomicUsize::new(0),
        cache: CacheHandle::open_degraded(),
        known: HashSet::new(),
        sink,
        generation: 1,
        gate: Arc::new(SweepGate::new()),
        sweeps: Arc::default(),
        number: 1,
        ended: std::sync::atomic::AtomicBool::new(false),
        failed: Mutex::new(Vec::new()),
        quiet: false,
        on_measured: None,
        private_levels: Arc::new(std::sync::atomic::AtomicBool::new(true)),
        cache_unavailable: false,
    };
}

#[test]
fn claim_and_release_survive_a_poisoned_claims_lock() {
    let shared = shared_for_poison_test(crate::sweep_report::noop_sink());
    poison(&shared.sweeps.taken.files);
    assert!(
        matches!(shared.sweeps.taken.claim(42, 1), Claim::Read),
        "the first claim takes the key"
    );
    assert!(
        matches!(shared.sweeps.taken.claim(42, 1), Claim::Leave),
        "a second claim sees the key"
    );
    shared.sweeps.taken.release(42);
    assert!(
        matches!(shared.sweeps.taken.claim(42, 1), Claim::Read),
        "the recovered claim lock releases the key"
    );
}

#[test]
fn report_unreadable_survives_a_poisoned_failure_lock() {
    let (sink, reports) = collecting_sink();
    let shared = shared_for_poison_test(sink);
    let broken = PathBuf::from("/music/poisoned-unreadable.flac");
    shared
        .failed
        .lock()
        .expect("the fresh failure lock is not poisoned")
        .push(broken.clone());
    poison(&shared.failed);
    report_unreadable(&shared);
    let unreadable: Vec<PathBuf> = reports
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .find_map(|report| {
            return if let SweepReport::Unreadable {
                files,
                ..
            } = report
            {
                Some(files.clone())
            } else {
                None
            };
        })
        .expect("the unreadable report was sent");
    assert_eq!(
        unreadable,
        vec![broken],
        "the failure survived the poisoned lock"
    );
}

#[test]
fn a_failed_decode_is_remembered_under_a_poisoned_failure_lock() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock should be after Unix epoch")
        .as_nanos();
    let broken = crate::test_scratch::scratch_root().join(format!(
        "music-player-poison-broken-{}-{nanos}.flac",
        std::process::id()
    ));
    std::fs::write(&broken, b"this is not audio").expect("the broken file is written");
    let shared = shared_for_poison_test(crate::sweep_report::noop_sink());
    poison(&shared.failed);
    measure_one(&broken, &shared, &shared.sweeps.turns.take(1));
    let failed = shared
        .failed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    assert_eq!(failed, vec![broken.clone()], "the failed path is recorded");
    let _ = std::fs::remove_file(&broken);
}

/// Counts real file opens under the fixture library with Linux inotify.
/// Why:
/// a host test has to prove the actor opens no cached music file for the locks;
/// watching the directories observes every open from any module without a test hook inside the cache crate.
#[cfg(target_os = "linux")]
mod opened_files {
    use std::os::unix::ffi::OsStrExt;
    use std::path::{
        Path,
        PathBuf,
    };

    /// One inotify descriptor watching every directory of a fixture tree for open events.
    pub(super) struct OpenCounter {
        /// The inotify instance,
        /// created non-blocking so draining never waits.
        fd: libc::c_int,
        /// Watch descriptor paired with the directory path each one watches.
        watched: Vec<(libc::c_int, PathBuf)>,
    }

    impl OpenCounter {
        /// Start watching `root` and every directory below it for file opens.
        pub(super) fn watch_tree(root: &Path) -> Self {
            let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
            assert!(
                fd >= 0,
                "inotify_init1 failed: {}",
                std::io::Error::last_os_error()
            );
            let mut counter = Self {
                fd,
                watched: Vec::new(),
            };
            counter.add_tree(root);
            return counter;
        }

        /// Add watches on `root` and each of its subdirectories with an iterative folder walk.
        fn add_tree(
            &mut self,
            root: &Path,
        ) {
            let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
            while let Some(dir) = stack.pop() {
                let c_path = std::ffi::CString::new(dir.as_os_str().as_bytes())
                    .expect("the fixture path has no NUL byte");
                let wd =
                    unsafe { libc::inotify_add_watch(self.fd, c_path.as_ptr(), libc::IN_OPEN) };
                assert!(
                    wd >= 0,
                    "inotify_add_watch failed for {}: {}",
                    dir.display(),
                    std::io::Error::last_os_error()
                );
                self.watched.push((wd, dir.clone()));
                for entry in std::fs::read_dir(&dir)
                    .expect("the fixture folder is readable")
                    .flatten()
                {
                    if entry
                        .file_type()
                        .expect("the entry type is readable")
                        .is_dir()
                    {
                        stack.push(entry.path());
                    }
                }
            }
        }

        /// Drain pending open events and return the full path of every opened file.
        pub(super) fn take(&mut self) -> Vec<PathBuf> {
            let mut buffer: [u8; 4096] = [0_u8; 4096];
            let mut opened: Vec<PathBuf> = Vec::new();
            loop {
                let count =
                    unsafe { libc::read(self.fd, buffer.as_mut_ptr().cast(), buffer.len()) };
                if count < 0 {
                    let error = std::io::Error::last_os_error();
                    if error.kind() == std::io::ErrorKind::WouldBlock {
                        break;
                    }
                    panic!("reading the inotify descriptor failed: {error}");
                }
                if count == 0 {
                    break;
                }
                let mut offset: usize = 0;
                while offset < count as usize {
                    let header = unsafe {
                        std::ptr::read_unaligned(
                            buffer.as_ptr().add(offset).cast::<libc::inotify_event>(),
                        )
                    };
                    let name_start: usize = offset + std::mem::size_of::<libc::inotify_event>();
                    let name_length: usize = header.len as usize;
                    let raw_name: &[u8] = &buffer[name_start..name_start + name_length];
                    let name_end: usize = raw_name
                        .iter()
                        .position(|byte| return *byte == 0)
                        .unwrap_or(raw_name.len());
                    let name = std::ffi::OsStr::from_bytes(&raw_name[..name_end]);
                    if header.mask & libc::IN_OPEN != 0
                        && header.mask & libc::IN_ISDIR == 0
                        && !name.is_empty()
                    {
                        for (wd, dir) in &self.watched {
                            if *wd == header.wd {
                                opened.push(dir.join(name));
                                break;
                            }
                        }
                    }
                    offset += std::mem::size_of::<libc::inotify_event>() + name_length;
                }
            }
            return opened;
        }
    }

    impl Drop for OpenCounter {
        fn drop(&mut self) {
            unsafe {
                libc::close(self.fd);
            }
        }
    }
}

/// The test secret matches `CacheHandle::open_at`'s constant test answer.
// Only the Linux tests, which watch what is opened, use these.
#[cfg(target_os = "linux")]
const RELOCK_TEST_SECRET: [u8; 32] = [0xA5_u8; 32];
/// Subfolders in the cache relock fixture.
#[cfg(target_os = "linux")]
const RELOCK_FOLDERS: usize = 6;
/// Cached tracks per subfolder,
/// giving several thousand tracks in all.
#[cfg(target_os = "linux")]
const RELOCK_TRACKS_PER_FOLDER: usize = 500;

/// Build a fresh disposable folder for one relock test.
#[cfg(target_os = "linux")]
fn relock_unique_root(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    let root = crate::test_scratch::scratch_root()
        .join(format!("mp-relock-{}-{nanos}-{tag}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the test root is created");
    return root;
}

/// Write the large cached library fixture and return its paths in queue-independent order.
#[cfg(target_os = "linux")]
fn relock_library_fixture(root: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for folder_index in 0..RELOCK_FOLDERS {
        let folder = root.join(format!("Album {folder_index}"));
        std::fs::create_dir_all(&folder).expect("the fixture album is created");
        for track_index in 0..RELOCK_TRACKS_PER_FOLDER {
            let global: usize = folder_index * RELOCK_TRACKS_PER_FOLDER + track_index;
            let extension: &str = if global % 2 == 0 { "opus" } else { "flac" };
            let path = folder.join(format!("Track {track_index:04}.{extension}"));
            let length: usize = 64 + global % 900;
            std::fs::write(&path, vec![(global % 251) as u8; length])
                .expect("the fixture track is written");
            paths.push(path);
        }
    }
    return paths;
}

/// Seed a cache with contents,
/// measurements and locks for every fixture track.
#[cfg(target_os = "linux")]
fn seed_relock_cache(
    cache_dir: &Path,
    paths: &[PathBuf],
) -> Vec<truepeak_core::PrivacyCacheListed> {
    let listed: Vec<truepeak_core::PrivacyCacheListed> = paths
        .iter()
        .map(|path| {
            return crate::peakcache::listed_from_path(path).expect("fixture metadata is readable");
        })
        .collect();
    let mut library = truepeak_core::PrivacyCacheLibrary::open(
        cache_dir,
        crate::peakcache::cache_identity(),
        64 << 20,
        16 << 20,
    )
    .expect("the seed cache opens");
    let unlocked = library
        .unlock(
            &listed,
            truepeak_core::KeystoreAnswer::Opened(RELOCK_TEST_SECRET),
            &mut |_| return None,
        )
        .expect("the seed cache unlocks");
    assert_eq!(
        unlocked.opened,
        truepeak_core::PrivacyCacheOpened::Keystore,
        "the seed cache opened from its test secret"
    );
    let clusters = library.clusters(&listed);
    let mut contents: Vec<Option<u128>> = Vec::with_capacity(listed.len());
    for index in 0..listed.len() {
        let reader = truepeak_core::FileReadAt::open(&paths[index]).expect("fixture track opens");
        let (content, _reads) = truepeak_core::content_id(
            &reader,
            truepeak_core::ContentFormat::from_name(&listed[index].name),
        )
        .expect("fixture content id");
        library
            .resolve(&listed, &clusters, index, content)
            .expect("fixture content resolves");
        library.put_measurement(
            &listed,
            &clusters,
            index,
            content,
            Decision {
                gain: 0.5,
                kind: truepeak_core::DecisionKind::FullScanExact,
                measured_peak: 0.8,
                duration_secs: 120.0,
            },
            0,
        );
        contents.push(Some(content));
    }
    let fresh: Vec<bool> = vec![true; listed.len()];
    library
        .relock(&listed, &fresh, &contents)
        .expect("seed locks are written");
    library.save().expect("seed cache is saved");
    return listed;
}

/// Scan `root` through a controller so the actor catalog holds the walk's listings.
#[cfg(target_os = "linux")]
fn scan_relock_root(
    root: &Path,
    cache: &CacheHandle,
) {
    let mut controller =
        crate::controller::Controller::new(Box::new(|_update| {}), None, cache.clone());
    controller.scan_root_into_queue(root.to_path_buf());
    let _ = cache.read_stats();
}

/// Collect the bytes of every lock store file and units table under a cache folder.
#[cfg(target_os = "linux")]
fn lock_files(cache_dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut out: std::collections::BTreeMap<String, Vec<u8>> = std::collections::BTreeMap::new();
    let mut stack: Vec<PathBuf> = vec![cache_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let relative = path
                .strip_prefix(cache_dir)
                .expect("cache entry is below the cache folder")
                .to_string_lossy()
                .into_owned();
            if relative.contains("/locks/") || relative.ends_with("/units") {
                out.insert(
                    relative,
                    std::fs::read(&path).expect("cache file is readable"),
                );
            }
        }
    }
    return out;
}

/// Run a sweep synchronously on a worker thread and wait until its queued relock finished.
#[cfg(target_os = "linux")]
fn run_sweep_and_wait(
    cache: &CacheHandle,
    tracks: Vec<PathBuf>,
) {
    let job = sweep_job(tracks, cache.clone());
    let worker = thread::spawn(move || return run_sweep(job));
    worker.join().expect("the sweep thread finishes");
    cache.wait_for_writes();
}

/// Wait until a track's gain is present in the lock-free table.
#[cfg(target_os = "linux")]
fn wait_for_relock_gain(
    cache: &CacheHandle,
    path: &Path,
) {
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while std::time::Instant::now() < deadline {
        if cache.gain_of_path(path).is_some() {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("the gain table did not fill for {}", path.display());
}

/// Wait until every path has a cached decision.
#[cfg(target_os = "linux")]
fn wait_for_decisions(
    cache: &CacheHandle,
    paths: &[PathBuf],
) {
    let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    loop {
        if paths
            .iter()
            .all(|path| return cache.get_path(path).is_some())
        {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the changed and new tracks did not get decisions before the deadline"
        );
        thread::sleep(Duration::from_millis(20));
    }
}

/// A start and a rescan of thousands of cached tracks unchanged must stat no track and open no music file.
#[cfg(target_os = "linux")]
#[test]
fn a_start_and_an_unchanged_rescan_stat_and_open_no_cached_track() {
    let root = relock_unique_root("rescan-unchanged");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths: Vec<PathBuf> = relock_library_fixture(&library_dir);
    let _listed = seed_relock_cache(&cache_dir, &paths);
    let cache = CacheHandle::open_at(cache_dir.clone());
    let mut controller =
        crate::controller::Controller::new(Box::new(|_update| {}), None, cache.clone());
    controller.scan_root_into_queue(library_dir.clone());
    let _ = cache.read_stats();
    let _ = cache.lookup_page_with_fit(&paths[..20]);
    wait_for_relock_gain(&cache, &paths[0]);

    let mut counter = opened_files::OpenCounter::watch_tree(&library_dir);
    crate::peakcache::reset_fingerprint_calls();
    crate::peakcache::reset_listed_calls();
    controller.prepare_peak_for_path(
        &paths[0],
        crate::decode::AudioSpec {
            rate: 8_000,
            channels: 1,
            duration_secs: 120.0,
        },
    );
    let _ = cache.read_stats();
    assert!(
        counter.take().is_empty(),
        "a start opened a cached music file"
    );
    assert_eq!(
        crate::peakcache::listed_calls(),
        0,
        "a start statted music files through the cache actor"
    );
    assert_eq!(
        crate::peakcache::fingerprint_calls(),
        0,
        "a start statted music files for a fingerprint"
    );

    let (started_tx, started_rx) = std::sync::mpsc::channel::<()>();
    let sender = started_tx.clone();
    controller.sweep_sink = Arc::new(move |report| {
        if matches!(report, crate::sweep_report::SweepReport::RefreshDone { .. }) {
            let _ = sender.send(());
        }
    });
    crate::peakcache::reset_fingerprint_calls();
    crate::peakcache::reset_listed_calls();
    controller.handle_command(crate::command::Command::Rescan);
    started_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the rescan's refresh sweep finished");
    let _ = cache.read_stats();

    assert_eq!(
        crate::peakcache::listed_calls(),
        0,
        "an unchanged rescan statted tracks through the cache actor"
    );
    assert_eq!(
        crate::peakcache::fingerprint_calls(),
        0,
        "an unchanged rescan statted tracks for a fingerprint"
    );
    let opened: Vec<PathBuf> = counter.take();
    assert!(
        opened.is_empty(),
        "an unchanged rescan opened {}, first {}",
        opened.len(),
        opened[0].display()
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// A start and a rescan with three changed,
/// three new and three removed cached tracks must open and stat at most the changed and new tracks.
#[cfg(target_os = "linux")]
#[test]
fn a_start_and_a_rescan_with_a_few_changes_touch_at_most_those_files() {
    let root = relock_unique_root("rescan-changes");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths: Vec<PathBuf> = relock_library_fixture(&library_dir);
    let _listed = seed_relock_cache(&cache_dir, &paths);
    let cache = CacheHandle::open_at(cache_dir.clone());
    let mut controller =
        crate::controller::Controller::new(Box::new(|_update| {}), None, cache.clone());
    controller.scan_root_into_queue(library_dir.clone());
    let _ = cache.read_stats();
    let _ = cache.lookup_page_with_fit(&paths[..20]);
    wait_for_relock_gain(&cache, &paths[0]);

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tone = manifest.join("fixture").join("tone.flac");
    let changed: Vec<PathBuf> = vec![paths[101].clone(), paths[103].clone(), paths[105].clone()];
    let removed: Vec<PathBuf> = vec![
        paths[2000].clone(),
        paths[2002].clone(),
        paths[2004].clone(),
    ];
    let _ = cache.lookup_page_with_fit(&removed);
    wait_for_relock_gain(&cache, &removed[0]);
    let new_folder = library_dir.join("Album 0");
    let new_paths: Vec<PathBuf> = vec![
        new_folder.join("New A.flac"),
        new_folder.join("New B.flac"),
        new_folder.join("New C.flac"),
    ];
    for path in &changed {
        std::fs::copy(&tone, path).expect("changed track is written");
    }
    for path in &new_paths {
        std::fs::copy(&tone, path).expect("new track is written");
    }
    for path in &removed {
        std::fs::remove_file(path).expect("removed track is removed");
    }
    let mut expected_touched: HashSet<PathBuf> = changed.iter().cloned().collect();
    expected_touched.extend(new_paths.iter().cloned());

    let mut counter = opened_files::OpenCounter::watch_tree(&library_dir);
    crate::peakcache::reset_fingerprint_calls();
    crate::peakcache::reset_listed_calls();
    controller.prepare_peak_for_path(
        &paths[0],
        crate::decode::AudioSpec {
            rate: 8_000,
            channels: 1,
            duration_secs: 120.0,
        },
    );
    let _ = cache.read_stats();
    assert!(
        counter.take().is_empty(),
        "a start opened a cached music file"
    );
    assert_eq!(
        crate::peakcache::listed_calls(),
        0,
        "a start statted music files through the cache actor"
    );
    assert_eq!(
        crate::peakcache::fingerprint_calls(),
        0,
        "a start statted music files for a fingerprint"
    );

    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let sender = done_tx.clone();
    controller.sweep_sink = Arc::new(move |report| {
        if let crate::sweep_report::SweepReport::Progress {
            done,
            total,
            ..
        } = report
            && total > 0
            && done == total
        {
            let _ = sender.send(());
        }
    });
    crate::peakcache::reset_fingerprint_calls();
    crate::peakcache::reset_listed_calls();
    controller.handle_command(crate::command::Command::Rescan);
    done_rx
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("the rescan's loading sweep finished");
    let expected_list: Vec<PathBuf> = expected_touched.iter().cloned().collect();
    wait_for_decisions(&cache, &expected_list);
    let _ = cache.read_stats();

    assert!(
        crate::peakcache::listed_calls() <= expected_touched.len(),
        "the rescan statted {} tracks through the cache actor, more than the {} changed or new",
        crate::peakcache::listed_calls(),
        expected_touched.len()
    );
    assert!(
        crate::peakcache::fingerprint_calls() <= expected_touched.len(),
        "the rescan fingerprinted {} tracks, more than the {} changed or new",
        crate::peakcache::fingerprint_calls(),
        expected_touched.len()
    );
    let opened: HashSet<PathBuf> = counter.take().into_iter().collect();
    let unexpected: Vec<PathBuf> = opened.difference(&expected_touched).cloned().collect();
    assert!(
        unexpected.is_empty(),
        "a cached track opened beside the changed ones: {}",
        unexpected[0].display()
    );
    assert_eq!(
        opened, expected_touched,
        "the changed and new tracks are the only ones opened"
    );
    assert_eq!(
        cache.gain_of_path(&removed[0]),
        None,
        "a removed track dropped its gain-table entry"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// The inotify open counter must see one real open before its zero counts mean anything.
#[cfg(target_os = "linux")]
#[test]
fn the_open_counter_sees_a_real_music_file_open() {
    let root = relock_unique_root("counter");
    let folder = root.join("Album");
    std::fs::create_dir_all(&folder).expect("the fixture album is created");
    let track = folder.join("one.flac");
    std::fs::write(&track, b"bytes").expect("the fixture track is written");
    let mut counter = opened_files::OpenCounter::watch_tree(&root);
    drop(std::fs::File::open(&track).expect("the fixture track opens"));
    assert_eq!(
        counter.take(),
        vec![track],
        "the counter reports the real open"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// A start and a sweep over thousands of cached tracks must open no music file for the locks.
#[cfg(target_os = "linux")]
#[test]
fn a_start_and_a_sweep_of_cached_tracks_open_no_music_file_for_the_locks() {
    let root = relock_unique_root("cached-sweep");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths: Vec<PathBuf> = relock_library_fixture(&library_dir);
    let _listed = seed_relock_cache(&cache_dir, &paths);
    let locks_before = lock_files(&cache_dir);
    let cache = CacheHandle::open_at(cache_dir.clone());
    scan_relock_root(&library_dir, &cache);
    let _ = cache.lookup_page_with_fit(&paths[..20]);
    wait_for_relock_gain(&cache, &paths[0]);
    let mut counter = opened_files::OpenCounter::watch_tree(&library_dir);
    let mut controller =
        crate::controller::Controller::new(Box::new(|_update| {}), None, cache.clone());
    controller.prepare_peak_for_path(
        &paths[0],
        crate::decode::AudioSpec {
            rate: 8_000,
            channels: 1,
            duration_secs: 120.0,
        },
    );
    let _ = cache.read_stats();
    let start_opened: Vec<PathBuf> = counter.take();
    assert!(
        start_opened.is_empty(),
        "a start opened a cached music file: {}",
        start_opened[0].display()
    );
    crate::peakcache::reset_fingerprint_calls();
    run_sweep_and_wait(&cache, paths.clone());
    let sweep_opened: Vec<PathBuf> = counter.take();
    if !sweep_opened.is_empty() {
        panic!(
            "a sweep opened {} cached music files, first {}",
            sweep_opened.len(),
            sweep_opened[0].display()
        );
    }
    assert_eq!(
        crate::peakcache::fingerprint_calls(),
        0,
        "an unchanged cached sweep statted files with fingerprint"
    );
    assert_eq!(
        lock_files(&cache_dir),
        locks_before,
        "an unchanged sweep rewrote the locks"
    );
    drop(controller);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// A sweep with three new files must open at most those three,
/// never a cached track.
#[cfg(target_os = "linux")]
#[test]
fn a_sweep_after_three_new_files_opens_at_most_those_three() {
    let root = relock_unique_root("three-new");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let cached_paths: Vec<PathBuf> = relock_library_fixture(&library_dir);
    let _listed = seed_relock_cache(&cache_dir, &cached_paths);
    let cache = CacheHandle::open_at(cache_dir.clone());
    scan_relock_root(&library_dir, &cache);
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let new_folder = library_dir.join("Album 0");
    let new_opus = new_folder.join("New A.opus");
    let new_flac_a = new_folder.join("New B.flac");
    let new_flac_b = new_folder.join("New C.flac");
    std::fs::copy(manifest.join("fixture").join("tone.opus"), &new_opus)
        .expect("new opus is copied");
    std::fs::copy(manifest.join("fixture").join("tone.flac"), &new_flac_a)
        .expect("new flac is copied");
    std::fs::copy(manifest.join("fixture").join("tone.flac"), &new_flac_b)
        .expect("second new flac is copied");
    let new_paths: Vec<PathBuf> = vec![new_opus.clone(), new_flac_a.clone(), new_flac_b.clone()];
    cache.refresh_listings(&new_paths);
    let _ = cache.read_stats();
    let mut all_paths: Vec<PathBuf> = cached_paths.clone();
    all_paths.extend(new_paths.iter().cloned());
    let mut counter = opened_files::OpenCounter::watch_tree(&library_dir);
    cache.relock_unit(&all_paths);
    cache.wait_for_writes();
    let relock_opened: Vec<PathBuf> = counter.take();
    assert!(
        relock_opened.is_empty(),
        "a relock before measuring opened a cached or new music file: {}",
        relock_opened[0].display()
    );
    run_sweep_and_wait(&cache, all_paths);
    let opened: Vec<PathBuf> = counter.take();
    let unique_opened: HashSet<PathBuf> = opened.into_iter().collect();
    let new_set: HashSet<PathBuf> = new_paths.iter().cloned().collect();
    let unexpected: Vec<PathBuf> = unique_opened.difference(&new_set).cloned().collect();
    assert!(
        unexpected.is_empty(),
        "a cached music file opened beside the new ones: {}",
        unexpected[0].display()
    );
    assert_eq!(
        unique_opened, new_set,
        "the three new files are the only ones opened"
    );
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}

/// Renewals after single changes cover the whole folder.
#[cfg(target_os = "linux")]
#[path = "measure_whole_unit_tests.rs"]
mod whole_unit;

/// Renewing locks after a changed mtime writes the same records as building them from the files.
#[cfg(target_os = "linux")]
#[test]
fn renewed_locks_match_the_locks_built_from_the_files() {
    let root = relock_unique_root("same-locks");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let album = library_dir.join("Album");
    std::fs::create_dir_all(&album).expect("the fixture album is created");
    let mut paths: Vec<PathBuf> = Vec::new();
    for index in 0..24_usize {
        let extension: &str = if index % 2 == 0 { "opus" } else { "flac" };
        let path = album.join(format!("Track {index:02}.{extension}"));
        std::fs::write(&path, vec![(index % 251) as u8; 96 + index])
            .expect("the fixture track is written");
        paths.push(path);
    }
    let old_listed = seed_relock_cache(&cache_dir, &paths);
    let cache = CacheHandle::open_at(cache_dir.clone());
    scan_relock_root(&library_dir, &cache);
    let generation_dir = std::fs::read_dir(&cache_dir)
        .expect("the cache folder is readable")
        .flatten()
        .map(|entry| return entry.path())
        .find(|path| {
            return path
                .file_name()
                .is_some_and(|name| return name.to_string_lossy().starts_with("gen-"));
        })
        .expect("the cache generation exists");
    let locks_dir = generation_dir.join("locks");
    let old_min_id: u64 = old_listed
        .iter()
        .map(|row| {
            let input = truepeak_core::cache_derive::stat_input(row.size, row.mtime_ns, &row.name);
            return truepeak_core::cache_record::derive(
                truepeak_core::cache_record::Kind::Stat,
                &RELOCK_TEST_SECRET,
                &input,
            )
            .id;
        })
        .min()
        .expect("the fixture has files");
    let shift_seconds: u64 =
        u64::try_from(truepeak_core::cache_derive::SHIFT_STEP_NS / 1_000_000_000)
            .expect("the shift step is whole seconds");
    let mut chosen: Option<(usize, u64)> = None;
    'search: for offset in 0..shift_seconds {
        let seconds = 1_800_000_000_u64 + offset;
        let mtime_ns: i128 = i128::from(seconds) * 1_000_000_000_i128;
        for (index, row) in old_listed.iter().enumerate() {
            let input = truepeak_core::cache_derive::stat_input(row.size, mtime_ns, &row.name);
            let id = truepeak_core::cache_record::derive(
                truepeak_core::cache_record::Kind::Stat,
                &RELOCK_TEST_SECRET,
                &input,
            )
            .id;
            if id < old_min_id {
                chosen = Some((index, seconds));
                break 'search;
            }
        }
    }
    let (changed_index, changed_seconds) = chosen.expect("a new time lowers the unit key");
    let changed_path = paths[changed_index].clone();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&changed_path)
        .expect("the changed fixture opens");
    file.set_modified(UNIX_EPOCH + Duration::from_secs(changed_seconds))
        .expect("the changed fixture mtime is set");
    drop(file);

    let updated_listed: Vec<truepeak_core::PrivacyCacheListed> = paths
        .iter()
        .map(|path| {
            return crate::peakcache::listed_from_path(path).expect("updated metadata is readable");
        })
        .collect();
    let mut contents: Vec<Option<u128>> = Vec::with_capacity(updated_listed.len());
    for index in 0..updated_listed.len() {
        let reader = truepeak_core::FileReadAt::open(&paths[index]).expect("control track opens");
        let (content, _reads) = truepeak_core::content_id(
            &reader,
            truepeak_core::ContentFormat::from_name(&updated_listed[index].name),
        )
        .expect("control content id");
        contents.push(Some(content));
    }

    cache.refresh_listings(std::slice::from_ref(&changed_path));
    let _ = cache.read_stats();
    let mut counter = opened_files::OpenCounter::watch_tree(&library_dir);
    run_sweep_and_wait(&cache, paths.clone());
    let opened: Vec<PathBuf> = counter.take();
    if !opened.is_empty() {
        panic!(
            "renewing the locks opened {}, first {}",
            opened.len(),
            opened[0].display()
        );
    }

    let salt_bytes = std::fs::read(generation_dir.join("salt")).expect("the salt file is readable");
    let salt = u64::from_le_bytes([
        salt_bytes[0],
        salt_bytes[1],
        salt_bytes[2],
        salt_bytes[3],
        salt_bytes[4],
        salt_bytes[5],
        salt_bytes[6],
        salt_bytes[7],
    ]);
    let time_members: Vec<truepeak_core::cache_locks::Member> = updated_listed
        .iter()
        .map(|row| {
            return truepeak_core::cache_locks::Member {
                size: row.size,
                digest: truepeak_core::cache_locks::member_digest(
                    row.size,
                    row.mtime_ns,
                    row.btime_ns,
                ),
            };
        })
        .collect();
    let mut opus_members: Vec<truepeak_core::cache_locks::Member> = Vec::new();
    for index in 0..updated_listed.len() {
        if truepeak_core::ContentFormat::from_name(&updated_listed[index].name)
            == truepeak_core::ContentFormat::Opus
            && let Some(content) = contents[index]
        {
            opus_members.push(truepeak_core::cache_locks::Member {
                size: updated_listed[index].size,
                digest: truepeak_core::cache_locks::opus_digest(
                    content,
                    updated_listed[index].size,
                ),
            });
        }
    }
    let mut expected_records: Vec<[u8; truepeak_core::cache_locks::REC_LEN]> = Vec::new();
    for is_root in [true, false] {
        let time_count = truepeak_core::cache_locks::lock_count(time_members.len(), is_root);
        expected_records.extend(truepeak_core::cache_locks::build(
            &time_members,
            salt,
            &RELOCK_TEST_SECRET,
            time_count,
        ));
        let opus_count = truepeak_core::cache_locks::lock_count(opus_members.len(), is_root);
        expected_records.extend(truepeak_core::cache_locks::build(
            &opus_members,
            salt ^ truepeak_core::cache_locks::OPUS_SALT,
            &RELOCK_TEST_SECRET,
            opus_count,
        ));
    }
    let lock_dirs: Vec<PathBuf> = std::fs::read_dir(&locks_dir)
        .expect("the lock folder is readable")
        .flatten()
        .map(|entry| return entry.path())
        .filter(|path| return path.is_dir())
        .collect();
    let mut lock_stores: Vec<truepeak_core::cache_store::Store> =
        Vec::with_capacity(lock_dirs.len());
    for unit_lock_dir in &lock_dirs {
        lock_stores.push(
            truepeak_core::cache_store::Store::open(
                unit_lock_dir,
                truepeak_core::cache_store::Config {
                    family: 3,
                    rec_lens: vec![truepeak_core::cache_locks::REC_LEN],
                    key: truepeak_core::cache_derive::lock_file_key(salt),
                    cache_bytes: 16 << 20,
                    transient_bytes: 4 << 20,
                    merge: false,
                    fan_in: 8,
                },
            )
            .expect("the lock store opens"),
        );
    }
    let mut raw_records: Vec<Vec<u8>> = Vec::new();
    for record in &expected_records {
        let id = u64::from_be_bytes([
            record[0], record[1], record[2], record[3], record[4], record[5], record[6], record[7],
        ]);
        let mut matched: bool = false;
        for lock_store in &mut lock_stores {
            raw_records.clear();
            lock_store
                .get(0, id, &mut raw_records)
                .expect("the lock lookup works");
            if raw_records
                .iter()
                .any(|raw| return raw.as_slice() == record.as_slice())
            {
                matched = true;
                break;
            }
        }
        assert!(
            matched,
            "a renewed lock record differs from the record built from the files"
        );
    }
    drop(lock_stores);
    drop(cache);
    let _ = std::fs::remove_dir_all(&root);
}
