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
    let mut replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(drain_pending_awaiting(
        common,
        handlers,
        &ClaimTime::read(),
        CLAIM_LEASE,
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
