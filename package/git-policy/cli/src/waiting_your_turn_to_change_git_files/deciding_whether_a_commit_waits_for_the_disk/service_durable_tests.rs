//! Controls for the queue of the landing's syncs:
//! what a publishing landing queues,
//! what a landing that publishes nothing makes at once,
//! and the flush of the index that follows `core.fsync`.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::BACKGROUND_SYNCED;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::Pending;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::drain;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::sync_batch;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// The names of the syncs a closure's landing queued or waited for,
/// from the events of this thread.
fn events_of(run: impl FnOnce()) -> Vec<String> {
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
    run();
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::take_events();
}

/// A record file to flush.
fn record(name: &str) -> (std::path::PathBuf, File) {
    let root = fixture(name);
    let path = root.join("record");
    std::fs::write(&path, b"record").expect("record");
    let file = File::open(&path).expect("open");
    return (root, file);
}

/// A landing that publishes queues its flush and the background thread makes it;
/// nothing is made on the caller's thread.
#[test]
fn a_published_landing_queues_and_the_background_thread_flushes() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let (root, file) = record("durable-published");
        let before = BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst);
        let events = events_of(|| {
            let deferral = begin(false);
            flush_file(&file, "x").expect("queued");
            deferral.settle(true);
        });
        assert_eq!(events, vec![String::from("sync-queued:x")]);
        drain();
        assert!(
            BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst) > before,
            "the background thread flushed it"
        );
        remove(root.as_path());
    });
}

/// A landing that publishes nothing flushes what it queued before `settle` returns.
#[test]
fn an_unpublished_landing_forces_what_it_queued() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let (root, file) = record("durable-unpublished");
        let events = events_of(|| {
            let deferral = begin(false);
            flush_file(&file, "x").expect("queued");
            deferral.settle(false);
        });
        assert_eq!(
            events,
            vec![String::from("sync-queued:x"), String::from("sync-waited:x")]
        );
        remove(root.as_path());
    });
}

/// A deferral dropped without settling (a panic in the landing) forces its queue too,
/// and ends the deferral.
#[test]
fn a_dropped_deferral_forces_and_ends() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let (root, file) = record("durable-dropped");
        let events = events_of(|| {
            let deferral = begin(false);
            flush_file(&file, "x").expect("queued");
            drop(deferral);
            flush_file(&file, "y").expect("made now");
        });
        assert_eq!(
            events,
            vec![
                String::from("sync-queued:x"),
                String::from("sync-waited:x"),
                String::from("sync-waited:y")
            ]
        );
        remove(root.as_path());
    });
}

/// Outside a landing a flush is made where it is asked for,
/// as recovery needs it.
#[test]
fn a_flush_outside_a_landing_is_made_now() {
    let (root, file) = record("durable-outside");
    let events = events_of(|| {
        flush_file(&file, "z").expect("made now");
    });
    assert_eq!(events, vec![String::from("sync-waited:z")]);
    remove(root.as_path());
}

/// The index is flushed only when the landing was told it is hardened.
#[test]
fn the_index_is_flushed_only_when_it_is_hardened() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let (root, file) = record("durable-index");
        let events = events_of(|| {
            let deferral = begin(false);
            flush_index(&file, "index").expect("skipped");
            deferral.settle(true);
            let hardened = begin(true);
            flush_index(&file, "index").expect("made now");
            hardened.settle(true);
        });
        assert_eq!(events, vec![String::from("sync-waited:index")]);
        remove(root.as_path());
    });
}

/// What:
///  A control that reads the landing's answer to "is the index flushed before it is installed?"
/// after the landing began without `core.fsync` naming the index.
///  `begin(false)` starts a landing and returns a `Deferral` (a handle that must be settled);
/// `index_is_hardened()` reads the answer.
/// Why:
///  The answer must follow what the landing was told,
/// so a landing begun with `false` reports `false`;
/// a function that always said `true` would have the index flushed where native Git does not flush it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landing = begin(false);
/// assert(indexIsHardened() === false);
/// landing.settle(true);
/// ```
#[test]
fn a_landing_begun_without_the_index_named_reports_it_unhardened() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        // `let deferral = begin(false);` starts the landing on this thread; `false` says `core.fsync` did not name the index.
        let deferral = begin(false);
        // The answer while the landing runs is the one it was told.
        assert!(
            !index_is_hardened(),
            "core.fsync did not name the index, so it is not flushed"
        );
        // `settle(true)` ends the landing as one that published a commit; nothing was queued, so nothing is handed over.
        deferral.settle(true);
    });
}

/// What:
///  A control that reads the same answer after the landing began with `core.fsync` naming the index,
/// again after it settled,
/// and again after a landing that was dropped.
/// Why:
///  A landing told `true` reports `true` (a function that always said `false` would leave the hardened index unflushed),
/// and the thread's answer returns to its default of `true` when a landing ends,
/// however it ends,
/// so the next landing starts from the default and not from the last landing's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landing = begin(true);
/// assert(indexIsHardened() === true);
/// landing.settle(true);
/// assert(indexIsHardened() === true);
/// const unhardened = begin(false);
/// unhardened.settle(false);
/// assert(indexIsHardened() === true); // the default is back
/// ```
#[test]
fn a_landing_begun_with_the_index_named_reports_it_hardened_and_the_default_returns_when_it_ends() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        // `begin(true)` says `core.fsync` named the index.
        let hardened = begin(true);
        assert!(
            index_is_hardened(),
            "core.fsync named the index, so it is flushed"
        );
        hardened.settle(true);
        assert!(
            index_is_hardened(),
            "no landing runs, so the default (flushed) holds"
        );
        // A landing begun with `false` changes the answer; ending it, here by dropping it unsettled, restores the default.
        let unhardened = begin(false);
        assert!(
            !index_is_hardened(),
            "the landing was told the index is not named"
        );
        // `drop(x)` ends `x` early, as a panic in the landing would; the deferral's `Drop` forces its queue and ends it.
        drop(unhardened);
        assert!(
            index_is_hardened(),
            "a dropped landing leaves the default behind"
        );
    });
}

/// The variable that names the directory the helper below works in;
/// a test run without it does nothing.
const HELPER_DIRECTORY: &str = "CLI_GIT_DURABLE_HELPER_DIRECTORY";

/// Says whether one thread can start in this process.
/// A test run without the variable does nothing.
#[test]
fn thread_probe() {
    if std::env::var_os(HELPER_DIRECTORY).is_none() {
        return;
    }
    let started: bool = std::thread::Builder::new().spawn(|| {}).is_ok();
    println!(
        "{}",
        if started {
            "thread-started"
        } else {
            "thread-refused"
        }
    );
}

/// Makes the syncs of a landing,
/// both ways (`force` as a landing that publishes nothing does,
/// `sync_batch` as the background thread does),
/// in a process of its own that the control below gives no thread to start.
/// A test run without the variable does nothing.
#[test]
fn durable_helper() {
    let Some(named) = std::env::var_os(HELPER_DIRECTORY) else {
        return;
    };
    let directory: std::path::PathBuf = std::path::PathBuf::from(named);
    let pending = |what: &'static str| -> Vec<Pending> {
        return (0..3)
            .map(|_| {
                return Pending {
                    handle: File::open(directory.join("record")).expect("open"),
                    what,
                };
            })
            .collect();
    };
    let before: u64 = BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst);
    force(pending("forced"));
    sync_batch(pending("background"));
    let made: u64 = BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst) - before;
    std::fs::write(directory.join("done"), made.to_string()).expect("the helper says it finished");
}

/// A landing whose syncs cannot start a thread makes them on its own thread and does not panic (shipped since 0.5.28:
/// `Scope::spawn` panics when the system refuses the thread,
/// and the panic on the service's thread took the service down,
/// so the commit could not land:
/// `a_memory_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`,
/// gate of 2026-11-04).
/// The helper runs with a process limit of one,
/// under which every start of a thread is refused.
/// The control skips where the user may exceed the limit.
#[test]
fn a_landing_whose_syncs_cannot_start_a_thread_makes_them_where_it_is_and_does_not_panic() {
    let apply_limit = || -> std::io::Result<()> {
        let mut found = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `getrlimit` and `setrlimit` are async-signal-safe and read and write only this local value.
        unsafe {
            if libc::getrlimit(libc::RLIMIT_NPROC, &mut found) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let lowered = libc::rlimit {
                rlim_cur: 1,
                rlim_max: found.rlim_max,
            };
            if libc::setrlimit(libc::RLIMIT_NPROC, &lowered) != 0 {
                return Err(std::io::Error::last_os_error());
            }
        }
        return Ok(());
    };
    // The probe is a process of the same program that tries to start one thread under the limit and says what happened.
    let environment: [(&str, &std::ffi::OsStr); 1] =
        [(HELPER_DIRECTORY, std::ffi::OsStr::new("probe"))];
    let probe: std::process::Output = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::finished(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "waiting_your_turn_to_change_git_files::deciding_whether_a_commit_waits_for_the_disk::service_durable::tests::thread_probe",
            environment: environment.as_slice(),
            standard_error: std::process::Stdio::null(),
            before_the_exec: Some(Box::new(move || {
                return apply_limit();
            })),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    )
    .expect("the probe ends within the deadline");
    if String::from_utf8_lossy(probe.stdout.as_slice()).contains("thread-started") {
        eprintln!("skipped: this user may exceed RLIMIT_NPROC, so no start was refused");
        return;
    }
    let (root, _file) = record("durable-no-thread");
    let helper_environment: [(&str, &std::ffi::OsStr); 1] = [(HELPER_DIRECTORY, root.as_os_str())];
    // The helper's pass is this control's assertion: it fails when a sync panics or cannot start its thread.
    let output: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "waiting_your_turn_to_change_git_files::deciding_whether_a_commit_waits_for_the_disk::service_durable::tests::durable_helper",
            environment: helper_environment.as_slice(),
            before_the_exec: Some(Box::new(move || {
                return apply_limit();
            })),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        });
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the helper panicked or failed: {said}"
    );
    assert!(!said.contains("failed to spawn thread"), "{said}");
    assert_eq!(
        std::fs::read_to_string(root.join("done"))
            .expect("the helper finished")
            .trim(),
        "3",
        "the background batch was made here, handle by handle: {said}"
    );
    remove(root.as_path());
}

/// The names of the threads this process has,
/// read from `/proc`.
fn thread_names_of_this_process() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for task in std::fs::read_dir("/proc/self/task")
        .expect("the tasks of this process")
        .flatten()
    {
        if let Ok(name) = std::fs::read_to_string(task.path().join("comm")) {
            names.push(name.trim_end().to_string());
        }
    }
    return names;
}

/// The syncs a publishing landing queued are made by a job of the runtime's blocking pool,
/// not by a thread the module started for them.
#[test]
fn the_background_syncs_are_made_without_a_thread_of_their_own() {
    let (root, file) = record("durable-no-own-thread");
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let before = BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst);
        let deferral = begin(false);
        flush_file(&file, "x").expect("queued");
        deferral.settle(true);
        drain();
        assert!(
            BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst) > before,
            "the queued sync was made"
        );
    });
    let own: Vec<String> = thread_names_of_this_process()
        .into_iter()
        .filter(|name| return name == "cli-git-durable")
        .collect();
    assert!(
        own.is_empty(),
        "the background syncs started a thread of their own: {own:?}"
    );
    remove(root.as_path());
}

/// What:
///  The flush the index lock marker asks for is queued in the background task and never made on the caller's thread,
///  even outside a landing,
///  and the background task makes it.
/// Why:
///  The marker names the process that holds the lock and nothing else,
///  and its flush sat on every commit's waiting path
///  (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`).
/// A marker a power cut leaves empty or torn names no holder,
/// and the step that runs before a landing removes exactly that file at once
///  (`service_index_unheld_removal.rs`),
///  so the command after such a cut proceeds without waiting out any age.
#[test]
fn the_lock_markers_flush_is_queued_and_the_background_task_makes_it() {
    let (root, file) = record("durable-lock-marker");
    let before = BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst);
    let events = events_of(|| {
        crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::sync_file(&file).expect("queued");
    });
    assert_eq!(
        events,
        vec![String::from("sync-queued:lock-marker")],
        "the flush is queued and none is waited for"
    );
    drain();
    assert!(
        BACKGROUND_SYNCED.load(std::sync::atomic::Ordering::SeqCst) > before,
        "the background thread flushed the marker"
    );
    remove(root.as_path());
}

/// What:
///  A flush no background task takes is left to the operating system's write-back and never made on the caller's thread.
/// Why:
///  The marker names the process that holds the lock and nothing else,
/// so a power cut that loses it loses a name no one needs,
/// and the step before a landing removes exactly that file at once (`service_index_unheld_removal.rs`);
/// a flush made where it was asked for puts a device's whole wait on the commit's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const events = listen(() => deferFileTo((batch) => batch)); assert(events === ['sync-queued:lock-marker']);
/// ```
#[test]
fn a_flush_no_background_task_takes_is_never_made_on_the_callers_thread() {
    let (root, file) = record("durable-lock-marker-refused");
    let events = events_of(|| {
        defer_file_with(
            &|batch: Vec<Pending>| {
                return Some(batch);
            },
            &file,
            "lock-marker",
        )
        .expect("queued, or left to the write-back");
    });
    assert_eq!(
        events,
        vec![String::from("sync-queued:lock-marker")],
        "no flush is waited for when no task takes it"
    );
    remove(root.as_path());
}

/// What:
///  A landing that published a commit and whose queue no background task takes waits for no flush either.
/// Why:
///  The owner's decision for the landing's records is "Force at leaving,
/// else background":
/// the person waits for no forced write,
///  and a machine crash loses that attempt as it does with native Git.
/// A queue made on the landing's thread instead would put the whole device's wait back on the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// inLanding(() => { const d = begin(false); flushFile(f, 'x'); d.settleWith(true, (batch) => batch); }); assert(events === ['sync-queued:x']);
/// ```
#[test]
fn a_published_landing_whose_queue_no_task_takes_waits_for_nothing() {
    crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing(|| {
        let (root, file) = record("durable-published-refused");
        let events = events_of(|| {
            let deferral = begin(false);
            flush_file(&file, "x").expect("queued");
            deferral.settle_with(true, &|batch: Vec<Pending>| {
                return Some(batch);
            });
        });
        assert_eq!(
            events,
            vec![String::from("sync-queued:x")],
            "the commit's thread waits for no flush"
        );
        remove(root.as_path());
    });
}

/// A background sync queue that cannot keep up hands further records back instead of holding a descriptor per record.
/// Why:
///  Each queued record holds a duplicate of a file's descriptor,
/// so an unbounded queue held by a slow background task fills the service's descriptor table;
/// the landing then fails a single `open` or `pipe` and answers `unavailable`.
///  The hold here is a stand-in for a slow disk:
/// the task stops before syncing its first batch while records are handed.
#[test]
fn a_full_background_sync_queue_hands_records_back() {
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::{
        HoldAwaitingOnAnyThread,
        hold_awaiting_on_any_thread,
    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread as queue;
    let small: usize = 8;
    assert_eq!(
        queue::queue_record_limit_from_soft(64),
        small,
        "the queue takes one eighth of the soft limit of open files"
    );
    // What: the limit the queue uses is read from this process's own soft open-file limit.
    // Why:  the bound is the system's number, not one typed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(syncQueueRecordLimit()).toBe(floor(process.getrlimit('nofile').soft / 8));
    // ```
    let mut found: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes only the one `rlimit` this function owns.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut found) };
    assert_eq!(read, 0, "getrlimit: {}", std::io::Error::last_os_error());
    assert_eq!(
        queue::sync_queue_record_limit(),
        queue::queue_record_limit_from_soft(found.rlim_cur),
        "the queue's bound is one eighth of this process's soft limit of open files"
    );
    assert!(
        queue::queue_takes_the_batch(0, small + 1, small),
        "a batch larger than the bound still goes to a task on an empty queue"
    );
    assert!(
        !queue::queue_takes_the_batch(small, 1, small),
        "a queue holding its whole share hands another record back"
    );
    let (reached, reached_wait) = tokio::sync::oneshot::channel::<()>();
    let (let_go, held) = tokio::sync::oneshot::channel::<()>();
    hold_awaiting_on_any_thread(HoldAwaitingOnAnyThread {
        point: String::from(queue::BEFORE_A_BATCHES_SYNCS_FULL),
        reached,
        let_go: held,
    });
    let (root, file) = record("durable-queue-full");
    let mut rejected: bool = false;
    for _ in 0..small + 8 {
        let handle: File = file.try_clone().expect("a descriptor");
        if queue::hand_within_limit(
            vec![Pending {
                handle,
                what: "x",
            }],
            small,
        )
        .is_some()
        {
            rejected = true;
            break;
        }
    }
    let _reached = reached_wait.blocking_recv();
    assert!(
        rejected,
        "a full queue handed a record back instead of holding another descriptor"
    );
    let _let_go = let_go.send(());
    drain();
    let mut one_batch: Vec<Pending> = Vec::new();
    for _ in 0..=small {
        one_batch.push(Pending {
            handle: file.try_clone().expect("a descriptor"),
            what: "x",
        });
    }
    assert!(
        queue::hand_within_limit(one_batch, small).is_none(),
        "a batch larger than the bound still goes to a task on an empty queue"
    );
    drain();
    let handle: File = file.try_clone().expect("a descriptor");
    assert!(
        queue::hand_within_limit(
            vec![Pending {
                handle,
                what: "x",
            }],
            small,
        )
        .is_none(),
        "a drained queue takes records again"
    );
    drain();
    remove(root.as_path());
}
