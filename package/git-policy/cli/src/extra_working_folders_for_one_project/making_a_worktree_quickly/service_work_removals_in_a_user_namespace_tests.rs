//! What:
//!  Controls that a service in a user namespace of its own removes a landed clean worktree,
//!  keeps it with a visible process named,
//!  with an edit,
//!  and with an unproven ignored file,
//!  and takes up a sweep record an older release put back into the queue.
//! Why:
//!  Only evidence that a program uses a folder keeps it,
//!  wherever the service stands;
//!  a service's own namespace no longer stops every removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await inAUserNamespace(() => sweep(clean))).toBe('removed');
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::registered_before;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    LandedCandidate,
    LandedSweepRecord,
    record_sweep,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::SERVICE_KINDS;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::Renewal;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep;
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
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    PENDING,
    state_directory,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    an_empty_process_table as the_empty_table,
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The variable that marks the child this control starts under `unshare`.
const IS_THE_UNSHARED_CHILD: &str = "CLI_GIT_TEST_REMOVAL_USER_NAMESPACE_CHILD";

/// The full module path of the clean-worktree control the child runs.
const CLEAN_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_removes_a_landed_clean_worktree";

/// The full module path of the visible-process control the child runs.
const PROCESS_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_worktree_with_a_visible_process_and_names_it";

/// The full module path of the edited-worktree control the child runs.
const EDIT_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_worktree_with_an_edit";

/// The full module path of the ignored-file control the child runs.
const IGNORED_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_worktree_with_an_unproven_ignored_file";

/// The full module path of the older-record control the child runs.
const OLDER_RECORD_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_record_an_older_release_put_back_is_taken_up";

/// The full module path of the untracked-file control the child runs.
const UNTRACKED_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_worktree_with_an_untracked_file";

/// The full module path of the lock control the child runs.
const LOCK_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_locked_worktree";

/// The full module path of the nested-worktree control the child runs.
const NESTED_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_a_worktree_with_another_inside";

/// The full module path of the second-look control the child runs.
const SECOND_LOOK_TEST: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::tests::service_work_removals_in_a_user_namespace::tests::a_service_in_a_user_namespace_keeps_what_the_second_look_finds";

/// Run `exact_test` in a child under `unshare --user --map-root-user`,
/// or run this test's body when this process is that child.
fn in_a_user_namespace_of_its_own(exact_test: &str) -> bool {
    if std::env::var_os(IS_THE_UNSHARED_CHILD).is_some() {
        return true;
    }
    let marker: (&str, &OsStr) = (IS_THE_UNSHARED_CHILD, OsStr::new("1"));
    let _passed: std::process::Output = passed(ChildTest {
        exact_test,
        environment: &[marker],
        running_program: Some(ProgramRunningTheTest {
            program: "unshare",
            arguments_before_the_test_binary: &["--user", "--map-root-user"],
        }),
        ..ChildTest::default()
    });
    return false;
}

/// A merged branch's worktree with its queued sweep record.
struct Merged {
    /// The fixture's root.
    root: PathBuf,
    /// The common Git directory.
    common: PathBuf,
    /// The linked worktree of the landed branch.
    worktree: PathBuf,
    /// The queued sweep.
    sweep: WorkItem,
}

/// A repository whose branch `feature` was merged,
/// with its worktree still standing and the sweep queued.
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
    let old_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    git(
        main.as_path(),
        &["merge", "--quiet", "--no-ff", "--message=land", "feature"],
    );
    let new_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    let tip: String = git_text(worktree.as_path(), &["rev-parse", "HEAD"]);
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

/// The kept notices of a repository as strings.
fn kept_texts(common: &Path) -> Vec<String> {
    return shown_notices(kept_worktree_notices(common));
}

/// Whether the sweep record is still waiting in the queue.
fn is_pending(
    common: &Path,
    id: &str,
) -> bool {
    return state_directory(work_directory(common).as_path(), PENDING)
        .join(id)
        .is_file();
}

#[test]
fn a_service_in_a_user_namespace_removes_a_landed_clean_worktree() {
    if !in_a_user_namespace_of_its_own(CLEAN_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-clean");
    let id: String = merged.sweep.id();
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        !merged.worktree.exists(),
        "the landed clean worktree is removed in a user namespace"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_worktree_with_a_visible_process_and_names_it() {
    if !in_a_user_namespace_of_its_own(PROCESS_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-process");
    let id: String = merged.sweep.id();
    let mut child: Child = spawn_owned(
        std::process::Command::new("sleep")
            .arg("120")
            .current_dir(merged.worktree.as_path()),
    )
    .expect("a helper working in the worktree");
    let pid: u32 = child.id();
    run_two_rounds(&merged);
    let _ended = child.kill();
    let _waited = wait_within(child, std::time::Duration::from_secs(30));
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        merged.worktree.exists(),
        "a visible process working in it keeps it"
    );
    let kept: Vec<String> = kept_texts(merged.common.as_path());
    assert!(
        kept.iter()
            .any(|text| return text.contains(pid.to_string().as_str())
                && text.contains("is working in it")),
        "the kept notice names process {pid}: {kept:?}"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_worktree_with_an_edit() {
    if !in_a_user_namespace_of_its_own(EDIT_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-edit");
    let id: String = merged.sweep.id();
    std::fs::write(merged.worktree.join("base.txt"), b"changed\n").expect("an edit");
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        merged.worktree.join("base.txt").exists(),
        "the edited file stays"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_worktree_with_an_untracked_file() {
    if !in_a_user_namespace_of_its_own(UNTRACKED_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-untracked");
    let id: String = merged.sweep.id();
    std::fs::write(merged.worktree.join("notes.txt"), b"my notes\n").expect("an untracked file");
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        merged.worktree.join("notes.txt").exists(),
        "the untracked file and its worktree stay"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_worktree_with_an_unproven_ignored_file() {
    if !in_a_user_namespace_of_its_own(IGNORED_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-ignored");
    let id: String = merged.sweep.id();
    std::fs::write(merged.root.join("repo/.git/info/exclude"), b".env\n").expect("ignore rules");
    std::fs::write(merged.worktree.join(".env"), b"secret\n").expect("an ignored file");
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        merged.worktree.join(".env").exists(),
        "an ignored file main does not hold keeps the worktree"
    );
    let kept: Vec<String> = kept_texts(merged.common.as_path());
    assert!(
        kept.iter()
            .any(|text| return text.contains("ignored files")),
        "the kept notice names the ignored file: {kept:?}"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_locked_worktree() {
    if !in_a_user_namespace_of_its_own(LOCK_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-lock");
    let id: String = merged.sweep.id();
    std::fs::write(merged.common.join("worktrees/feature/locked"), b"locked\n").expect("the lock");
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(merged.worktree.exists(), "the locked worktree stays");
    let kept: Vec<String> = kept_texts(merged.common.as_path());
    assert!(
        kept.iter().any(|text| return text.contains("locked")),
        "the kept notice names the lock: {kept:?}"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_a_worktree_with_another_inside() {
    if !in_a_user_namespace_of_its_own(NESTED_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-nested");
    let id: String = merged.sweep.id();
    let inside: PathBuf = merged.worktree.join("inner");
    git(
        merged.root.join("repo").as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "inner",
            inside.display().to_string().as_str(),
        ],
    );
    run_two_rounds(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(merged.worktree.exists(), "the outer worktree stays");
    assert!(inside.exists(), "the inner worktree stays");
    let kept: Vec<String> = kept_texts(merged.common.as_path());
    assert!(
        kept.iter()
            .any(|text| return text
                .contains("another worktree this repository registers is inside it")),
        "the kept notice names the nested worktree: {kept:?}"
    );
    remove(merged.root.as_path());
}

#[test]
fn a_service_in_a_user_namespace_keeps_what_the_second_look_finds() {
    if !in_a_user_namespace_of_its_own(SECOND_LOOK_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-second-look");
    let id: String = merged.sweep.id();
    run_one_round(&merged);
    assert!(merged.worktree.exists(), "the sweep did not destroy it");
    std::fs::write(merged.common.join("worktrees/feature/locked"), b"locked\n")
        .expect("a lock planted after the sweep");
    run_one_round(&merged);
    assert!(!is_pending(merged.common.as_path(), id.as_str()));
    assert!(
        merged.worktree.exists(),
        "the second look right before the removal keeps it"
    );
    let kept: Vec<String> = kept_texts(merged.common.as_path());
    assert!(
        kept.iter().any(|text| return text.contains("locked")),
        "the second look names the lock: {kept:?}"
    );
    remove(merged.root.as_path());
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
        return std::thread::scope(|scope| {
            return scope
                .spawn(|| {
                    return delete_subvolume_of_with(
                        Some(&git_context()),
                        item,
                        self.table.as_path(),
                    );
                })
                .join()
                .expect("the removal answers");
        });
    }

    fn landed_sweep(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        return std::thread::scope(|scope| {
            return scope
                .spawn(|| {
                    return handle_landed_sweep(Some(&git_context()), item, self.table.as_path());
                })
                .join()
                .expect("the sweep answers");
        });
    }
}

/// One round of the service's drain over the queue.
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

/// One round of the service's drain over the queue in this process's own `/proc`.
fn run_one_round(merged: &Merged) {
    let handlers: RemovalsReadingATable = RemovalsReadingATable {
        table: PathBuf::from("/proc"),
    };
    let _look_again: Option<std::time::Duration> = one_round(merged.common.as_path(), &handlers);
}

/// Two rounds:
/// the landed sweep and the removal it hands over.
fn run_two_rounds(merged: &Merged) {
    run_one_round(merged);
    run_one_round(merged);
}

#[test]
fn a_record_an_older_release_put_back_is_taken_up() {
    if !in_a_user_namespace_of_its_own(OLDER_RECORD_TEST) {
        return;
    }
    let merged: Merged = a_merged_worktree("ns-sweep-older-record");
    let id: String = merged.sweep.id();
    // An older release left the record in the queue with its tries untouched;
    // a second record behind it shows the queue goes on.
    let parent: PathBuf = merged.root.join("parent");
    std::fs::create_dir(parent.as_path()).expect("the folder the subvolume stood in");
    let other: WorkItem = removal_item(merged.common.as_path(), parent.as_path(), 53);
    enqueue(work_directory(merged.common.as_path()).as_path(), &other).expect("the other record");
    assert!(
        state_directory(work_directory(merged.common.as_path()).as_path(), PENDING)
            .join(id.as_str())
            .is_file(),
        "the older release left the record pending"
    );
    let table: PathBuf = the_empty_table(merged.root.as_path());
    let handlers: RemovalsReadingATable = RemovalsReadingATable {
        table,
    };
    one_round(merged.common.as_path(), &handlers);
    one_round(merged.common.as_path(), &handlers);
    assert_eq!(
        state_directory(work_directory(merged.common.as_path()).as_path(), DONE)
            .join(id.as_str())
            .is_file(),
        true,
        "the next round took the record up"
    );
    assert!(
        !merged.worktree.exists(),
        "the next round removed the landed worktree"
    );
    remove(merged.root.as_path());
}
