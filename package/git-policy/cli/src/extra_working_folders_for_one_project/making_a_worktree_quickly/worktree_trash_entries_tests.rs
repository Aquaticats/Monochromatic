//! The entries of a trash removed side by side:
//! the removals overlap,
//! the reasons come in entry order,
//! an entry that stays does not stop the others,
//! and the host budget bounds the overlap.

use super::*;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::{
    ONE_PLACE,
    PATIENCE,
    Rendezvous,
    finished_within_at,
    hold_the_only_place,
    room_for,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// How many entries the trash of these controls holds.
const ENTRIES: usize = 4;

/// The two places an ordinary service's blocking pool has:
/// the owner's "never below two",
/// so the pool is a pool and not one thread,
/// and a trash that took every place of it is what the waiting path must survive.
const TWO_PLACES: usize = 2;

/// The one place a trash's removals leave free:
/// the place the round keeps for the steps that answer a client
/// (`places_a_round_may_take`),
/// and the place the process keeps out of slow work
/// (`SLOW_WORK_RESERVE`),
/// which are the same place of the same budget,
/// so a control that wants `n` removals in flight gives one on top of `n`.
const ONE_PLACE_FOR_A_CLIENT: usize = 1;

/// The room `n` removals in flight need on top of `n`:
/// whichever of the two reserves above is the larger,
/// because both are taken out of the one budget the removals share.
fn a_place_over(n: usize) -> usize {
    return n.saturating_add(
        ONE_PLACE_FOR_A_CLIENT
            .max(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::SLOW_WORK_RESERVE),
    );
}

/// A host large enough that neither the CPUs nor the memory bound a removal of `ENTRIES` entries.
const LARGE_HOST: HostResources = HostResources {
    parallelism: ENTRIES * 8,
    memory_available: None,
};

/// A trash directory `dir` holding `ENTRIES` entries with a file each,
/// and the manifest that records them.
fn trash_with_entries(name: &str) -> (PathBuf, Arc<File>, Arc<TrashManifest>) {
    let root: PathBuf = fixture(name);
    let trash_path: PathBuf = root.join("trash");
    for index in 0..ENTRIES {
        std::fs::create_dir_all(trash_path.join(entry_name(index)).join("deep")).expect("entry");
        std::fs::write(
            trash_path.join(entry_name(index)).join("deep/file"),
            b"left out",
        )
        .expect("file");
    }
    let held: File = open_root(trash_path.as_path()).expect("trash");
    let entries: Vec<_> = (0..ENTRIES)
        .map(|index: usize| {
            return identity_at(&held, std::ffi::OsStr::new(entry_name(index).as_str()))
                .expect("identity");
        })
        .collect();
    let trash = identity_at(
        &open_root(root.as_path()).expect("root"),
        std::ffi::OsStr::new("trash"),
    )
    .expect("trash identity");
    return (
        root,
        Arc::new(held),
        Arc::new(TrashManifest {
            name: "a".repeat(40),
            trash,
            entries,
            kept: false,
            copied_git: None,
            inherited: 0,
            written_indices: Box::default(),
        }),
    );
}

/// The removal of the entries of one trash on `host` with `remove`,
/// as the call site states it.
fn request<'a>(
    root: &Path,
    held: &'a Arc<File>,
    manifest: &'a Arc<TrashManifest>,
    host: &HostResources,
    remove: &'a Arc<RemoveOne>,
) -> EntryRemoval {
    return EntryRemoval {
        inside: root.join("trash"),
        trash: Arc::clone(held),
        manifest: Arc::clone(manifest),
        host: *host,
        remove: Arc::clone(remove),
    };
}

/// Remove the entries with `remove` on `host` and return the reasons.
fn remove_with(
    held: &Arc<File>,
    root: &Path,
    manifest: &Arc<TrashManifest>,
    host: &HostResources,
    remove: &Arc<RemoveOne>,
) -> Vec<String> {
    return remove_entries(&request(root, held, manifest, host, remove));
}

/// The removals of all the entries start before any has finished:
/// a point that needs all of them at once is passed only by parallel work.
#[test]
fn the_entries_are_removed_side_by_side() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_entries_are_removed_side_by_side",
        || {
            // The removals never take every place of the pool, so the control gives them the one they leave free on top: the
            //  place the round keeps for a client, which is the place the process keeps out of slow work as well.
            let _room: usize = room_for(
                "the_entries_are_removed_side_by_side",
                a_place_over(ENTRIES),
            );
            let (root, held, manifest) = trash_with_entries("trash-entries-overlap");
            let point: Arc<Rendezvous> = Arc::new(Rendezvous::new(ENTRIES));
            let met: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let (at_the_point, met_it) = (Arc::clone(&point), Arc::clone(&met));
            let one_removal: Arc<RemoveOne> = Arc::new(
                move |label: &Path, parent: &File, name: &std::ffi::OsStr, expected| {
                    if at_the_point.arrive() {
                        met_it.fetch_add(1, Ordering::SeqCst);
                    }
                    return remove_tree_beneath(label, parent, name, expected);
                },
            );
            let left = remove_with(&held, root.as_path(), &manifest, &LARGE_HOST, &one_removal);
            assert!(left.is_empty(), "{left:?}");
            assert_eq!(met.load(Ordering::SeqCst), ENTRIES);
            for index in 0..ENTRIES {
                assert!(
                    !root.join("trash").join(entry_name(index)).exists(),
                    "d{index} is gone"
                );
            }
            remove(root.as_path());
        },
    );
}

/// Entries that stay give their reasons in entry order,
/// whichever finishes first,
/// and the others are removed.
#[test]
fn the_reasons_of_entries_that_stay_come_in_entry_order_and_the_others_go() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_reasons_of_entries_that_stay_come_in_entry_order_and_the_others_go",
        || {
            let _room: usize = room_for(
                "the_reasons_of_entries_that_stay_come_in_entry_order_and_the_others_go",
                ENTRIES,
            );
            let (root, held, manifest) = trash_with_entries("trash-entries-reasons");
            let later_done: Arc<Rendezvous> =
                Arc::new(Rendezvous::impatient(ENTRIES - 1, PATIENCE));
            let others = Arc::clone(&later_done);
            let one_removal: Arc<RemoveOne> = Arc::new(
                move |label: &Path, parent: &File, name: &std::ffi::OsStr, expected| {
                    let own: bool = name == std::ffi::OsStr::new(entry_name(0).as_str());
                    if own {
                        assert!(
                            others.wait_for_target(),
                            "the other entries were handled while the first waited"
                        );
                        return Err(String::from("d0 stays"));
                    }
                    let outcome = remove_tree_beneath(label, parent, name, expected);
                    others.arrive_without_waiting();
                    return if name == std::ffi::OsStr::new(entry_name(1).as_str()) {
                        Err(String::from("d1 stays"))
                    } else {
                        outcome
                    };
                },
            );
            let left = remove_with(&held, root.as_path(), &manifest, &LARGE_HOST, &one_removal);
            assert_eq!(
                left,
                vec![String::from("d0 stays"), String::from("d1 stays")]
            );
            assert!(
                root.join("trash").join(entry_name(0)).exists(),
                "the entry that stays is untouched"
            );
            for index in 2..ENTRIES {
                assert!(
                    !root.join("trash").join(entry_name(index)).exists(),
                    "d{index} is gone"
                );
            }
            remove(root.as_path());
        },
    );
}

/// The host's budget bounds the overlap.
#[test]
fn the_budget_of_the_host_bounds_the_overlap() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_budget_of_the_host_bounds_the_overlap",
        || {
            let (root, held, manifest) = trash_with_entries("trash-entries-budget");
            let host: HostResources = HostResources {
                parallelism: 3,
                memory_available: None,
            };
            let allowed: usize = worker_budget(&BudgetRequest {
                items: ENTRIES,
                per_item_memory: ENTRY_MEMORY,
                ceiling: None,
                cap: None,
                host: &host,
            });
            assert!(
                allowed > 1 && allowed < ENTRIES,
                "the control needs a bound between one and the entries: {allowed}"
            );
            // The removals reach that bound only when the process itself allows as many at once, and they never take every place of
            //  the pool, so the control gives them the one they leave free on top: the place the round keeps for a client, which
            //  is the place the process keeps out of slow work as well.
            let _room: usize = room_for(
                "the_budget_of_the_host_bounds_the_overlap",
                a_place_over(allowed),
            );
            let running: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let busiest: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            // The patience bounds only how long a run that never reaches the bound waits before it fails.
            let point: Arc<Rendezvous> = Arc::new(Rendezvous::impatient(allowed, PATIENCE));
            let (live, most, at_the_point) = (
                Arc::clone(&running),
                Arc::clone(&busiest),
                Arc::clone(&point),
            );
            let one_removal: Arc<RemoveOne> = Arc::new(
                move |label: &Path, parent: &File, name: &std::ffi::OsStr, expected| {
                    let now: usize = live.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    at_the_point.arrive_at_the_bound(allowed);
                    let outcome = remove_tree_beneath(label, parent, name, expected);
                    live.fetch_sub(1, Ordering::SeqCst);
                    return outcome;
                },
            );
            let left = remove_with(&held, root.as_path(), &manifest, &host, &one_removal);
            assert!(left.is_empty(), "{left:?}");
            assert_eq!(busiest.load(Ordering::SeqCst), allowed);
            remove(root.as_path());
        },
    );
}

/// What:
///  The removal of every entry runs inside the process's runtime,
/// as a job of its blocking pool,
/// and not on a thread of its own.
/// Why:
///   This is the whole of the conversion:
/// the removal used to run on scoped threads,
/// where the process's runtime is not entered at all,
///  and the runtime is what the owner asked every wait to sit on.
#[test]
fn the_removals_run_on_the_processs_runtime() {
    let (root, held, manifest) = trash_with_entries("trash-entries-on-the-runtime");
    // The tiniest answer that says "the removal ran inside the process's runtime".
    let probe: Arc<std::sync::Mutex<Vec<bool>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let inside = Arc::clone(&probe);
    let one_removal: Arc<RemoveOne> = Arc::new(
        move |label: &Path, parent: &File, name: &std::ffi::OsStr, expected| {
            inside
                .lock()
                .expect("lock")
                .push(tokio::runtime::Handle::try_current().is_ok());
            return remove_tree_beneath(label, parent, name, expected);
        },
    );
    let left = remove_with(&held, root.as_path(), &manifest, &LARGE_HOST, &one_removal);
    assert!(left.is_empty(), "{left:?}");
    let seen: Vec<bool> = probe.lock().expect("lock").clone();
    assert_eq!(
        seen,
        vec![true; ENTRIES],
        "a removal ran outside the process's runtime"
    );
    remove(root.as_path());
}

/// A removal waits for the one place the process's blocking pool has:
/// only a job of the pool takes one,
/// and work that ran on a worker of the runtime instead would start at once.
/// The bound is made once for the whole process and is never resized
/// (`foundation/blocking_jobs_within_the_budget.rs`),
/// and so is the count of jobs waiting for a place,
/// so this body runs in a child of its own:
/// in a threaded run another control has already made the bound with the places the CPUs allow,
/// so the hold leaves a removal a place to start in (issue 6534).
#[test]
fn the_removals_take_places_of_the_processs_bound_on_blocking_jobs() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_removals_take_places_of_the_processs_bound_on_blocking_jobs",
        || {
            let (root, held, manifest) = trash_with_entries("trash-entries-a-place-of-the-bound");
            let (given_back, finished) = hold_the_only_place();
            // The hold reaches a bound only this process has yet to make, so the child is the process whose place it is.
            let allowed: usize =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs();
            assert_eq!(
                allowed, ONE_PLACE,
                "this process's bound on blocking jobs has {allowed} places, and the control holds one of them, so a removal takes another and starts at once: the body needs a process of its own, whose bound is the one place it holds"
            );
            let started_after: Arc<std::sync::Mutex<Vec<bool>>> =
                Arc::new(std::sync::Mutex::new(Vec::new()));
            let (began, given) = (Arc::clone(&started_after), Arc::clone(&given_back));
            let one_removal: Arc<RemoveOne> = Arc::new(
                move |label: &Path, parent: &File, name: &std::ffi::OsStr, expected| {
                    began
                        .lock()
                        .expect("lock")
                        .push(given.load(Ordering::SeqCst));
                    return remove_tree_beneath(label, parent, name, expected);
                },
            );
            let left = remove_with(&held, root.as_path(), &manifest, &LARGE_HOST, &one_removal);
            assert!(left.is_empty(), "{left:?}");
            let seen: Vec<bool> = started_after.lock().expect("lock").clone();
            assert_eq!(
                seen,
                vec![true; ENTRIES],
                "a removal started while another job held the only place of the process's bound, so it did not take one"
            );
            // The holder gives its place back when a job of this work asks for one, so this is the proof that the work
            //  reached the process's bound instead of starting at once.
            assert!(
                finished
                    .recv_timeout(PATIENCE)
                    .expect("the job that holds the place never returned"),
                "no job of the work under test asked for a place of the process's bound, so it did not take one"
            );
            remove(root.as_path());
        },
    );
}

/// The estimate covers the measured peak of removing a flat directory of a million names.
#[test]
fn the_entry_estimate_covers_the_measured_peak() {
    const {
        assert!(
            ENTRY_MEMORY >= MEASURED_MILLION_NAME_PEAK,
            "the entry estimate must cover the measured peak"
        )
    };
}

/// The estimate is the measurement rounded up to a power of two and not more.
#[test]
fn the_entry_estimate_is_the_measurement_rounded_up_to_a_power_of_two() {
    assert_eq!(ENTRY_MEMORY, MEASURED_MILLION_NAME_PEAK.next_power_of_two());
}

/// A gate that the removals of a control wait at until the control opens it,
/// so "while the trash is being removed" is a state and not a duration.
struct Gate {
    /// Whether the control has let the removals go.
    open: std::sync::Mutex<bool>,
    /// Woken when it opens.
    changed: std::sync::Condvar,
}

impl Gate {
    /// A closed gate.
    fn closed() -> Gate {
        return Gate {
            open: std::sync::Mutex::new(false),
            changed: std::sync::Condvar::new(),
        };
    }

    /// Wait until the control opens the gate,
    /// but no longer than `patience`.
    fn wait(
        &self,
        patience: std::time::Duration,
    ) {
        let mut open = self.open.lock().expect("the gate");
        while !*open {
            // What: `wait_timeout` is the standard library's `wait` with a bound on the sleep, and it answers the guard
            //  it took back beside whether the bound ran out.
            // Why:  a gate nobody opens would hold this control for ever, and the patience turns that into a failure
            //  that names the gate instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [held, waited] = condvar.waitTimeout(open, patience); if (waited.timedOut) throw new Error(...);
            // ```
            let (held, waited) = self.changed.wait_timeout(open, patience).expect("the gate");
            assert!(
                !waited.timed_out(),
                "the gate was never opened within {} s",
                patience.as_secs()
            );
            open = held;
        }
    }

    /// Let every removal through.
    fn open(&self) {
        *self.open.lock().expect("the gate") = true;
        self.changed.notify_all();
    }
}

/// What:
///  One place of the process's blocking pool stays free while a trash's entries are being removed,
/// so the steps that answer a client run beside the round.
/// Why:
///   The entries are removed side by side,
/// one job of the blocking pool each,
/// and the steps that answer a client run on that same pool:
/// the check of whose commit a request is,
/// a withdrawal's decision,
/// and the note of a beat.
/// A round that took every place left them no thread,
/// and the measurement of 2026-11-10 shows what a client did then:
/// 27 to 32 s of silence and the same commit
///  sent six times (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// The control therefore holds the removals at a gate and asks for a place with a plain blocking job,
/// which is the shape of those steps (`run_blocking_job`,
/// not a place of the round's own bound).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = new Gate(); startTheRemovals(gate); expect(await finished(within(SERIAL_PATIENCE), () => runBlockingJob(() => 0))).toBeDefined(); gate.open();
/// ```
#[test]
fn a_trash_removal_leaves_one_place_for_a_step_that_answers_a_client() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_trash_removal_leaves_one_place_for_a_step_that_answers_a_client",
        || {
            let _room: usize = room_for(
                "a_trash_removal_leaves_one_place_for_a_step_that_answers_a_client",
                TWO_PLACES,
            );
            let (root, held, manifest) = trash_with_entries("trash-entries-a-place-for-a-client");
            let gate: Arc<Gate> = Arc::new(Gate::closed());
            let entered: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let (gate_for_the_removal, entered_by_the_removal) =
                (Arc::clone(&gate), Arc::clone(&entered));
            let one_removal: Arc<RemoveOne> = Arc::new(
                move |_label: &Path, _parent: &File, _name: &std::ffi::OsStr, _expected| {
                    entered_by_the_removal.fetch_add(1, Ordering::SeqCst);
                    // What: the removal waits at the gate for no longer than `PATIENCE`, which this line hands it.
                    // Why:  a control that never opens the gate must fail with that wait's own name instead of holding
                    //  the suite.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // gate.wait(PATIENCE);
                    // ```
                    gate_for_the_removal.wait(PATIENCE);
                    return Ok(crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::Removal::Removed);
                },
            );
            let removal = request(root.as_path(), &held, &manifest, &LARGE_HOST, &one_removal);
            let removing = std::thread::spawn(move || {
                return remove_entries(&removal);
            });
            // A removal has started, so the round holds the places it is allowed to take.
            assert!(
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until(&|| {
                    return entered.load(Ordering::SeqCst) > 0;
                }),
                "no removal of the trash started"
            );
            // The client's own step asks for a place with a plain blocking job, which takes no place of the round's bound.
            let asked = finished_within_at(PATIENCE, || {
                return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job(|| {
                        return 0;
                    }),
                );
            });
            gate.open();
            let left: Vec<String> = removing
                .join()
                .expect("the removal ends when the gate opens");
            assert!(
                asked.is_some(),
                "no place of the blocking pool was free for a step that answers a client while the trash was being removed, so that step waits for the whole round"
            );
            assert!(
                matches!(asked.expect("the step ran"), Ok(Ok(_ran))),
                "the step that answers a client ran"
            );
            assert!(left.is_empty(), "{left:?}");
            remove(root.as_path());
        },
    );
}
