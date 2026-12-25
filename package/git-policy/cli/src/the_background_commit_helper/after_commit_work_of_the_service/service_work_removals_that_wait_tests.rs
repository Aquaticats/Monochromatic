//! What:
//!  Controls for a removal this service may not judge,
//!  through the service's own drain:
//!  its record stays queued with its tries untouched,
//!  the rest of the queue runs,
//!  the person is told once,
//!  and a service that can see removes the worktree later.
//! Why:
//!  A record counted as tried was given up after three rounds without a word,
//!  and nothing took it again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const round of [1, 2, 3, 4]) await drain(queue, handlersOfAContainer);
//! expect(stateOf(sweep)).toBe('pending');
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::an_empty_process_table;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::registered_before;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_waiting_removal_notices::waiting_removal_notices;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    LandedCandidate,
    LandedSweepRecord,
    record_sweep,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::{
    MAX_TRIES,
    SERVICE_KINDS,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::Renewal;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::RUNNING_LANDED_SWEEPS;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_worktree_upkeep::landed_sweep_awaiting_within;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::{
    handle_landed_sweep,
    requeue_landed_sweeps_at_start,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    git_context,
    git_text,
    shown_notices,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::{
    CLAIM_LEASE,
    ClaimTime,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
use std::time::{
    Duration,
    Instant,
};

/// One removal run off the runtime's thread,
/// as the service runs it:
/// its Git is refused there.
fn on_a_thread_of_its_own(removal: impl FnOnce() -> Verdict + Send) -> Verdict {
    return std::thread::scope(|scope| {
        return scope.spawn(removal).join().expect("the removal answers");
    });
}

/// The removals of a service whose process table is the one named.
struct RemovalsReadingATable {
    /// The table both removing handlers ask.
    table: PathBuf,
}

impl WorkHandlers for RemovalsReadingATable {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn subvolume_delete(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        return on_a_thread_of_its_own(|| {
            return delete_subvolume_of_with(Some(&git_context()), item, self.table.as_path());
        });
    }

    fn landed_sweep(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        return on_a_thread_of_its_own(|| {
            return handle_landed_sweep(Some(&git_context()), item, self.table.as_path());
        });
    }
}

/// A merged branch's worktree,
/// with the sweep the merge queued.
struct Merged {
    /// The fixture's root.
    root: PathBuf,
    /// The common Git directory the queue is under.
    common: PathBuf,
    /// The linked worktree of the landed branch.
    worktree: PathBuf,
    /// The queued sweep.
    sweep: WorkItem,
}

/// What:
///  A repository whose branch `feature` was merged,
///  with its worktree still standing and the sweep queued.
/// Why:
///  Every control starts from the state a merge leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = aMergedWorktree(name);
/// ```
fn a_merged_worktree(name: &str) -> Merged {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(main.join("base.txt"), b"base\n").expect("a file");
    git(main.as_path(), &["add", "base.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=base", "--", "base.txt"],
    );
    let worktree: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.display().to_string().as_str(),
        ],
    );
    std::fs::write(worktree.join("new.txt"), b"new\n").expect("a file");
    git(worktree.as_path(), &["add", "new.txt"]);
    git(
        worktree.as_path(),
        &["commit", "--quiet", "--message=feature", "--", "new.txt"],
    );
    let common: PathBuf = main.join(".git");
    record(common.as_path(), worktree.as_path()).expect("the record of the add");
    let before = registered_before(common.as_path()).expect("the registrations");
    let old_head: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(main.as_path(), &["rev-parse", "HEAD"]);
    git(
        main.as_path(),
        &["merge", "--quiet", "--no-ff", "--message=land", "feature"],
    );
    let new_head: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(main.as_path(), &["rev-parse", "HEAD"]);
    let tip: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(worktree.as_path(), &["rev-parse", "HEAD"]);
    let sweep: WorkItem = record_sweep(
        common.as_path(),
        &LandedSweepRecord {
            landed_branch: String::from("main"),
            before: old_head,
            after: new_head,
            source_root: Some(main.clone()),
            candidates: vec![LandedCandidate {
                reference: String::from("refs/heads/feature"),
                tip,
            }],
            registered_before: before.admins(),
        },
    )
    .expect("the queued sweep");
    return Merged {
        root,
        common,
        worktree,
        sweep,
    };
}

/// One round of the service's own drain over the queue,
/// with the pause it asks for.
fn one_round(
    common: &Path,
    handlers: &RemovalsReadingATable,
) -> Option<std::time::Duration> {
    return one_round_with_lease(common, handlers, CLAIM_LEASE);
}

/// One round of the service's own drain with `lease`.
fn one_round_with_lease<H: WorkHandlers + Sync + ?Sized>(
    common: &Path,
    handlers: &H,
    lease: Duration,
) -> Option<Duration> {
    let mut replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(drain_pending_awaiting(
        common,
        handlers,
        &ClaimTime::read(),
        lease,
        Renewal::Timed,
        &mut replanning,
        SERVICE_KINDS,
        crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
        TheHostOfABatch::TheMachinesOwn,
    ))
    .expect("the round runs");
}

/// The state the record `id` stands in.
fn state_of(
    common: &Path,
    id: &str,
) -> &'static str {
    let work: PathBuf = work_directory(common);
    for state in [PENDING, DONE, FAILED] {
        if state_directory(work.as_path(), state).join(id).is_file() {
            return state;
        }
    }
    return CLAIMED;
}

/// The tries the queued record `id` has used.
fn tries_of(
    common: &Path,
    id: &str,
) -> u32 {
    let path: PathBuf = state_directory(work_directory(common).as_path(), PENDING).join(id);
    let text: String = std::fs::read_to_string(path).expect("the queued record");
    return WorkItem::decode(text.as_str()).expect("a record").tries;
}

/// A table of a service in a user namespace other than the machine's first one,
/// holding no program.
fn a_table_of_a_container(root: &Path) -> PathBuf {
    let table: PathBuf = root.join("container-proc");
    std::fs::create_dir_all(table.join("self").join("ns")).expect("the namespace folder");
    std::os::unix::fs::symlink(
        "user:[4026532392]",
        table.join("self").join("ns").join("user"),
    )
    .expect("the link of another namespace");
    return table;
}

#[test]
fn a_service_in_a_container_leaves_a_sweep_queued_untried_and_tells_once() {
    let merged: Merged = a_merged_worktree("waits-sweep-in-a-container");
    let id: String = merged.sweep.id();
    // A record of another kind behind it in the queue: a subvolume delete whose folder is gone already.
    let parent: PathBuf = merged.root.join("parent");
    std::fs::create_dir(parent.as_path()).expect("the folder the subvolume stood in");
    let other: WorkItem = removal_item(merged.common.as_path(), parent.as_path(), 53);
    enqueue(work_directory(merged.common.as_path()).as_path(), &other).expect("the other record");
    let inside: RemovalsReadingATable = RemovalsReadingATable {
        table: a_table_of_a_container(merged.root.as_path()),
    };
    assert_eq!(
        one_round(merged.common.as_path(), &inside),
        None,
        "the service asks for no later look on account of work it cannot do"
    );
    assert_eq!(
        state_of(merged.common.as_path(), other.id().as_str()),
        DONE,
        "nothing waits behind the sweep"
    );
    let told: Vec<String> = shown_notices(waiting_removal_notices(merged.common.as_path()));
    assert_eq!(told.len(), 1, "the person is told: {told:?}");
    assert!(
        told[0].contains("refs/heads/feature")
            && told[0].contains("another user namespace")
            && told[0].contains("git worktree remove"),
        "the words say what waits, why and what to do: {}",
        told[0]
    );
    for _round in 0..=MAX_TRIES {
        assert_eq!(one_round(merged.common.as_path(), &inside), None);
    }
    assert_eq!(
        state_of(merged.common.as_path(), id.as_str()),
        PENDING,
        "the sweep is not forgotten"
    );
    assert_eq!(
        tries_of(merged.common.as_path(), id.as_str()),
        0,
        "no try is used"
    );
    assert!(merged.worktree.exists(), "the worktree stays");
    assert!(
        shown_notices(waiting_removal_notices(merged.common.as_path())).is_empty(),
        "the person is not told again"
    );
    // A service that sees every program takes the sweep, and the removal it hands over.
    let outside: RemovalsReadingATable = RemovalsReadingATable {
        table: an_empty_process_table(merged.root.as_path()),
    };
    one_round(merged.common.as_path(), &outside);
    one_round(merged.common.as_path(), &outside);
    assert!(
        !merged.worktree.exists(),
        "the service that can see removes the worktree"
    );
    assert_eq!(state_of(merged.common.as_path(), id.as_str()), DONE);
    remove(merged.root.as_path());
}

#[test]
fn work_done_elsewhere_takes_the_unshown_notice_away() {
    let merged: Merged = a_merged_worktree("waits-notice-goes-with-the-work");
    let inside: RemovalsReadingATable = RemovalsReadingATable {
        table: a_table_of_a_container(merged.root.as_path()),
    };
    one_round(merged.common.as_path(), &inside);
    let outside: RemovalsReadingATable = RemovalsReadingATable {
        table: an_empty_process_table(merged.root.as_path()),
    };
    one_round(merged.common.as_path(), &outside);
    assert!(
        shown_notices(waiting_removal_notices(merged.common.as_path())).is_empty(),
        "a sweep that ran waits for nothing"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_starting_service_that_cannot_see_takes_no_claimed_sweep_back() {
    let merged: Merged = a_merged_worktree("waits-start-of-a-container-service");
    let work: PathBuf = work_directory(merged.common.as_path());
    let _claimed = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_all_of(
        work.as_path(),
        &[WorkKind::LandedSweep],
    )
    .expect("another service's claim");
    let container: PathBuf = a_table_of_a_container(merged.root.as_path());
    requeue_landed_sweeps_at_start(std::slice::from_ref(&merged.common), container.as_path());
    assert_eq!(
        state_of(merged.common.as_path(), merged.sweep.id().as_str()),
        CLAIMED,
        "the claim of a service that may still be at work stays, with its tries"
    );
    let outside: PathBuf = an_empty_process_table(merged.root.as_path());
    requeue_landed_sweeps_at_start(std::slice::from_ref(&merged.common), outside.as_path());
    assert_eq!(
        state_of(merged.common.as_path(), merged.sweep.id().as_str()),
        PENDING
    );
    remove(merged.root.as_path());
}

#[test]
fn a_sweep_that_loses_the_table_midway_keeps_its_record_and_names_no_worktree_kept() {
    let merged: Merged = a_merged_worktree("waits-sweep-loses-the-table");
    let table: PathBuf = an_empty_process_table(merged.root.as_path());
    let sight = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table(table.as_path());
    std::fs::remove_dir_all(table.as_path()).expect("the table goes after the question");
    let verdict: Verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep_by_sight(
        Some(&git_context()),
        &merged.sweep,
        &sight,
    );
    assert!(
        matches!(verdict, Verdict::LeftForAServiceThatSees(_)),
        "{verdict:?}"
    );
    assert!(merged.worktree.exists(), "the worktree stays");
    let kept: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(merged.common.as_path()),
    );
    assert!(
        kept.is_empty(),
        "a worktree nobody judged is not named kept: {kept:?}"
    );
    remove(merged.root.as_path());
}

/// What:
///  Release the gate that holds a control's slow worktree look when the control ends,
///  a panic included.
/// Why:
///  A thread left blocked on the gate would outlive the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseTheSlowLook { drop() { gate.open(); } }
/// ```
struct ReleaseTheSlowLook(Arc<(Mutex<bool>, Condvar)>);

impl Drop for ReleaseTheSlowLook {
    fn drop(&mut self) {
        let (lock, wake) = &*self.0;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        *released = true;
        wake.notify_all();
    }
}

/// What:
///  A landed sweep whose wait ends at a slow look stops at its next worktree,
///  only one sweep runs for the repository at once,
///  and the next try goes on with the worktrees that are left.
/// Why:
///  The service stopped waiting after 600 s while the thread kept reading,
///  and the next try started beside it at the first worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = await sweepWithin(ceiling, slowFirstLook);
/// expect(first).toBe('retry'); expect(sweepsRunning(common)).toBe(true);
/// releaseFirstLook(); await waitUntil(() => !sweepsRunning(common));
/// expect(await sweepWithin(ceiling, observer)).toBe('done');
/// expect(observer.looks).toEqual(allWorktrees);
/// ```
#[test]
fn a_stopped_sweep_stops_at_its_next_worktree_and_the_next_try_looks_at_the_rest() {
    let root: PathBuf = fixture("waits-sweep-stops-and-resumes");
    let main: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(main.join("base.txt"), b"base\n").expect("a file");
    git(main.as_path(), &["add", "base.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=base", "--", "base.txt"],
    );
    let common: PathBuf = main.join(".git");
    let mut worktrees: Vec<PathBuf> = Vec::new();
    let mut candidates: Vec<LandedCandidate> = Vec::new();
    for index in 0..4 {
        let branch: String = format!("feature-{index}");
        let worktree: PathBuf = root.join(branch.as_str());
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                branch.as_str(),
                worktree.display().to_string().as_str(),
            ],
        );
        let file: String = format!("new-{index}.txt");
        std::fs::write(worktree.join(file.as_str()), b"new\n").expect("a file");
        git(worktree.as_path(), &["add", file.as_str()]);
        git(
            worktree.as_path(),
            &[
                "commit",
                "--quiet",
                "--message=feature",
                "--",
                file.as_str(),
            ],
        );
        record(common.as_path(), worktree.as_path()).expect("the record of the add");
        let tip: String = git_text(worktree.as_path(), &["rev-parse", "HEAD"]);
        candidates.push(LandedCandidate {
            reference: format!("refs/heads/{branch}"),
            tip,
        });
        worktrees.push(worktree);
    }
    let before = registered_before(common.as_path()).expect("the registrations");
    let old_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    for index in 0..4 {
        let branch: String = format!("feature-{index}");
        git(
            main.as_path(),
            &[
                "merge",
                "--quiet",
                "--no-ff",
                "--message=land",
                branch.as_str(),
            ],
        );
    }
    let new_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    let sweep: WorkItem = record_sweep(
        common.as_path(),
        &LandedSweepRecord {
            landed_branch: String::from("main"),
            before: old_head,
            after: new_head,
            source_root: Some(main.clone()),
            candidates,
            registered_before: before.admins(),
        },
    )
    .expect("the sweep record");
    let table: PathBuf = an_empty_process_table(root.as_path());
    let handlers: GitHandlers = GitHandlers::new(git_context());
    let gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let _release_the_gate: ReleaseTheSlowLook = ReleaseTheSlowLook(Arc::clone(&gate));
    let looks: Arc<Mutex<Vec<(std::thread::ThreadId, PathBuf)>>> = Arc::new(Mutex::new(Vec::new()));
    let (reached_sender, reached_receiver) = std::sync::mpsc::channel::<()>();
    let reached_sender_cell: Arc<Mutex<Option<std::sync::mpsc::Sender<()>>>> =
        Arc::new(Mutex::new(Some(reached_sender)));
    let gate_for_look: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&gate);
    let looks_for_look: Arc<Mutex<Vec<(std::thread::ThreadId, PathBuf)>>> = Arc::clone(&looks);
    let observer: Arc<dyn Fn(&Path) + Send + Sync> = Arc::new(move |worktree: &Path| {
        let first: bool = {
            let mut seen: std::sync::MutexGuard<'_, Vec<(std::thread::ThreadId, PathBuf)>> =
                looks_for_look.lock().expect("the looks");
            let first: bool = seen.is_empty();
            seen.push((std::thread::current().id(), worktree.to_path_buf()));
            first
        };
        if !first {
            return;
        }
        if let Some(sender) = reached_sender_cell
            .lock()
            .expect("the reached sender")
            .take()
        {
            let _sent = sender.send(());
        }
        let (lock, wake) = &*gate_for_look;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        while !*released {
            let waited = wake
                .wait_timeout(released, Duration::from_secs(1))
                .expect("the gate wait");
            released = waited.0;
        }
    });
    let started: Instant = Instant::now();
    let first: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        landed_sweep_awaiting_within(
            &handlers,
            &sweep,
            table.clone(),
            Duration::from_secs(5),
            Some(Arc::clone(&observer)),
        ),
    )
    .expect("the first try runs");
    assert!(
        matches!(first, Verdict::Retry(_)),
        "the first try stopped at its ceiling after {:?}: {first:?}",
        started.elapsed()
    );
    reached_receiver
        .try_recv()
        .expect("the first try reached a worktree look before its wait ended");
    let first_thread: std::thread::ThreadId = looks.lock().expect("the looks")[0].0;
    let looks_before_second: usize = looks.lock().expect("the looks").len();
    let second: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        landed_sweep_awaiting_within(
            &handlers,
            &sweep,
            table.clone(),
            Duration::from_secs(60),
            Some(Arc::clone(&observer)),
        ),
    )
    .expect("the second call answers");
    assert!(
        matches!(second, Verdict::Retry(ref reason) if reason.contains("another landed sweep")),
        "a sweep that finds another one running gives the lane back: {second:?}"
    );
    assert_eq!(
        looks.lock().expect("the looks").len(),
        looks_before_second,
        "while the first look is held, no other sweep looks"
    );
    {
        let (lock, wake) = &*gate;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        *released = true;
        wake.notify_all();
    }
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while RUNNING_LANDED_SWEEPS
        .lock()
        .expect("the landed sweep registry")
        .iter()
        .any(|known| return known == &sweep.git_dir)
    {
        assert!(
            Instant::now() < deadline,
            "the stopped sweep thread did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let records: Vec<(std::thread::ThreadId, PathBuf)> = looks.lock().expect("the looks").clone();
    let from_first: usize = records
        .iter()
        .filter(|(thread, _path)| return *thread == first_thread)
        .count();
    assert_eq!(
        from_first, 1,
        "the first try looked at its slow worktree only and stopped at the next"
    );
    let later: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        landed_sweep_awaiting_within(
            &handlers,
            &sweep,
            table,
            Duration::from_secs(60),
            Some(Arc::clone(&observer)),
        ),
    )
    .expect("the later try runs");
    assert_eq!(
        later,
        Verdict::Done,
        "the later try looked at the rest and finished"
    );
    let mut seen: Vec<PathBuf> = looks
        .lock()
        .expect("the looks")
        .iter()
        .map(|(_thread, path)| return path.clone())
        .collect();
    let mut expected: Vec<PathBuf> = worktrees;
    expected.sort();
    assert_eq!(
        seen.len(),
        expected.len(),
        "the next try began where the first stopped and looked at each remaining worktree once"
    );
    seen.sort();
    assert_eq!(seen, expected, "every worktree was looked at in the end");
    let sweep_folder: PathBuf = common.join("monochromatic-git-policy-cli/landed-sweeps");
    assert!(
        !sweep_folder.join(sweep.id()).exists()
            && !sweep_folder
                .join(format!("{}.looked-at", sweep.id()))
                .exists(),
        "the finished sweep's record and progress list are gone"
    );
    remove(root.as_path());
}

/// Handlers whose landed sweep is awaited with a stated ceiling and stand-in.
struct SweepsAwaitingSlowly {
    handlers: GitHandlers,
    table: PathBuf,
    ceiling: Duration,
    observer: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
    relinks: Option<Arc<Mutex<Vec<String>>>>,
}

impl WorkHandlers for SweepsAwaitingSlowly {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn relink(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        if let Some(seen) = self.relinks.as_ref() {
            seen.lock().expect("the relinks").push(item.id());
        }
        return Verdict::Done;
    }

    fn landed_sweep(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            landed_sweep_awaiting_within(
                &self.handlers,
                item,
                self.table.clone(),
                self.ceiling,
                self.observer.clone(),
            ),
        )
        .expect("the sweep runs");
    }

    fn landed_sweep_awaiting<'a>(
        &'a self,
        item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return landed_sweep_awaiting_within(
            &self.handlers,
            item,
            self.table.clone(),
            self.ceiling,
            self.observer.clone(),
        );
    }
}

/// A look held longer than three retry leases still ends with the sweep done.
#[test]
fn a_look_longer_than_three_retries_still_finishes_the_sweep() {
    let merged: Merged = a_merged_worktree("waits-sweep-look-longer-than-three-retries");
    let id: String = merged.sweep.id();
    let table: PathBuf = an_empty_process_table(merged.root.as_path());
    let gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let _release_the_gate: ReleaseTheSlowLook = ReleaseTheSlowLook(Arc::clone(&gate));
    let releaser_gate: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&gate);
    let releaser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        let (lock, wake) = &*releaser_gate;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        *released = true;
        wake.notify_all();
    });
    let gate_for_look: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&gate);
    let observer: Arc<dyn Fn(&Path) + Send + Sync> = Arc::new(move |_worktree: &Path| {
        let (lock, wake) = &*gate_for_look;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        while !*released {
            let waited = wake
                .wait_timeout(released, Duration::from_secs(1))
                .expect("the gate wait");
            released = waited.0;
        }
    });
    let handlers: SweepsAwaitingSlowly = SweepsAwaitingSlowly {
        handlers: GitHandlers::new(git_context()),
        table,
        ceiling: Duration::from_millis(40),
        observer: Some(observer),
        relinks: None,
    };
    let lease: Duration = Duration::from_millis(70);
    let started: Instant = Instant::now();
    let mut done: bool = false;
    while started.elapsed() < Duration::from_secs(20) {
        let _paused: Option<Duration> =
            one_round_with_lease(merged.common.as_path(), &handlers, lease);
        let state: &'static str = state_of(merged.common.as_path(), id.as_str());
        assert_ne!(
            state, FAILED,
            "the sweep is not given up for waits without a look"
        );
        if state == DONE {
            done = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    releaser.join().expect("the releaser");
    assert!(
        done,
        "the item is still done in the end: {}",
        state_of(merged.common.as_path(), id.as_str())
    );
    remove(merged.root.as_path());
}

/// A relink begins while one sweep is held and another waits pending without a try.
#[test]
fn a_relink_begins_while_a_sweep_is_held_and_the_next_sweep_spends_no_try() {
    let merged: Merged = a_merged_worktree("waits-sweep-while-relink-begins");
    let table: PathBuf = an_empty_process_table(merged.root.as_path());
    let gate: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    let _release_the_gate: ReleaseTheSlowLook = ReleaseTheSlowLook(Arc::clone(&gate));
    let releaser_gate: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&gate);
    let releaser = std::thread::spawn(move || {
        let (lock, wake) = &*releaser_gate;
        let deadline: Instant = Instant::now() + Duration::from_secs(10);
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        while !*released && Instant::now() < deadline {
            let waited = wake
                .wait_timeout(released, Duration::from_millis(100))
                .expect("the gate wait");
            released = waited.0;
        }
    });
    let gate_for_look: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&gate);
    let observer: Arc<dyn Fn(&Path) + Send + Sync> = Arc::new(move |_worktree: &Path| {
        let (lock, wake) = &*gate_for_look;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        while !*released {
            let waited = wake
                .wait_timeout(released, Duration::from_secs(1))
                .expect("the gate wait");
            released = waited.0;
        }
    });
    let relinks: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let handlers: SweepsAwaitingSlowly = SweepsAwaitingSlowly {
        handlers: GitHandlers::new(git_context()),
        table,
        ceiling: Duration::from_millis(40),
        observer: Some(observer),
        relinks: Some(Arc::clone(&relinks)),
    };
    let lease: Duration = Duration::from_millis(200);
    let _first: Option<Duration> = one_round_with_lease(merged.common.as_path(), &handlers, lease);
    let first_id: String = merged.sweep.id();
    assert_eq!(
        state_of(merged.common.as_path(), first_id.as_str()),
        CLAIMED,
        "the first sweep keeps its claim while its look is held"
    );
    let before: crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredBefore =
        registered_before(merged.common.as_path()).expect("the registrations");
    let second: WorkItem = record_sweep(
        merged.common.as_path(),
        &LandedSweepRecord {
            landed_branch: String::from("main"),
            before: String::from("1111111111111111111111111111111111111111"),
            after: String::from("2222222222222222222222222222222222222222"),
            source_root: Some(merged.root.join("repo")),
            candidates: vec![LandedCandidate {
                reference: String::from("refs/heads/no-such"),
                tip: String::from("3333333333333333333333333333333333333333"),
            }],
            registered_before: before.admins(),
        },
    )
    .expect("the second sweep record");
    let second_id: String = second.id();
    let relink: WorkItem = WorkItem {
        kind: WorkKind::Relink,
        repository: merged.root.join("repo"),
        git_dir: merged.common.clone(),
        branch_ref: String::from("refs/monochromatic/relink"),
        oid: String::from("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        parent: String::from("{}"),
        created: String::from("2026-12-25T00:00:00-05:00"),
        tries: 0,
        transport: false,
    };
    enqueue(work_directory(merged.common.as_path()).as_path(), &relink)
        .expect("the relink is queued");
    let began: Instant = Instant::now();
    let _waited: Option<Duration> = one_round_with_lease(merged.common.as_path(), &handlers, lease);
    assert!(
        relinks.lock().expect("the relinks").contains(&relink.id()),
        "the relink began while the sweep's look is held"
    );
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "the lane came back within the relink bound: {:?}",
        began.elapsed()
    );
    assert_eq!(
        state_of(merged.common.as_path(), second_id.as_str()),
        PENDING,
        "the second sweep waits pending while the first is held"
    );
    assert_eq!(
        tries_of(merged.common.as_path(), second_id.as_str()),
        0,
        "waiting for the running sweep spent no try"
    );
    {
        let (lock, wake) = &*gate;
        let mut released: std::sync::MutexGuard<'_, bool> = lock.lock().expect("the gate");
        *released = true;
        wake.notify_all();
    }
    releaser.join().expect("the releaser");
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while RUNNING_LANDED_SWEEPS
        .lock()
        .expect("the landed sweep registry")
        .iter()
        .any(|known| return known == &merged.common)
    {
        assert!(
            Instant::now() < deadline,
            "the first sweep's thread did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // The short ceiling above only makes the held look give up quickly. The second sweep gets time for a whole pass: its first
    //  one on a machine that has read none of the files yet takes longer than that ceiling, and each pass cut off at the
    //  ceiling is asked for again only after a growing wait.
    let with_time_for_a_whole_pass: SweepsAwaitingSlowly = SweepsAwaitingSlowly {
        handlers: GitHandlers::new(git_context()),
        table: handlers.table.clone(),
        ceiling: Duration::from_secs(15),
        observer: None,
        relinks: None,
    };
    let mut done: bool = false;
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_secs(20) {
        let _again: Option<Duration> = one_round_with_lease(
            merged.common.as_path(),
            &with_time_for_a_whole_pass,
            lease,
        );
        if state_of(merged.common.as_path(), second_id.as_str()) == DONE {
            done = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(done, "the second sweep ends done afterwards");
    let done_text: String = std::fs::read_to_string(
        state_directory(work_directory(merged.common.as_path()).as_path(), DONE)
            .join(second_id.as_str()),
    )
    .expect("the second sweep's done record");
    assert_eq!(
        WorkItem::decode(done_text.as_str())
            .expect("a record")
            .tries,
        0,
        "the second sweep spent no try"
    );
    remove(merged.root.as_path());
}

/// What:
///  A sweep that waits is named once,
///  and named again only when other sweeps wait.
/// Why:
///  The lane looks every few seconds while another sweep runs for minutes,
///  and a line at every look fills the journal with one unchanged fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const look of [1, 2, 3]) landedSweepsWaiting(workDir, [first], lookAgain);
/// expect(linesNaming(first)).toHaveLength(1);
/// ```
#[test]
fn a_waiting_sweep_is_named_once_however_often_the_lane_looks() {
    // Only the memory of what was said is kept under this folder's name; nothing reads or makes it.
    let work_dir: PathBuf = PathBuf::from("/the-folder-of/a-sweep-that-waits");
    let waits = |id: &str| -> crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::LandedSweepWaiting {
        return crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_one_per_repository::LandedSweepWaiting {
            id: String::from(id),
            reason: String::from("another one runs"),
        };
    };
    let first = [waits("the-first-sweep")];
    let both = [waits("the-first-sweep"), waits("the-second-sweep")];
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        for waiting in [
            first.as_slice(),
            first.as_slice(),
            first.as_slice(),
            both.as_slice(),
            both.as_slice(),
        ] {
            let mut look_again: Option<Duration> = None;
            crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::landed_sweeps_waiting(
                work_dir.as_path(),
                waiting,
                &mut look_again,
            );
            assert!(look_again.is_some(), "every look asks for the next one");
        }
    });
    // The journal's line ends with the moment it was written, which differs from run to run.
    let said: Vec<&str> = entries
        .iter()
        .map(|entry| {
            return entry
                .message
                .split_once(" at_ms=")
                .map_or(entry.message.as_str(), |(words, _at)| return words);
        })
        .collect();
    assert_eq!(
        said,
        vec![
            "landed sweeps stay queued, because another one runs: the-first-sweep",
            "landed sweeps stay queued, because another one runs: the-first-sweep the-second-sweep",
        ]
    );
}
