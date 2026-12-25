//! Controls of the removal of a worktree's subvolume handed to the commit service:
//! the name a handed-over subvolume takes,
//! the rename and the record the removal writes,
//! the service's own delete of it,
//! and the removal that waits for neither.
//!
//! Every control that runs the service's own removal of a whole worktree hands it
//! a process table of the fixture's own (`an_empty_process_table`):
//! the removal otherwise reads every process of the account to see whether one works in the worktree,
//! and a container gate refused this removal over another test's process,
//! so the control expecting Git's own sentence read the holder scan's instead
//! (issue 6475).
//! It also hands that removal the Git setup of its fixture (`git_context`),
//! whose overlay names a cache place of the fixture and turns the system configuration off:
//! the removal otherwise resolves this process's own Git and records what it learns about it under the account's
//! home cache,
//! which every session shares and which outlives the run
//! (issue 6571).
//! The control `a_removal_a_control_starts_writes_nothing_into_the_home_or_the_cache_place_it_was_given`
//! fails when a removal of this file writes into the places its child was given or into that account place.

use super::*;
#[cfg(test)]
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_worktree_upkeep::delete_subvolume_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    enqueue,
    enqueue_worktree_removal_again,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    state_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::{
    existing_removal_of_this_worktree,
    take_removal_record_reads,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_created_worktree;
#[cfg(target_os = "linux")]
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
#[cfg(target_os = "linux")]
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    binding_encoding::FolderIdentity,
    binding_record::BindingRecord,
    binding_words::Phase,
    clone_creation_proof::clone_digest,
    fixture_zfs_binding_record::{
        RegisteredSlot,
        a_registered_slot,
        record_naming,
    },
    lock_words::lock_file_bytes,
};
#[cfg(target_os = "linux")]
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::{
    Creation,
    record_clone,
};
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a Git that never answers fails this control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::pool_root_for;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::{
    subvolume_create_at,
    subvolume_id,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git as fixture_git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::an_empty_process_table;
use crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::the_same_object;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::DELETING_PREFIX;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::deleting_name;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::ToldOfHandOver;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_worktree_removal;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_warning::not_woken_warning;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::pending_record_path;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::requeue_removals_an_earlier_release_refused;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::RemoveOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use std::path::PathBuf;

/// What:
///  A subvolume inside a fresh disposable root,
/// made with the kernel call the wrapper uses.
/// Why:
///   The rename,
/// the record and the delete are about the object the kernel makes,
/// and nothing else stands for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = (name) => btrfsFixture(name)?.join('made').also((p) => subvolumeCreateAt(p));
/// ```
fn made_subvolume(name: &str) -> Option<(PathBuf, PathBuf)> {
    let root: PathBuf = btrfs_fixture(name)?;
    let made: PathBuf = root.join("worktree");
    subvolume_create_at(made.as_path()).expect("a subvolume");
    return Some((root, made));
}

/// A handed-over subvolume takes a name built from its own id,
/// which no person gives a worktree.
#[test]
fn a_handed_over_subvolume_takes_a_name_built_from_its_id() {
    assert_eq!(
        deleting_name(0x1f),
        OsString::from("cli-git-deleting-000000000000001f")
    );
    assert!(DELETING_PREFIX.starts_with("cli-git-"));
    assert_eq!(
        removal_item(Path::new("/r/.git"), Path::new("/r"), 0x2a).oid,
        "000000000000000000000000000000000000002a"
    );
}

/// What:
///  The hand-over renames the subvolume out of the person's way and leaves a record that names the exact path,
///  and a wake that fails is not the removal's failure.
/// Why:
///  The person's command must not wait for the delete,
/// and the record is the only thing that outlives it:
/// a record written before the rename and a directory renamed after it are both safe orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await handOverWith({ ..., told: () => { throw new Error('no service') } });
/// assert(!exists(worktree)); assert(exists(deleting)); assert(pendingNames(commonDir).includes(id));
/// ```
#[test]
fn the_hand_over_renames_the_subvolume_and_records_where_it_stands() {
    let Some((root, made)) = made_subvolume("remove-hand-over") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let told: RememberingTold = RememberingTold {
        told_of: std::cell::RefCell::new(Vec::new()),
        answer: Err(String::from("no service answers here")),
    };
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        7,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &told,
    )
    .expect("handed over");
    assert!(!made.exists(), "the path the person named is gone");
    let deleting: PathBuf = parent_path.join(deleting_name(7));
    assert!(
        deleting.is_dir(),
        "the subvolume stands under the name built from its id"
    );
    assert_eq!(
        told.told_of.borrow().clone(),
        vec![common.clone()],
        "the service of the common directory is told"
    );
    let pending: PathBuf =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::pending_record_path(
            common.as_path(),
            &removal_item(common.as_path(), parent_path.as_path(), 7),
        );
    assert!(
        pending.is_file(),
        "the record that outlives the command is written: {}",
        pending.display()
    );
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), 7);
    assert_eq!(item.kind, WorkKind::SubvolumeDelete);
    assert_eq!(
        item.parent,
        deleting.display().to_string(),
        "the record names the exact path the rename made"
    );
    remove(root.as_path());
}

/// What:
///  The service deletes the subvolume a record names,
///  and a record whose path is gone deletes nothing.
/// Why:
///  The delete happens after the person's command ended,
/// so a path that is gone must be a finished item and never an error,
/// and a path that stands must be deleted by the id the record holds,
///  which is the one the removal read from the held directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const id = subvolumeId(held); handOver(id); const item = removalItem(common, parent, id);
/// assert(deleteSubvolumeOf(item) === Done); assert(!exists(deleting)); assert(deleteSubvolumeOf(item) === Done);
/// ```
#[test]
fn the_service_deletes_the_subvolume_a_record_names_and_a_gone_path_is_done() {
    let Some((root, made)) = made_subvolume("remove-service-delete") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let child: File = File::open(made.as_path()).expect("child handle");
    let id: u64 =
        subvolume_id(&child, made.as_path()).expect("the subvolume id the removal records");
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        id,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &NobodyTold,
    )
    .expect("handed over");
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), id);
    assert_eq!(
        delete_subvolume_of(&item),
        Verdict::Done,
        "the service's own call deletes it"
    );
    assert!(
        !parent_path.join(deleting_name(id)).exists(),
        "the directory is gone"
    );
    assert_eq!(
        delete_subvolume_of(&item),
        Verdict::Done,
        "a path that is gone is nothing to delete"
    );
    remove(root.as_path());
}

/// What:
///  A removal hands the subvolume over and never destroys it in place,
///  so the person waits for one rename.
/// Why:
///  This is the promise of the change:
/// no subvolume destroy and nothing the cleaner does sits on a person's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remove = removeWith(handingOverStand, request); assert(handed === true); assert(destroyed === false); assert(remove === Removed);
/// ```
#[test]
fn a_removal_hands_the_subvolume_over_and_does_not_destroy_it_here() {
    let root: PathBuf = fixture("remove-never-destroys");
    let repo: PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["add", "tracked.txt"],
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    let written: PathBuf = root.join("topic");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            written.to_str().expect("utf8"),
        ],
    );
    let target: PathBuf = std::fs::canonicalize(written.as_path()).expect("canonical");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(target.join("tracked.txt").as_path());
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        target.as_path(),
        &["update-index", "--refresh"],
    );
    let stand = HandingOverStand {
        target: target.clone(),
        handed: std::cell::Cell::new(false),
        destroyed: std::cell::Cell::new(false),
    };
    let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    let plan = RemovePlan {
        target: target.clone(),
        operand: target.as_os_str().to_os_string(),
        force: false,
    };
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let outcome: RemoveOutcome = remove_with(
        &stand,
        &RemoveRequest {
            context: &context,
            plan: &plan,
            common_dir: common_dir.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
    assert!(stand.handed.get(), "the removal handed the subvolume over");
    assert!(
        !stand.destroyed.get(),
        "and did not destroy it on the person's path"
    );
    assert_eq!(outcome, RemoveOutcome::Removed, "{outcome:?}");
    remove(root.as_path());
}

/// What:
///  A subvolume another command put at the hidden name after the handed-over one was moved away is not the record's to delete.
/// Why:
///  The record names one subvolume for good,
/// and a name names whatever stands there when the call runs,
/// so a delete that acts on the name alone destroys another person's directory
///  (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`,
/// "Step 1").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handOver(); moveAside(hidden); subvolumeCreate(hidden); write(hidden + '/kept.txt'); assert(deleteSubvolumeOf(item) !== Done); assert(exists(hidden + '/kept.txt'));
/// ```
#[test]
fn a_subvolume_that_took_the_hidden_names_place_is_not_the_records_to_delete() {
    let Some((root, made)) = made_subvolume("remove-replacement") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let child: File = File::open(made.as_path()).expect("child handle");
    let id: u64 =
        subvolume_id(&child, made.as_path()).expect("the subvolume id the removal records");
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        id,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &NobodyTold,
    )
    .expect("handed over");
    let hidden: PathBuf = parent_path.join(deleting_name(id));
    let moved_away: PathBuf = root.join("the-original");
    std::fs::rename(hidden.as_path(), moved_away.as_path())
        .expect("the original is moved elsewhere");
    subvolume_create_at(hidden.as_path()).expect("another subvolume takes the name");
    let kept: PathBuf = hidden.join("kept.txt");
    std::fs::write(kept.as_path(), b"another command's bytes\n").expect("the replacement's file");
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), id);
    let verdict: Verdict = delete_subvolume_of(&item);
    assert_ne!(
        verdict,
        Verdict::Done,
        "the name holds another subvolume than the record names, so nothing was deleted: {verdict:?}"
    );
    assert!(
        kept.is_file(),
        "the record of one subvolume must never delete another subvolume that took its name"
    );
    assert!(
        moved_away.is_dir(),
        "the subvolume the record does name was left where it was moved"
    );
    remove(root.as_path());
}

/// What:
///  Two subvolumes that carry the same filesystem-local id on two filesystems are two records.
/// Why:
///  A record's id is its file name and its idempotency key,
/// so it must hold every choice it stands for;
///  a subvolume id is unique on one filesystem only,
/// and a second removal that answered "known" would be renamed with no record naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = removalItem(common, firstParent, 257); const second = removalItem(common, secondParent, 257); assert(first.id() !== second.id()); enqueueBoth(); assert(both === Added);
/// ```
#[test]
fn two_subvolumes_of_one_id_on_two_filesystems_are_two_records() {
    let root: PathBuf = fixture("remove-equal-ids");
    let common: PathBuf = root.join("common");
    let first_parent: PathBuf = root.join("first-parent");
    let second_parent: PathBuf = root.join("second-parent");
    std::fs::create_dir(common.as_path()).expect("common");
    std::fs::create_dir(first_parent.as_path()).expect("first parent");
    std::fs::create_dir(second_parent.as_path()).expect("second parent");
    let first: WorkItem = removal_item(common.as_path(), first_parent.as_path(), 257);
    let second: WorkItem = removal_item(common.as_path(), second_parent.as_path(), 257);
    assert_ne!(
        first.id(),
        second.id(),
        "the id must hold the directory that holds the removed subvolume, not the id alone"
    );
    assert_eq!(
        enqueue(work_directory(common.as_path()).as_path(), &first).expect("first enqueue"),
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::Enqueued::Added
    );
    assert_eq!(
        enqueue(work_directory(common.as_path()).as_path(), &second).expect("second enqueue"),
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::Enqueued::Added,
        "a subvolume on another filesystem is its own work, whatever id it carries there"
    );
    remove(root.as_path());
}

/// What:
///  A claim on the record,
/// whose consumer already looked and found nothing to delete,
///  is no proof that a delete is still coming,
///  so the removal deletes the renamed subvolume itself.
/// Why:
///  A consumer claims the record before it looks at the directory,
/// so a claim is taken while the directory still stands at its old name;
///  the consumer then finds the hidden path absent,
/// holds the claim while it settles the record,
///  and the removal's own look at the record still sees that claim.
/// A removal that trusted it would leave the worktree's files under a name no record names,
///  which is the state this control builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimRecord(id); assert(deleteSubvolumeOf(item) === Done); handOverWith(...); assert(!exists(hidden));
/// ```
#[test]
fn a_claimed_record_whose_consumer_found_no_directory_is_deleted_here() {
    let Some((root, made)) = made_subvolume("remove-claimed-before-rename") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let child: File = File::open(made.as_path()).expect("child handle");
    let id: u64 =
        subvolume_id(&child, made.as_path()).expect("the subvolume id the removal records");
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), id);
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record");
    let claimed: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("claim")
        .expect("the record is claimable");
    assert_eq!(
        delete_subvolume_of(&claimed.item),
        Verdict::Done,
        "a directory that is not at its hidden name yet is nothing to delete, and the consumer has yet to settle the claim"
    );
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        id,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &NobodyTold,
    )
    .expect("handed over");
    let hidden: PathBuf = parent_path.join(deleting_name(id));
    assert!(
        !hidden.exists(),
        "a claim is no promise of a delete, so the removal deletes the directory: {}",
        hidden.display()
    );
    remove(root.as_path());
}

/// What:
///  A record a service settled before the removal renamed the subvolume leaves the rename's subvolume named by nothing,
///  so the removal deletes it here.
/// Why:
///  The record is written before the rename so that a kill leaves one of two safe states,
/// and a service that claims it in the window between the two finds the hidden path absent and settles it,
/// which would leave the worktree's files under a name no record names.
///  The state after that service ran is a record in `done`,
/// which is what this control builds before the hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleRecordInDone(id); handOverWith(...); assert(!exists(hidden)); assert(!exists(pending));
/// ```
#[test]
fn a_renamed_subvolume_whose_record_was_already_settled_is_deleted_here() {
    let Some((root, made)) = made_subvolume("remove-settled-before-rename") else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let child: File = File::open(made.as_path()).expect("child handle");
    let id: u64 =
        subvolume_id(&child, made.as_path()).expect("the subvolume id the removal records");
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), id);
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record");
    let claimed: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("claim")
        .expect("the record is claimable");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle(
        work.as_path(),
        &claimed,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    )
    .expect("the service settles it before the rename");
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        id,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &NobodyTold,
    )
    .expect("handed over");
    let hidden: PathBuf = parent_path.join(deleting_name(id));
    assert!(
        !hidden.exists(),
        "the subvolume the removal renamed is named by no record, so the removal deletes it: {}",
        hidden.display()
    );
    assert!(
        !pending_record_path(common.as_path(), &item).exists(),
        "no record is left for a directory that is gone"
    );
    remove(root.as_path());
}

/// What:
///  A removal whose parent path is not valid UTF-8 is not handed over:
/// nothing is renamed and no record is written.
/// Why:
///  A work item names its path in text,
/// so a path with a byte that is not UTF-8 would be recorded as a different path
///  (`worktree_remove_hand_over.rs`,
/// `record_the_removal`),
/// and a record that names another path can never find the directory it renamed.
/// The removal then destroys the subvolume where it stands,
/// as it did before the hand-over existed,
/// and the command still finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = handOverWith(parentWithBadByte); assert(said.isErr()); assert(stillAtItsName); assert(noPendingRecord);
/// ```
#[test]
fn a_parent_path_no_record_can_name_is_not_handed_over() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over::tests::a_parent_path_no_record_can_name_is_not_handed_over",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt as _;
    let root: PathBuf = fixture("remove-non-utf8-parent");
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = root.join(OsString::from_vec(vec![b'p', 0xff]));
    std::fs::create_dir(parent_path.as_path()).expect("parent");
    let made: PathBuf = parent_path.join("worktree");
    std::fs::create_dir(made.as_path()).expect("worktree");
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let told: RememberingTold = RememberingTold {
        told_of: std::cell::RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    let answer: Result<(), String> = hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        OsStr::new("worktree"),
        47,
        made.as_path(),
        OsStr::new("wt"),
        &told,
    );
    assert!(
        answer.is_err(),
        "a path no record can name is not handed over: {answer:?}"
    );
    assert!(
        made.is_dir(),
        "nothing was renamed, so the removal destroys the subvolume in place"
    );
    assert!(
        told.told_of.borrow().is_empty(),
        "no service is told of a hand-over that did not happen"
    );
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let recorded: usize = std::fs::read_dir(pending.as_path())
        .map(|entries| {
            return entries.flatten().count();
        })
        .unwrap_or(0);
    assert_eq!(
        recorded, 0,
        "no record a different path could be read from is written"
    );
    remove(root.as_path());
}

/// A stand-in whose kernel is the real one for every proof,
/// whose destroy deletes the directory,
/// and which records which of the two ways the removal took.
struct HandingOverStand {
    /// The worktree the removal is about.
    target: PathBuf,
    /// Whether the hand-over was asked for.
    handed: std::cell::Cell<bool>,
    /// Whether the destroy in place was asked for.
    destroyed: std::cell::Cell<bool>,
}

impl RemoveOperations for HandingOverStand {
    fn is_subvolume_root(
        &self,
        path: &Path,
    ) -> bool {
        return path == self.target.as_path();
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn check_clean(
        &self,
        _request: &RemoveRequest<'_>,
        _admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        return Ok(());
    }

    fn destroy(
        &self,
        held: &Held,
    ) -> Result<(), String> {
        self.destroyed.set(true);
        return std::fs::remove_dir_all(held.parent_path.join(held.name.as_os_str())).map_err(
            |error| {
                return error.to_string();
            },
        );
    }

    fn hand_over(
        &self,
        _context: &GitContext,
        _common_dir: &Path,
        held: &Held,
        _target: &Path,
        _registration: &std::ffi::OsStr,
    ) -> Result<(), String> {
        self.handed.set(true);
        // What:     the one rename the real hand-over makes: the subvolume leaves the freed name for the
        //           name of the delete the commit service still owes.
        // Why:      the stand stands where that step lands, so the name the removal freed is free after it
        //           exactly as it is after the real rename, and the look that follows has nothing to keep.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.renameSync(join(held.parentPath, held.name), join(held.parentPath, 'cli-git-deleting-0000000000000001'));
        // ```
        return std::fs::rename(
            held.parent_path.join(held.name.as_os_str()),
            held.parent_path.join("cli-git-deleting-0000000000000001"),
        )
        .map_err(|error: std::io::Error| {
            return error.to_string();
        });
    }
}

/// What:
///  A wake nobody hears,
/// which every control that reaches no service and no session bus uses.
/// Why:
///   A hand-over is a record and a rename without a service,
/// and the absence of a wake must not be the removal's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NobodyTold { told() { return undefined } }
/// ```
struct NobodyTold;

impl ToldOfHandOver for NobodyTold {
    fn told(
        &self,
        _common_dir: &Path,
    ) -> Result<(), String> {
        return Ok(());
    }
}

/// What:
///  A wake that remembers every directory it was told of and answers as the control asked.
/// Why:
///   The hand-over writes the record and renames the subvolume before it tells anyone,
/// so a control reads that the wake was told once,
/// of the right directory,
///  and what the removal did with the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RememberingTold { at = []; answer; told(dir) { this.at.push(dir); return this.answer } }
/// ```
struct RememberingTold {
    /// The directories the wake was told of,
    /// in the order it was told.
    told_of: std::cell::RefCell<Vec<PathBuf>>,
    /// What the wake answers.
    answer: Result<(), String>,
}

impl ToldOfHandOver for RememberingTold {
    fn told(
        &self,
        common_dir: &Path,
    ) -> Result<(), String> {
        self.told_of.borrow_mut().push(common_dir.to_path_buf());
        return self.answer.clone();
    }
}

/// What:
///  A repository with one linked worktree,
///  the common directory of it,
///  and the canonical path of the worktree.
/// Why:
///   Every control about a handed-over worktree removal needs a registration Git knows,
///  because the removal is Git's own and its proof is that registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithALinkedWorktree('name'); // { root, repo, common, worktree }
/// ```
struct Linked {
    /// The fixture directory that holds the repository and the worktree.
    root: PathBuf,
    /// Its common Git directory,
    /// which is where the record waits and where Git is started.
    common: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
}

impl Linked {
    /// The main checkout of the fixture,
    /// which is what a person runs `git -C` against.
    fn repo_root(&self) -> PathBuf {
        return self.root.join("repo");
    }
}

fn a_repository_with_a_linked_worktree(name: &str) -> Linked {
    let root: PathBuf = fixture(name);
    let repo: PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let tracked: PathBuf = repo.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("tracked");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(tracked.as_path());
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["add", "tracked.txt"],
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    let written: PathBuf = root.join("topic");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            written.to_str().expect("utf8"),
        ],
    );
    let worktree: PathBuf = std::fs::canonicalize(written.as_path()).expect("canonical");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record(common.as_path(), worktree.as_path())
        .expect("the record of a worktree this program made");
    return Linked {
        root,
        common,
        worktree,
    };
}

/// What:
///  The same repository,
///  whose first commit also carries the ignore rules a control writes.
/// Why:
///  An ignored file is the one kind of work Git's own removal deletes without a word,
///  so a control about one needs a rule that really ignores it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithALinkedWorktreeAndIgnoreRules('name', '.claude/\n*.log\n');
/// ```
fn a_repository_with_a_linked_worktree_and_ignore_rules(
    name: &str,
    rules: &str,
) -> Linked {
    let root: PathBuf = fixture(name);
    let repo: PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository(root.as_path(), "repo");
    let tracked: PathBuf = repo.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("tracked");
    let ignored: PathBuf = repo.join(".gitignore");
    std::fs::write(ignored.as_path(), rules.as_bytes()).expect("the ignore rules");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(tracked.as_path());
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(ignored.as_path());
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["add", "--", "tracked.txt", ".gitignore"],
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    let written: PathBuf = root.join("topic");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            written.to_str().expect("utf8"),
        ],
    );
    let worktree: PathBuf = std::fs::canonicalize(written.as_path()).expect("canonical");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record(common.as_path(), worktree.as_path())
        .expect("the record of a worktree this program made");
    return Linked {
        root,
        common,
        worktree,
    };
}

/// The commit as the notice words it,
/// with no abbreviation to resolve.
fn whole_name(commit: &str) -> String {
    return commit.to_owned();
}

/// What:
///  The record a landed sweep writes for this worktree,
///  with the worktree it compared the ignored files with,
///  and no service told.
/// Why:
///  This is the exact state a merge leaves:
///  the record queued,
///  the worktree standing,
///  and the destruction owed to the commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = handedOver(linked, linked.repo);
/// ```
fn handed_over(
    linked: &Linked,
    compared_with: Option<&Path>,
) -> WorkItem {
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let told = |_: &GitContext, _: &Path| -> Result<(), String> {
        return Err(String::from("no service answers here"));
    };
    return hand_over_worktree_removal(
        &git_context(),
        linked.common.as_path(),
        linked.worktree.as_path(),
        registration.as_path(),
        compared_with,
        &told,
    )
    .expect("handed over");
}

/// The words of every kept-worktree notice this repository holds,
/// read the way a command reads them.
fn kept_notice_texts(common: &Path) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    for notice in crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(common) {
        let mut written: Vec<u8> = Vec::new();
        notice.show(&mut written).expect("a buffer takes the words");
        texts.push(String::from_utf8(written).expect("the words are UTF-8"));
    }
    return texts;
}

/// What:
///  The record this repository holds about a fixture's linked worktree,
///  by the name the program gives it.
/// Why:
///  A control that kept a second name of that record asks whether a later removal left the file that stood there,
///  and the name is the path's digest,
///  which only the program makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordOf = (linked) => join(keptNoticeDirectory(linked.common), recordName(linked.worktree));
/// ```
fn the_record_of(linked: &Linked) -> PathBuf {
    return crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_notice_directory(linked.common.as_path())
        .join(crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::record_name(
            linked.worktree.as_path(),
        ));
}

/// What:
///  The status-change time the kernel keeps on a registration directory,
///  as whole seconds and as the nanoseconds that follow them.
/// Why:
///  A removal record is named after that stamp as well as after the path,
///  so a control about two landings of one worktree has to see the stamp move,
///  and one about two landings with nothing between them has to see it stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const registrationChangeTime = (registration) => {
///   const s = statSync(registration);
///   return [s.ctimeSeconds, s.ctimeNanoseconds];
/// };
/// ```
fn registration_change_time(registration: &Path) -> (i64, i64) {
    // What: `use ... as _` brings the `MetadataExt` methods into scope under no name, so the only way this control uses
    //       the extension is by calling `.ctime()` and `.ctime_nsec()` below. `ctime` is the status-change time and not
    //       the modification time, which is `mtime()`.
    // Why: Rust keeps those two stamps on a trait and not on `Metadata` itself, so the trait has to be in scope here.
    use std::os::unix::fs::MetadataExt as _;
    // What: `std::fs::metadata` asks the kernel about the directory at this path, without opening it or changing it.
    let found: std::fs::Metadata =
        std::fs::metadata(registration).expect("the registration stands beside the worktree");
    // What: `(a, b)` builds a pair, which is the language's two-value tuple and no `struct` of its own.
    // Why: The two stamps are compared together with `assert_ne!` and `assert_eq!`, and a pair compares field by field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [found.ctime, found.ctimeNsec];
    // ```
    return (found.ctime(), found.ctime_nsec());
}

/// What:
///  Whether the status-change time a registration was read at two moments moved between the two readings.
/// Why:
///  A write inside a registration moves its status-change time only when the filesystem's clock has ticked since the
///  last write there,
///  so a control that needs a second name for one worktree reads the stamp and compares the two readings,
///  and never assumes that its own write moved it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theStatusChangeStampMoved = (before, after) => before[0] !== after[0] || before[1] !== after[1];
/// ```
fn the_status_change_stamp_moved(
    before: (i64, i64),
    after: (i64, i64),
) -> bool {
    return before != after;
}

/// How long this control lets the filesystem's clock take to show a write inside the registration.
/// Why:
///  `clock_getres` of the coarse real-time clock reports the kernel's own timer tick,
///  fixed when the kernel is built,
///  and the kernel's documentation says a coarse time value is "updated every jiffy",
///  so any change inside one jiffy ends up with the same timestamp.
///  What no interface reports is a filesystem's own step of a stored time:
///  the kernel truncates the stamp to the granularity the filesystem declared (`timestamp_truncate`,
/// `sb->s_time_gran`),
///  and no call answers that step,
///  so this control reads the stamp and waits for it to have moved instead of asking for a number.
///  The wait between two passes is therefore taken from the readings themselves,
///  and this is only the end of that loop:
///  a probe of 200 writes on another machine's filesystem (this workstation's ZFS,
/// kernel 7.3.6,
/// and not the rented guest the two reds ran on) left the stamp still in 187 of 200 writes with no pause,
///  in 73 of 200 with a 0.5 ms pause,
///  and in none of 200 from 1 ms on,
///  so one second holds between a hundred and a thousand of the guest's one-millisecond tick in hand,
///  and a clock that cannot move the stamp inside it is reported with both readings instead of waited on.
const THE_STAMP_HAS_THIS_LONG_TO_MOVE: std::time::Duration = std::time::Duration::from_secs(1);

/// What:
///  Every record one repository's queue holds that asks for the removal of one worktree,
///  read from the records' own words.
/// Why:
///  A control about one landing being recorded once asks the queue itself,
///  and a count of the directory's entries would also count work of another kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalRecordsFor = (common, target) => pendingRecords(common).filter((r) =>
///   r.kind === 'subvolume-delete' && r.ref === WORKTREE_REMOVAL_REFERENCE && r.parent === target);
/// ```
fn removal_records_for(
    common: &Path,
    target: &Path,
) -> Vec<WorkItem> {
    let work: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common);
    // What: `Vec::new()` makes an empty growable array, whose sibling is the fixed-length `[T; N]`.
    // Why: The caller counts the records and reads each one, so they are collected rather than answered one at a time.
    let mut found: Vec<WorkItem> = Vec::new();
    // What: `entries_oldest_first` lists one state of the queue and answers each entry's name with the time it was written.
    for (name, _written) in
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::entries_oldest_first(
            work.as_path(),
            PENDING,
        )
    {
        let path: PathBuf =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
                work.as_path(),
                PENDING,
            )
            .join(name.as_str());
        // What: `let ... else { continue }` is the language's early exit: the pattern is tried, and the block runs when it
        //       does not fit, so a file this control cannot read is skipped instead of ending the count.
        // Why: A queue can hold a record of another kind or one a kill cut short, and neither is this control's subject.
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) else {
            continue;
        };
        let Ok(record) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        if record.kind == WorkKind::SubvolumeDelete
            && record.branch_ref == WORKTREE_REMOVAL_REFERENCE
            && record.parent == target.display().to_string()
        {
            found.push(record);
        }
    }
    return found;
}

/// What:
///  The record a removal writes for a whole worktree names Git's own removal,
///  and its id comes from the path and the registration being removed,
///  so two sweeps of one landing are one record and a worktree added again at the same path is a new one.
/// Why:
///  The queue keys an item by its id,
/// and a person reading two merges that both found the same worktree must read one record,
///  not two that two service rounds race on;
///  a `done` record is never removed,
///  so a worktree added again at the same path must not be taken for the one that went.
#[test]
fn a_worktree_removal_record_is_keyed_by_its_path_and_registration_and_names_git() {
    let root: PathBuf = fixture("worktree-removal-record");
    let registration: PathBuf = root.join("registration");
    std::fs::create_dir(registration.as_path()).expect("a registration");
    let target: PathBuf = root.join("topic");
    let one: WorkItem = worktree_removal_item(
        Path::new("/r/.git"),
        target.as_path(),
        registration.as_path(),
    );
    let again: WorkItem = worktree_removal_item(
        Path::new("/r/.git"),
        target.as_path(),
        registration.as_path(),
    );
    let other: WorkItem = worktree_removal_item(
        Path::new("/r/.git"),
        root.join("elsewhere").as_path(),
        registration.as_path(),
    );
    // A worktree added again at the same path has a registration of its own, with an identity of its own.
    let added_again: PathBuf = root.join("registration-again");
    std::fs::create_dir(added_again.as_path())
        .expect("the registration a second worktree at one path gets");
    let second: WorkItem = worktree_removal_item(
        Path::new("/r/.git"),
        target.as_path(),
        added_again.as_path(),
    );
    assert_ne!(
        one.id(),
        second.id(),
        "a worktree added again at one path is a new removal"
    );
    remove(root.as_path());
    assert_eq!(one.id(), again.id(), "one worktree is one record");
    assert_ne!(one.id(), other.id(), "two worktrees are two records");
    assert_eq!(
        one.oid.len(),
        40,
        "the id keeps the shape every reader of a record requires: {}",
        one.oid
    );
    assert!(
        one.oid.as_bytes().iter().all(u8::is_ascii_hexdigit),
        "{}",
        one.oid
    );
    assert_eq!(
        one.branch_ref, WORKTREE_REMOVAL_REFERENCE,
        "the record says the removal is Git's own"
    );
    assert_eq!(
        one.parent,
        target.display().to_string(),
        "the record names the worktree to remove"
    );
    assert_eq!(
        one.repository,
        PathBuf::from("/r/.git"),
        "the record names the directory Git is started in, which outlives the merge"
    );
    assert_eq!(one.kind, WorkKind::SubvolumeDelete);
}

/// What:
///  A landing handed over after a Git command ran in the worktree is one removal,
///  and the queue holds one record for it.
/// Why:
///  The Git command writes the worktree's own index inside the registration,
///  which moves the registration's status-change time but not its inode,
///  birth time or dataset identity.
///  The record's name uses those stable facts and not the status-change time,
///  so the second hand-over finds the first record and writes none.
///  This is the state a service met on 2026-11-22 `git merge`,
///  `git status --short`,
///  `git reset --hard HEAD~1`
///  and the same merge again.
#[test]
fn a_second_landing_after_a_git_command_in_the_worktree_is_one_removal() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-second-landing");
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(
        removal_records_for(linked.common.as_path(), linked.worktree.as_path()).len(),
        1,
        "one landing is one removal"
    );
    let before: (i64, i64) = registration_change_time(registration.as_path());
    // The Git command the issue names, run where the issue ran it.
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &["status", "--short"],
    );
    let after: (i64, i64) = registration_change_time(registration.as_path());
    assert_ne!(
        before, after,
        "a Git command in the worktree moves the registration's status-change time: {before:?} then {after:?}"
    );
    let second: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let records: Vec<WorkItem> =
        removal_records_for(linked.common.as_path(), linked.worktree.as_path());
    assert_eq!(
        records.len(),
        1,
        "a second landing after a Git command is one removal, and the queue holds one record: {records:?}"
    );
    assert_eq!(
        first.id(),
        second.id(),
        "the two landings name the same record"
    );
    assert_eq!(
        second.parent,
        linked.worktree.display().to_string(),
        "the record names the worktree it was handed for"
    );
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &first, table.as_path()),
        Verdict::Done,
        "the one record removes the worktree"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    assert!(
        linked.repo_root().join("tracked.txt").is_file(),
        "nothing else of the repository went with it"
    );
    remove(linked.root.as_path());
}

/// What:
///  Two landings of one worktree with nothing between them are one removal.
/// Why:
///  This is the ordinary case the second landing's second record must not be read as:
///  a hand-over whose records are already beside the registration writes nothing there,
///  so the registration's status-change time stays and the second landing finds the first one's record under its name.
#[test]
fn two_landings_with_nothing_between_them_are_one_removal() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-two-landings");
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let between: (i64, i64) = registration_change_time(registration.as_path());
    let second: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let after: (i64, i64) = registration_change_time(registration.as_path());
    assert_eq!(
        first.id(),
        second.id(),
        "two sweeps of one landing are one removal: {} and {}",
        first.id(),
        second.id()
    );
    assert_eq!(
        removal_records_for(linked.common.as_path(), linked.worktree.as_path()).len(),
        1,
        "and the queue holds one record for it"
    );
    assert_eq!(
        between, after,
        "the second hand-over writes nothing beside the registration, so the name it computes is the first one's: {between:?} then {after:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  The removal records of one worktree in one queue state.
/// Why:
///  The controls count the record a hand-over writes without counting other kinds of work in the same folder.
fn removal_names_in(
    common: &Path,
    state: &str,
) -> Vec<String> {
    let directory: PathBuf = state_directory(work_of(common).as_path(), state);
    let Ok(listing) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("subvolume-delete-") {
            found.push(name);
        }
    }
    found.sort();
    return found;
}

/// What:
///  A removal waiting or being done is not recorded again,
///  and a done record counts only once its worktree is gone.
/// Why:
///  The hand-over asks for one removal of one worktree however often a sweep is tried again,
///  and a worktree still standing must not be swallowed by a finished record.
#[test]
fn a_removal_waiting_or_claimed_is_one_record_and_done_counts_only_when_gone() {
    let linked: Linked = a_repository_with_a_linked_worktree("one-removal-record-lifecycle");
    let common: PathBuf = linked.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "one removal waits"
    );
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the removal is claimed");
    assert_eq!(claimed.item.id(), first.id());
    let while_claimed: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(
        while_claimed.id(),
        first.id(),
        "a removal being done keeps its one record"
    );
    assert!(
        removal_names_in(common.as_path(), PENDING).is_empty(),
        "no second record waits while the first is claimed"
    );
    assert_eq!(
        removal_names_in(common.as_path(), CLAIMED).len(),
        1,
        "the one claimed record stands"
    );
    settle(work.as_path(), &claimed, DONE).expect("the removal settles done");
    assert_eq!(
        removal_names_in(common.as_path(), DONE).len(),
        1,
        "the one done record stands"
    );
    assert!(
        existing_removal_of_this_worktree(work.as_path(), &first).is_none(),
        "a done record does not count while its worktree still stands"
    );
    std::fs::remove_dir_all(linked.worktree.as_path()).expect("the worktree is gone");
    assert!(
        existing_removal_of_this_worktree(work.as_path(), &first).is_some(),
        "a done record counts once its worktree is gone"
    );
    assert!(
        removal_names_in(common.as_path(), RECOVERING).is_empty(),
        "nothing is left being recovered"
    );
    remove(linked.root.as_path());
}

/// What:
///  A done record of a removal whose folder still stands does not hide the next removal.
/// Why:
///  A removal can finish as done while its worktree stands,
///  and a later landing must still remove it.
#[test]
fn a_finished_record_does_not_hide_a_worktree_that_still_stands() {
    let linked: Linked = a_repository_with_a_linked_worktree("done-record-worktree-stands");
    let common: PathBuf = linked.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the removal is claimed");
    settle(work.as_path(), &claimed, DONE).expect("the removal settles done");
    assert!(linked.worktree.is_dir(), "the worktree still stands");
    let again: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(again.id(), first.id());
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "the later landing queues the removal again"
    );
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let claimed_again: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the queued removal is claimed");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &claimed_again.item, table.as_path()),
        Verdict::Done,
        "the worktree goes"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    remove(linked.root.as_path());
}

/// What:
///  A worktree kept because of an edit is removed when the edit is committed and the branch lands again.
/// Why:
///  The kept removal record must not swallow the later hand-over of the same worktree.
#[test]
fn a_worktree_kept_for_an_edit_goes_when_the_branch_lands_again_after_the_edit_commit() {
    let linked: Linked = a_repository_with_a_linked_worktree("kept-edit-then-committed");
    std::fs::write(linked.worktree.join("notes.txt"), b"my edit\n")
        .expect("an untracked edit Git keeps");
    let common: PathBuf = linked.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the removal is claimed");
    let kept: Verdict =
        delete_subvolume_of_with(Some(&git_context()), &claimed.item, table.as_path());
    assert!(
        matches!(kept, Verdict::Failed(_)),
        "Git keeps the edited worktree: {kept:?}"
    );
    assert!(linked.worktree.is_dir());
    settle(work.as_path(), &claimed, FAILED).expect("the kept removal settles failed");
    fixture_git(linked.worktree.as_path(), &["add", "--", "notes.txt"]);
    fixture_git(
        linked.worktree.as_path(),
        &["commit", "--quiet", "--message=commit the edit"],
    );
    let second: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(
        second.id(),
        first.id(),
        "the same worktree keeps its identity"
    );
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "the later landing queues the removal again"
    );
    let claimed_again: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the queued removal is claimed");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &claimed_again.item, table.as_path()),
        Verdict::Done,
        "the worktree goes"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    remove(linked.root.as_path());
}

/// What:
///  A worktree kept for a file goes at a later landing,
///  also when the record of the kept try was swept in between.
/// Why:
///  Failed records go after half an hour while the worktree stands.
///  What the kept try wrote down about itself must go with them,
///  or the later try takes a clean worktree for one a kill left half deleted and keeps it for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keep(linked); rm(failedRecord); rm(notes); handOver(linked); expect(deleteSubvolumeOf(claim())).toBe('done');
/// ```
#[test]
fn a_kept_worktree_goes_later_also_when_its_failed_record_was_swept() {
    let linked: Linked = a_repository_with_a_linked_worktree("kept-then-record-swept");
    let notes: PathBuf = linked.worktree.join("notes.txt");
    std::fs::write(notes.as_path(), b"my edit\n").expect("an untracked file Git keeps");
    let work: PathBuf = work_of(linked.common.as_path());
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the removal is claimed");
    let kept: Verdict =
        delete_subvolume_of_with(Some(&git_context()), &claimed.item, table.as_path());
    assert!(
        matches!(kept, Verdict::Failed(_)),
        "Git keeps the worktree with the file: {kept:?}"
    );
    settle(work.as_path(), &claimed, FAILED).expect("the kept removal settles failed");
    std::fs::remove_file(state_directory(work.as_path(), FAILED).join(first.id()))
        .expect("the sweep of failed records");
    std::fs::remove_file(notes.as_path()).expect("the person deletes the file");
    let _second: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let claimed_again: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the later removal is claimed");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &claimed_again.item, table.as_path()),
        Verdict::Done,
        "the clean worktree goes"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    remove(linked.root.as_path());
}

/// What:
///  Many hand-overs of one worktree while its removal waits leave one record.
/// Why:
///  A retried sweep examines the same worktree over and over and must not queue it again.
#[test]
fn many_hand_overs_while_a_removal_waits_leave_one_record() {
    let linked: Linked = a_repository_with_a_linked_worktree("many-hand-overs-one-record");
    let common: PathBuf = linked.common.clone();
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    for _attempt in 0..5 {
        let again: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
        assert_eq!(again.id(), first.id());
    }
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "one waiting removal is one record"
    );
    remove(linked.root.as_path());
}

/// What:
///  A hand-over reads only removal records whose file name carries the worktree's object name.
/// Why:
///  A queue with a few hundred waiting records must not open every one of them for each hand-over.
#[test]
fn a_hand_over_reads_only_records_whose_name_matches_its_worktree_identity() {
    let linked: Linked = a_repository_with_a_linked_worktree("hand-over-reads-matching-names");
    let common: PathBuf = linked.common.clone();
    for index in 0..300 {
        let item = WorkItem {
            kind: WorkKind::SubvolumeDelete,
            repository: common.clone(),
            git_dir: common.clone(),
            branch_ref: String::from(WORKTREE_REMOVAL_REFERENCE),
            oid: format!("{index:040x}"),
            parent: linked
                .root
                .join(format!("other-{index}"))
                .display()
                .to_string(),
            created: String::from("2026-12-25T08:00:00.000Z"),
            tries: 0,
            transport: false,
        };
        put_a_record(common.as_path(), PENDING, &item);
    }
    let _ = take_removal_record_reads();
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(
        take_removal_record_reads(),
        0,
        "no other waiting record is opened"
    );
    let _ = take_removal_record_reads();
    let again: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_eq!(again.id(), first.id());
    assert_eq!(
        take_removal_record_reads(),
        1,
        "the one record whose name matches is read"
    );
    remove(linked.root.as_path());
}

/// What:
///  A new worktree at the same path after a finished removal gets its own removal record.
/// Why:
///  This is what the older key protected by including the status-change time:
///  a finished record of the earlier worktree must not swallow the new one.
#[test]
fn a_new_worktree_at_the_same_path_gets_its_own_removal_after_the_first_is_done() {
    let linked: Linked = a_repository_with_a_linked_worktree("new-worktree-same-path-own-record");
    let common: PathBuf = linked.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let first: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &first, table.as_path()),
        Verdict::Done,
        "the first worktree is removed"
    );
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the first removal is claimed");
    settle(work.as_path(), &claimed, DONE).expect("the first removal settles done");
    assert!(!linked.worktree.exists(), "the first worktree is gone");
    fixture_git(
        linked.repo_root().as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "second",
            linked.worktree.to_str().expect("a fixture path"),
        ],
    );
    let second: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    assert_ne!(
        second.oid, first.oid,
        "the new worktree has its own identity"
    );
    assert_ne!(
        second.id(),
        first.id(),
        "the new worktree gets its own record"
    );
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "the new worktree's removal waits"
    );
    remove(linked.root.as_path());
}

/// What:
///  One fixture of a fresh managed clone whose removal is handed over.
/// Why:
///  The clone path is where a sweep used to write a new queue name at every hand-over,
///  so its records and its clone digest must come from a real registration,
///  lock and binding.
#[cfg(target_os = "linux")]
fn a_clone_ready_for_removal(name: &str) -> (RegisteredSlot, BindingRecord, Creation) {
    let one = a_registered_slot(name);
    let mut binding = record_naming(
        Phase::Filled,
        &one.slot,
        &one.registration,
        Some(one.pointer.clone()),
    );
    binding.repository = one.common.as_os_str().as_encoded_bytes().to_vec();
    binding.repository_identity = FolderIdentity::of_folder(&one.common).expect("common folder");
    binding.registration_identity =
        Some(FolderIdentity::of_folder(&one.registration).expect("registration"));
    std::fs::write(
        one.registration.join("locked"),
        lock_file_bytes(&binding.nonce),
    )
    .expect("managed lock");
    record_clone(&one.common, &one.slot, &binding).expect("fresh add");
    let creation = Creation::Clone(Box::new(binding.clone()));
    return (one, binding, creation);
}

/// What:
///  A managed clone's removal waiting or being done is one record,
///  and a later clone at the same path is another removal with its own record.
/// Why:
///  The clone binding digest holds the clone dataset's identifier and the transaction it was made in,
///  so retries of one clone share it and a new clone at the same path has another.
#[cfg(target_os = "linux")]
#[test]
fn a_clone_removal_is_recorded_once_and_a_later_clone_gets_its_own_record() {
    let (one, binding, creation) = a_clone_ready_for_removal("clone-removal-one-record");
    let common: PathBuf = one.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let told = |_: &GitContext, _: &Path| -> Result<(), String> {
        return Err(String::from("no service answers here"));
    };
    let first: WorkItem = hand_over_created_worktree(
        &git_context(),
        common.as_path(),
        one.slot.as_path(),
        one.registration.as_path(),
        None,
        &told,
        &creation,
    )
    .expect("handed over");
    assert_eq!(first.oid, clone_digest(&binding));
    assert_eq!(removal_names_in(common.as_path(), PENDING).len(), 1);
    let at_another_moment: WorkItem = WorkItem {
        created: String::from("2026-12-25T07:20:18.729Z"),
        ..first.clone()
    };
    assert_eq!(
        at_another_moment.id(),
        first.id(),
        "the hand-over moment is no part of the record's name"
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    let again: WorkItem = hand_over_created_worktree(
        &git_context(),
        common.as_path(),
        one.slot.as_path(),
        one.registration.as_path(),
        None,
        &told,
        &creation,
    )
    .expect("handed over again");
    assert_eq!(first.id(), again.id(), "one clone is one removal record");
    assert_eq!(removal_names_in(common.as_path(), PENDING).len(), 1);
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the clone removal is claimed");
    let while_claimed: WorkItem = hand_over_created_worktree(
        &git_context(),
        common.as_path(),
        one.slot.as_path(),
        one.registration.as_path(),
        None,
        &told,
        &creation,
    )
    .expect("handed over while claimed");
    assert_eq!(while_claimed.id(), first.id());
    assert!(
        removal_names_in(common.as_path(), PENDING).is_empty(),
        "no second record waits while the clone removal is claimed"
    );
    settle(work.as_path(), &claimed, DONE).expect("settled done");
    assert_eq!(removal_names_in(common.as_path(), DONE).len(), 1);
    assert!(
        existing_removal_of_this_worktree(work.as_path(), &first).is_none(),
        "a done clone record does not count while its folder still stands"
    );
    // A later clone at the same path has another binding and so another removal record.
    let mut later_binding = record_naming(
        Phase::Filled,
        &one.slot,
        &one.registration,
        Some(one.pointer.clone()),
    );
    later_binding.repository = common.as_os_str().as_encoded_bytes().to_vec();
    later_binding.repository_identity = FolderIdentity::of_folder(&common).expect("common folder");
    later_binding.registration_identity =
        Some(FolderIdentity::of_folder(&one.registration).expect("registration"));
    later_binding.clone_guid =
        Some(DatasetGuid::parse("4821193048571903103").expect("another clone guid"));
    let later_item = worktree_removal_item(
        common.as_path(),
        one.slot.as_path(),
        one.registration.as_path(),
    );
    let later_oid = clone_digest(&later_binding);
    assert_ne!(
        later_oid, first.oid,
        "another clone dataset is another identity"
    );
    assert_ne!(later_oid, clone_digest(&binding));
    let later = WorkItem {
        oid: later_oid,
        ..later_item
    };
    assert_ne!(
        later.id(),
        first.id(),
        "a new clone at the same path gets its own record"
    );
    std::fs::remove_dir_all(one.slot.as_path()).expect("the clone folder is gone");
    assert!(
        existing_removal_of_this_worktree(work.as_path(), &first).is_some(),
        "a done clone record counts once its folder is gone"
    );
    remove(one.root.as_path());
}

/// What:
///  Two hand-overs of one clone started together leave one record.
/// Why:
///  The identity-based queue name is the same for both,
///  so the exclusive publish lets one win and the other see it.
#[cfg(target_os = "linux")]
#[test]
fn two_hand_overs_of_one_clone_started_together_leave_one_record() {
    let (one, _binding, creation) = a_clone_ready_for_removal("clone-two-hand-overs");
    let common: PathBuf = one.common.clone();
    let barrier = std::sync::Barrier::new(2);
    let ids: Vec<String> = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..2 {
            let thread_common = common.clone();
            let thread_slot = one.slot.clone();
            let thread_registration = one.registration.clone();
            let thread_creation = creation.clone();
            let thread_barrier = &barrier;
            handles.push(scope.spawn(move || {
                let context = git_context();
                let told = |_: &GitContext, _: &Path| -> Result<(), String> {
                    return Err(String::from("no service answers here"));
                };
                let _met = std::sync::Barrier::wait(thread_barrier);
                return hand_over_created_worktree(
                    &context,
                    thread_common.as_path(),
                    thread_slot.as_path(),
                    thread_registration.as_path(),
                    None,
                    &told,
                    &thread_creation,
                )
                .expect("handed over")
                .id();
            }));
        }
        let mut ids: Vec<String> = Vec::new();
        for handle in handles {
            ids.push(handle.join().expect("hand-over thread"));
        }
        return ids;
    });
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], ids[1], "both hand-overs name the one record");
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "the queue holds one record"
    );
    remove(one.root.as_path());
}

/// What:
///  Old duplicate finished clone records still decode,
///  do not hide a clone whose folder still stands,
///  and count once its folder is gone.
/// Why:
///  A release before the identity-based name wrote one record per hand-over under names with the hand-over time;
///  those records already in `done` must do no harm and stand as other finished records do.
#[cfg(target_os = "linux")]
#[test]
fn old_duplicate_finished_clone_records_do_no_harm_and_count_only_when_the_folder_is_gone() {
    let (one, binding, creation) = a_clone_ready_for_removal("clone-old-duplicates");
    let common: PathBuf = one.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let oid: String = clone_digest(&binding);
    let done: PathBuf = state_directory(work.as_path(), DONE);
    std::fs::create_dir_all(done.as_path()).expect("done folder");
    let mut legacy_ids: Vec<String> = Vec::new();
    for created in ["2026-12-25T06:11:17.519Z", "2026-12-25T07:20:18.729Z"] {
        let item = WorkItem {
            kind: WorkKind::SubvolumeDelete,
            repository: common.clone(),
            git_dir: common.clone(),
            branch_ref: String::from(WORKTREE_REMOVAL_REFERENCE),
            oid: oid.clone(),
            parent: one.slot.display().to_string(),
            created: String::from(created),
            tries: 0,
            transport: false,
        };
        let legacy_id: String = item
            .id_before_the_worktree_identity()
            .expect("an old clone record name");
        assert_ne!(legacy_id, item.id());
        let line: String = item.encode().replace(
            format!("\"id\":\"{}\"", item.id()).as_str(),
            format!("\"id\":\"{legacy_id}\"").as_str(),
        );
        assert!(
            WorkItem::decode(line.as_str()).is_ok(),
            "an old record still decodes"
        );
        std::fs::write(done.join(legacy_id.as_str()), line).expect("old done record");
        legacy_ids.push(legacy_id);
    }
    let told = |_: &GitContext, _: &Path| -> Result<(), String> {
        return Err(String::from("no service answers here"));
    };
    let handed: WorkItem = hand_over_created_worktree(
        &git_context(),
        common.as_path(),
        one.slot.as_path(),
        one.registration.as_path(),
        None,
        &told,
        &creation,
    )
    .expect("handed over");
    assert_eq!(handed.oid, oid, "the old finished record names this clone");
    assert_eq!(handed.parent, one.slot.display().to_string());
    assert_eq!(
        removal_names_in(common.as_path(), PENDING).len(),
        1,
        "a finished record whose folder still stands does not hide the new removal"
    );
    assert_eq!(
        removal_names_in(common.as_path(), DONE).len(),
        2,
        "both old finished records stay as other finished records do"
    );
    // The old duplicate records also decode as records of one worktree, not as malformed work.
    for legacy in &legacy_ids {
        let text =
            std::fs::read_to_string(done.join(legacy.as_str())).expect("old done record reads");
        let read = WorkItem::decode(text.as_str()).expect("old done record decodes");
        assert_eq!(read.oid, oid);
        assert_eq!(read.parent, one.slot.display().to_string());
    }
    std::fs::remove_file(pending_record_path(common.as_path(), &handed).as_path())
        .expect("the new waiting record is gone for this check");
    std::fs::remove_dir_all(one.slot.as_path()).expect("the clone folder is gone");
    assert!(
        existing_removal_of_this_worktree(work.as_path(), &handed).is_some(),
        "an old finished record counts once its folder is gone"
    );
    remove(one.root.as_path());
}

/// What:
///  An old clone removal waiting under its hand-over-time name is still claimed and settled to done.
/// Why:
///  A record the earlier release queued carries the old name,
///  and a service of this release must run it as its own work rather than quarantine it as malformed.
#[cfg(target_os = "linux")]
#[test]
fn an_old_clone_removal_record_is_claimed_and_settled() {
    let (one, binding, _creation) = a_clone_ready_for_removal("clone-old-pending");
    let common: PathBuf = one.common.clone();
    let work: PathBuf = work_of(common.as_path());
    let item = WorkItem {
        kind: WorkKind::SubvolumeDelete,
        repository: common.clone(),
        git_dir: common.clone(),
        branch_ref: String::from(WORKTREE_REMOVAL_REFERENCE),
        oid: clone_digest(&binding),
        parent: one.slot.display().to_string(),
        created: String::from("2026-12-25T08:53:30.000Z"),
        tries: 0,
        transport: false,
    };
    let legacy_id: String = item
        .id_before_the_worktree_identity()
        .expect("an old clone record name");
    let line: String = item.encode().replace(
        format!("\"id\":\"{}\"", item.id()).as_str(),
        format!("\"id\":\"{legacy_id}\"").as_str(),
    );
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    let claimed_directory: PathBuf = state_directory(work.as_path(), CLAIMED);
    let done_directory: PathBuf = state_directory(work.as_path(), DONE);
    std::fs::create_dir_all(pending.as_path()).expect("pending folder");
    std::fs::create_dir_all(claimed_directory.as_path()).expect("claimed folder");
    std::fs::create_dir_all(done_directory.as_path()).expect("done folder");
    std::fs::write(pending.join(legacy_id.as_str()), line).expect("old pending record");
    let claimed: Claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("a claim is taken")
        .expect("the old record is claimed");
    assert_eq!(
        claimed.id, legacy_id,
        "the claim keeps the old record's name"
    );
    assert_eq!(claimed.item.oid, item.oid);
    settle(work.as_path(), &claimed, DONE).expect("the old record settles done");
    assert!(
        state_directory(work.as_path(), DONE)
            .join(legacy_id.as_str())
            .is_file()
    );
    remove(one.root.as_path());
}

/// What:
///  A handed-over record is written before the service is told,
///  and a wake that fails is not the hand-over's failure:
///  the worktree stands,
///  and the record outlives the command.
/// Why:
///  The record is the only thing that outlives the merge,
///  so a merge that wrote none would leave a worktree nothing ever removes.
#[test]
fn a_handed_over_worktree_is_recorded_before_it_is_told() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-hand-over-record");
    let woken: std::cell::RefCell<Vec<PathBuf>> = std::cell::RefCell::new(Vec::new());
    let told = |_context: &GitContext, git_dir: &Path| -> Result<(), String> {
        woken.borrow_mut().push(git_dir.to_path_buf());
        return Err(String::from("no service answers here"));
    };
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let item: WorkItem = hand_over_worktree_removal(
        &git_context(),
        linked.common.as_path(),
        linked.worktree.as_path(),
        registration.as_path(),
        None,
        &told,
    )
    .expect("handed over");
    assert_eq!(
        woken.borrow().clone(),
        vec![linked.common.clone()],
        "the service of the queue the record is in is told"
    );
    let pending: PathBuf = pending_record_path(linked.common.as_path(), &item);
    assert!(
        pending.is_file(),
        "the record outlives the command: {}",
        pending.display()
    );
    assert!(
        linked.worktree.is_dir(),
        "nothing here touches the worktree: Git's own read is its proof"
    );
    remove(linked.root.as_path());
}

/// What:
///  The warning a removal prints when the service that reads its record was not told names
///  the two commands that finish the removal,
///  each with the path the record names.
/// Why:
///  A person who misses the warning has only its words to learn from:
///  only `git commit` wakes the service that runs the record,
///  and `git worktree remove` of the same path removes the worktree now,
///  so a line that names neither,
///  or names one command with the path of another directory,
///  leaves them waiting or sends them to the wrong worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notWokenWarning(target, 'the service could not be reached') // one line naming `git commit`, `git worktree remove <target>`
/// ```
#[test]
fn the_warning_of_a_removal_the_service_was_not_told_names_both_commands_and_its_path() {
    let root: PathBuf = fixture("worktree-removal-not-woken-warning");
    let target: PathBuf = root.join(".claude").join("worktrees").join("x");
    let line: String = not_woken_warning(target.as_path(), "the service could not be reached");
    assert!(
        line.starts_with(
            format!(
                "the removal of {} is recorded and not woken (the service could not be reached). ",
                target.display()
            )
            .as_str()
        ),
        "the line says what happened to the removal, with the path it names: {line}"
    );
    assert!(
        line.contains("Your next `git commit` here finishes it"),
        "the line names the commit that finishes the removal: {line}"
    );
    assert!(
        line.contains(
            format!(
                "`git worktree remove -- {}` removes it now",
                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(target.as_os_str().as_encoded_bytes())
            )
            .as_str()
        ),
        "the line names the worktree the record names, so the command runs over that directory and no other: {line}"
    );
}

/// What:
///  The service's own call removes the worktree a record names,
///  with the registration,
///  its shadow pool and its files,
///  and a path that is gone is a finished record.
/// Why:
///  The removal happens after the merge ended,
/// so it is the service's call that must be complete,
///  and a worktree another attempt or a person already removed is nothing to remove.
#[test]
fn the_service_removes_the_worktree_a_record_names_and_a_gone_one_is_done() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-hand-over-service");
    let pool: PathBuf = pool_root_for(
        linked.common.as_path(),
        &linked.common.join("worktrees/topic"),
    );
    std::fs::create_dir_all(pool.join("member").join("objects"))
        .expect("a pool as a fill leaves it");
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let item: WorkItem = hand_over_worktree_removal(
        &git_context(),
        linked.common.as_path(),
        linked.worktree.as_path(),
        registration.as_path(),
        Some(linked.repo_root().as_path()),
        &|_: &GitContext, _: &Path| {
            return Ok(());
        },
    )
    .expect("handed over");
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "Git removes the worktree the record names"
    );
    assert!(!linked.worktree.exists(), "the worktree directory is gone");
    assert!(
        !linked.common.join("worktrees/topic").exists(),
        "and its registration with it"
    );
    assert!(!pool.exists(), "and the pool its commits filled");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "a path that is gone is nothing to remove"
    );
    assert!(
        kept_notice_texts(linked.common.as_path()).is_empty(),
        "a worktree that went is never named as one that stayed"
    );
    remove(linked.root.as_path());
}

/// What:
///  The service records each ignored entry of a handed-over worktree before Git removes it.
/// Why:
///  The owner's answer logs every ignored deletion,
///  and an ordinary worktree the service hands to Git deletes those entries with no other record.
#[test]
fn the_service_records_the_ignored_entries_before_git_removes_a_handed_over_worktree() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-delegated-deletions",
        ".env\n",
    );
    let secret: &[u8] = b"SECRET=1\n";
    std::fs::write(linked.repo_root().join(".env"), secret)
        .expect("the source worktree's ignored file");
    std::fs::write(linked.worktree.join(".env"), secret)
        .expect("the handed-over worktree's ignored file");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "Git removes the worktree the record names"
    );
    assert!(!linked.worktree.exists(), "the worktree directory is gone");
    let log: PathBuf = linked.common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let written: String = std::fs::read_to_string(log.as_path())
        .expect("the service names the ignored entries it handed to Git");
    assert!(
        written.contains("\"takes\":\".env\""),
        "the record names the ignored file Git deleted: {written}"
    );
    assert_eq!(
        written.lines().count(),
        1,
        "the delegated service removal writes one line for the one ignored entry: {written}"
    );
    remove(linked.root.as_path());
}

/// What:
///  The service writes the deletion record before Git refuses a dirty worktree,
///  and keeps Git's refusal and the files.
/// Why:
///  The record is evidence of intent before deletion,
///  not proof the command succeeded;
///  Git's own refusal and status stay unchanged.
#[test]
fn the_service_records_ignored_entries_before_git_refuses_a_dirty_worktree() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-delegated-dirty",
        ".env\n",
    );
    let secret: &[u8] = b"SECRET=1\n";
    std::fs::write(linked.repo_root().join(".env"), secret)
        .expect("the source worktree's ignored file");
    std::fs::write(linked.worktree.join(".env"), secret)
        .expect("the handed-over worktree's ignored file");
    let notes: PathBuf = linked.worktree.join("notes.txt");
    std::fs::write(notes.as_path(), b"what I was in the middle of\n")
        .expect("an untracked file Git refuses to delete");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("modified or untracked files")),
        "Git's own sentence is the refusal: {verdict:?}"
    );
    assert!(linked.worktree.is_dir(), "the worktree stays");
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the untracked file is still there"),
        b"what I was in the middle of\n"
    );
    let log: PathBuf = linked.common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let written: String =
        std::fs::read_to_string(log.as_path()).expect("the record is written before Git refuses");
    assert!(
        written.contains("\"takes\":\".env\""),
        "the record names the ignored entry the attempt would have deleted: {written}"
    );
    remove(linked.root.as_path());
}

/// What:
///  The creation record still exists but names another worktree when the service checks it.
/// Why:
///  The service must leave the checkout in place and its saved notice must say which proof failed.
#[test]
fn a_record_naming_another_path_keeps_the_worktree_and_explains_the_mismatch() {
    let linked: Linked = a_repository_with_a_linked_worktree("hand-over-mismatched-record");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());

    // What: change the file in place after the request, leaving the registration directory alone.
    // Why: a replaced registration would stop the service before the creation check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(common, "worktrees", "topic", addedRecordName), otherPath)
    // ```
    let marker: PathBuf = linked.common.join("worktrees").join("topic").join(
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME,
    );
    std::fs::write(&marker, b"some-other-worktree\n").expect("a mismatched creation record");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("could not verify its creation record")),
        "{verdict:?}"
    );
    assert!(linked.worktree.join("tracked.txt").is_file());
    assert_eq!(
        std::fs::read(marker).expect("the original evidence"),
        b"some-other-worktree\n"
    );
    let notices: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("worktree registration"), "{notices:?}");
    assert!(notices[0].contains("may be yours"), "{notices:?}");
    assert!(!notices[0].contains("nothing records"), "{notices:?}");
    remove(linked.root.as_path());
}

/// What:
///  A worktree Git would keep is refused with Git's own sentence,
///  and nothing of it is changed.
/// Why:
///  Git's reading of every tracked and untracked file of the worktree is the whole proof of the removal;
///  a person's edit or an untracked file is what it keeps,
///  and the sentence it answers is what a person reads.
#[test]
fn the_service_leaves_a_worktree_git_would_keep_and_says_whose_sentence_refused_it() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-hand-over-refused");
    let notes: PathBuf = linked.worktree.join("notes.txt");
    std::fs::write(notes.as_path(), b"what I was in the middle of\n")
        .expect("a file the person wrote");
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    let item: WorkItem = hand_over_worktree_removal(
        &git_context(),
        linked.common.as_path(),
        linked.worktree.as_path(),
        registration.as_path(),
        Some(linked.repo_root().as_path()),
        &|_: &GitContext, _: &Path| {
            return Ok(());
        },
    )
    .expect("handed over");
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    match &verdict {
        Verdict::Failed(words) => assert!(
            words.contains("modified or untracked files"),
            "Git's own sentence is the reason: {words}"
        ),
        other => panic!("Git refuses a worktree holding a file it would keep: {other:?}"),
    }
    assert!(linked.worktree.is_dir(), "the worktree stays");
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the file is still there"),
        b"what I was in the middle of\n"
    );
    remove(linked.root.as_path());
}

/// What:
///  A worktree whose registration cannot be read stays,
///  and the next command of the repository names it.
/// Why:
///  The service proves the registration again before it destroys anything,
///  and a removal whose record settles in `failed` is read by nothing afterwards:
///  the record of a kept worktree is the only thing left that speaks to the person.
///  The branch a notice usually names is in the registration's `HEAD`,
///  so a removal that cannot read the registration cannot name one either,
///  and what it names instead is the reading that failed.
///  A person told nothing reads a silent `failed` record as a worktree that may be gone
///  (issue 6355).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = handedOver(linked);
/// fs.rmSync(`${linked.common}/worktrees/topic`, { recursive: true }); // the person's own hand
/// expect(deleteSubvolumeOf(item).kind).toBe('failed');
/// expect(linked.worktree).toBeADirectory();
/// expect(keptNoticeTexts(linked.common)).toHaveLength(1); // and it says why the worktree stayed
/// ```
#[test]
fn the_service_names_a_worktree_whose_registration_cannot_be_read() {
    let linked: Linked =
        a_repository_with_a_linked_worktree("worktree-hand-over-registration-gone");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    std::fs::remove_dir_all(registration.as_path())
        .expect("a person removed the registration by hand");
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("cannot be resolved")),
        "the record fails and names the registration it could not read: {verdict:?}"
    );
    assert!(linked.worktree.is_dir(), "the worktree stays");
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "the person is told once: {texts:?}");
    assert!(
        texts[0].contains(linked.worktree.display().to_string().as_str()),
        "the notice names the worktree: {texts:?}"
    );
    assert!(
        texts[0].contains("cannot be resolved"),
        "and it gives the reading that failed as the reason: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A worktree a command added inside the handed-over one after the hand-over keeps the outer worktree,
///  with the nested worktree's edited and untracked files,
///  and the person reads why.
/// Why:
///  The sweep proved there was no worktree inside it,
///  and that proof was spent when the record was written.
///  The nested checkout sits under an ignored name,
///  which Git's own removal deletes without a word,
///  so the service removed the nested worktree's modified tracked file and its untracked file with the parent
///  (a review of the hand-over,
///  finding 3.2).
#[test]
fn the_service_keeps_a_worktree_another_worktree_was_added_inside_after_the_hand_over() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-nested",
        ".claude/\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.root.as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    // A command that adds a worktree inside this one finishes after the record was written and exits.
    let inside: PathBuf = linked.worktree.join(".claude/worktrees/b");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("utf8"),
        ],
    );
    let changed: PathBuf = inside.join("tracked.txt");
    std::fs::write(
        changed.as_path(),
        b"the person changed this in the nested worktree\n",
    )
    .expect("a tracked file the person changed there");
    let notes: PathBuf = inside.join("notes.txt");
    std::fs::write(notes.as_path(), b"work the person has not committed\n")
        .expect("an untracked file the person wrote there");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("another worktree this repository registers is inside it")),
        "the worktree that holds another one stays, and the reason names it: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(changed.as_path()).expect("the changed file is still there"),
        b"the person changed this in the nested worktree\n"
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the untracked file is still there"),
        b"work the person has not committed\n"
    );
    assert!(
        linked.worktree.is_dir(),
        "the worktree the merge landed stays"
    );
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "the person is told once: {texts:?}");
    assert!(
        texts[0].contains(linked.worktree.display().to_string().as_str()),
        "the notice names the worktree: {texts:?}"
    );
    assert!(
        texts[0].contains("refs/heads/topic"),
        "and the branch: {texts:?}"
    );
    assert!(
        texts[0].contains("another worktree this repository registers is inside it"),
        "and the reason: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  An ignored file written into the handed-over worktree after the hand-over keeps it,
///  and the person reads which file.
/// Why:
///  The sweep compared the worktree's ignored files with the one the merge ran in,
///  and that reading was spent before the record was written.
///  Git deletes what it ignores without a word,
///  so the service removed a file the person wrote in the window between the two steps
///  (a review of the hand-over,
///  finding 3.2).
#[test]
fn the_service_keeps_a_worktree_whose_ignored_file_was_written_after_the_hand_over() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-ignored",
        "*.log\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let written: PathBuf = linked.worktree.join("person.log");
    std::fs::write(
        written.as_path(),
        b"what the person wrote after the hand over\n",
    )
    .expect("an ignored file the person wrote");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("person.log")),
        "the worktree stays and the reason names the ignored file: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the ignored file is still there"),
        b"what the person wrote after the hand over\n"
    );
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "the person is told once: {texts:?}");
    assert!(
        texts[0].contains("person.log"),
        "the notice names the file: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A worktree whose ignored file the worktree the proof was made from holds with the same bytes is removed.
/// Why:
///   The proof that keeps a worktree must not keep every worktree:
///  a file both trees hold is state the repository already has,
///  and this is the positive control of the two controls above.
#[test]
fn the_service_removes_a_worktree_whose_ignored_file_the_compared_worktree_also_holds() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-ignored-same",
        "*.log\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let both: PathBuf = linked.worktree.join("build.log");
    std::fs::write(both.as_path(), b"the same words in both trees\n")
        .expect("an ignored file the add carried");
    std::fs::write(
        linked.repo_root().join("build.log").as_path(),
        b"the same words in both trees\n",
    )
    .expect("the source's copy");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert_eq!(
        verdict,
        Verdict::Done,
        "a copy the other tree also holds is nothing to lose"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    assert!(
        kept_notice_texts(linked.common.as_path()).is_empty(),
        "nothing was kept, so nothing is said: {}",
        linked.root.display()
    );
    remove(linked.root.as_path());
}

/// What:
///  A commit a reference lock holds after the hand-over is kept on a reference of the common Git directory
///  before the service removes the worktree.
/// Why:
///  The held commit lives on the worktree's own reference and in its own Git directory,
///  and the removal deletes both,
///  so the sweep kept what was held when it ran.
///  A batch that met a reference lock afterwards is held since,
///  and the service's removal deleted the last thing that named it
///  (a review of the hand-over,
///  finding 3.1).
#[test]
fn the_service_keeps_a_commit_held_after_the_hand_over_on_a_side_reference() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-hand-over-held-commit");
    // The branch's commit, so the worktree is one a `git worktree remove` would take.
    let tracked: PathBuf = linked.worktree.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked, edited in the worktree\n")
        .expect("a tracked file");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(tracked.as_path());
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &["add", "--", "tracked.txt"],
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &["commit", "--quiet", "--message=the branch's own work"],
    );
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    // The hold is recorded after the hand-over, as a commit whose branch move met a reference lock leaves it.
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    let tree: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
        linked.worktree.as_path(),
        &["rev-parse", "HEAD^{tree}"],
    );
    let held: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
        linked.worktree.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the held edit",
        ],
    );
    let reference: String = String::from("refs/worktree/cli-git-service/7");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &[
            "update-ref",
            "--no-deref",
            reference.as_str(),
            held.as_str(),
        ],
    );
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.common.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    let record: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held {
            seq: 7,
            journal: linked.root.join("journal"),
            repository: linked.worktree.clone(),
            common_dir: linked.common.clone(),
            git_dir: admin.clone(),
            reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/topic"),
            old: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
                linked.worktree.as_path(),
                &["rev-parse", "HEAD"],
            ),
            new: held.clone(),
            commits: vec![held.clone()],
            index: admin.join("index"),
            reflog: b"commit: the held edit".to_vec(),
            locks: vec![linked.common.join("refs/heads/topic.lock")],
            created: String::from("2026-01-01T00:00:00+00:00"),
        };
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::write(admin.as_path(), &record)
        .expect("the record of the hold");
    assert_eq!(
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
            linked.worktree.as_path(),
            &[
                "for-each-ref",
                "--contains",
                held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        reference,
        "nothing but the worktree's own reference names the held commit"
    );
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "the commit is kept, so the worktree may go"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    assert_eq!(
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
            linked.common.as_path(),
            &["rev-parse", "--verify", "refs/cli-git/kept/7"]
        )
        .trim(),
        held,
        "the commit the reference lock held is named by a reference no removal deletes"
    );
    // What: `std::process::Command::new` builds the fixture Git that prunes every unreachable object.
    // Why:  the claim is about what survives Git's own maintenance, so only that Git can prune.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).arg('-C').arg(common).args(['gc', '--quiet', '--prune=now']);
    // ```
    let mut prune: std::process::Command =
        std::process::Command::new(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    prune
        .arg("-C")
        .arg(linked.common.as_path())
        .args(["gc", "--quiet", "--prune=now"]);
    // What: `output_of_within_bound` runs the prune and ends it at `FIXTURE_GIT_BOUND`.
    // Why:  the prune has to finish before the question below, and a Git that never answers must fail here instead
    //  of holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pruned = outputOfWithinBound(prune, FIXTURE_GIT_BOUND);   // throws at the ceiling
    // ```
    let pruned: std::process::Output =
        output_of_within_bound(&mut prune, FIXTURE_GIT_BOUND).expect("Git can be asked to prune");
    assert!(pruned.status.success(), "the repository can be pruned");
    // What: `std::process::Command::new` builds the fixture Git that is asked whether an object is there.
    // Why:  the claim is about the object's survival in that Git, so only its own answer proves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).arg('-C').arg(common).args(['cat-file', '-e', held]);
    // ```
    let mut ask: std::process::Command =
        std::process::Command::new(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    ask.arg("-C")
        .arg(linked.common.as_path())
        .args(["cat-file", "-e", held.as_str()]);
    // What: `output_of_within_bound` runs the question and ends it at `FIXTURE_GIT_BOUND`.
    // Why:  the status it answered is the evidence, and a Git that never answers must fail here instead of holding
    //  the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = outputOfWithinBound(ask, FIXTURE_GIT_BOUND);   // throws at the ceiling
    // ```
    let answer: std::process::Output = output_of_within_bound(&mut ask, FIXTURE_GIT_BOUND)
        .expect("Git can be asked whether the commit is there");
    assert!(
        answer.status.success(),
        "the commit survives a prune that takes every unreachable object"
    );
    remove(linked.root.as_path());
}

/// What:
///  An unshown push failure recorded after the hand-over still reaches the person from the next command.
/// Why:
///  The removal deletes the worktree's own Git directory,
///  and the record of the failed push lives there.
///  The sweep took its copy before it wrote the record,
///  so the service's removal is where the copy is owed,
///  and without it a person never learns that a push failed.
#[test]
fn the_service_carries_a_push_failure_recorded_after_the_hand_over_to_the_person() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-hand-over-push-record");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    let commit: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(linked.worktree.as_path(), &["rev-parse", "HEAD"]);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::record_push_failure(
        admin.as_path(),
        "refs/heads/topic",
        commit.as_str(),
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome::Refused,
        "refused after the hand over",
    )
    .expect("a failed push nobody has seen yet, recorded after the hand over");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "Git removes the worktree the record names"
    );
    assert!(
        !admin.exists(),
        "the removal took the record's original with the Git directory"
    );
    // What the next command does with the removal this one made.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::settle_removals(linked.common.as_path());
    let texts: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::orphaned_push_failures(
            linked.common.as_path(),
            &whole_name,
        ),
    );
    assert!(
        texts
            .iter()
            .any(|text| return text.contains("refused after the hand over")),
        "the push failure recorded after the hand over is shown to the person: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A record of a removal whose worktree was removed and whose path a person added a worktree at again removes nothing,
///  and leaves the new worktree and its ignored files exactly as they are.
/// Why:
///  The record names a path,
///  and a path names whatever stands there when the service runs.
///  The README's own advice,
///  `git worktree remove` by hand,
///  is what makes this sequence ordinary:
///  a launcher that restarts a session adds a worktree at the path the earlier run used,
///  and the stale record removed that new worktree with everything Git ignores in it
///  (a review of the hand-over,
///  finding 3.3).
#[test]
fn a_record_of_a_removal_whose_worktree_is_gone_removes_nothing_at_the_path_it_named() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-reused-path",
        "*.log\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.root.as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    // The person takes the README's advice and removes the handed-over worktree by hand.
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.repo_root().as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            linked.worktree.to_str().expect("utf8"),
        ],
    );
    assert!(
        !linked.worktree.exists(),
        "the worktree the record names is gone"
    );
    // The next run of whatever launcher this is adds a worktree at the same path and writes ignored state there.
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.repo_root().as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "hotfix",
            linked.worktree.to_str().expect("utf8"),
        ],
    );
    let written: PathBuf = linked.worktree.join("build.log");
    std::fs::write(written.as_path(), b"the new worktree's own ignored state\n")
        .expect("an ignored file of the new worktree");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Skipped(words) if words.contains("nothing proves the worktree standing at") && words.contains(linked.worktree.display().to_string().as_str())),
        "the record's worktree is gone, and the one standing there now is nothing to it: {verdict:?}"
    );
    assert!(linked.worktree.is_dir(), "the new worktree stays");
    assert_eq!(
        std::fs::read(written.as_path()).expect("the ignored file is still there"),
        b"the new worktree's own ignored state\n"
    );
    remove(linked.root.as_path());
}

/// The work directory of one repository's queue.
fn work_of(common: &Path) -> PathBuf {
    return crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common);
}

/// Write a record into one state of the queue,
/// as a producer or a settled attempt leaves it.
fn put_a_record(
    common: &Path,
    state: &str,
    item: &WorkItem,
) {
    let directory: PathBuf = work_of(common).join(state);
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(directory.as_path())
        .expect("the state directory");
    std::fs::write(
        directory.join(item.id()).as_path(),
        item.encode().as_bytes(),
    )
    .expect("the record");
}

/// What:
///  Two equal readings of one registration's status-change time are one stamp,
///  and two readings that differ in the nanoseconds alone or in the seconds alone are a moved stamp.
/// Why:
///  A removal record's name is built from that stamp,
///  so a control that needs a second name asks this question of two readings.
///  It asks it of made-up readings only,
///  because the real reds it answers are two logs of 2026-12-08 whose panic prints two equal queue names and never the two
///  readings of the time:
///  what happened there is read from the name's own inputs and from the kernel's documented clock,
///  and this control is the one deterministic statement made about the comparison.
#[test]
fn a_status_change_time_that_reads_the_same_has_not_moved_and_one_that_differs_has() {
    // What: One made-up status change, in the two parts the kernel keeps it in.
    // Why: This control is about the comparison alone, so the value stands for no machine's clock and no file's stamp.
    let stamp: (i64, i64) = (1_700_000_000, 500_000_000);
    assert!(
        !the_status_change_stamp_moved(stamp, stamp),
        "one reading twice is one stamp, which is what a write inside one tick of the clock gives: {stamp:?}"
    );
    let later_nanoseconds: (i64, i64) = (stamp.0, stamp.1 + 1);
    assert!(
        the_status_change_stamp_moved(stamp, later_nanoseconds),
        "a reading whose nanoseconds differ alone is a moved stamp: {stamp:?} then {later_nanoseconds:?}"
    );
    let later_seconds: (i64, i64) = (stamp.0 + 1, stamp.1);
    assert!(
        the_status_change_stamp_moved(stamp, later_seconds),
        "a reading whose seconds differ alone is a moved stamp: {stamp:?} then {later_seconds:?}"
    );
}

/// What:
///  A record of a worktree removal whose name the hand-over did not compute still removes the worktree it names,
///  which is what makes the second record a look and no harm.
/// Why:
///  The service proves which worktree a record is about from the identity the hand-over writes beside the registration,
///  so the name a record was queued under decides nothing about whether the removal runs;
///  the name is the queue's idempotency key alone.
///  This is the issue's third arm,
///  another id after a file made inside the registration,
///  taken one step further to the removal it would have cost.
#[test]
fn a_record_named_by_another_computation_still_removes_its_worktree() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-another-name");
    let handed: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    // What: The registration's status-change time as the hand-over's own computation read it, taken here before this
    //       control writes anything inside the registration.
    // Why: The record's name was built from that reading, so it is the one every later reading is compared with, and the
    //      assertion below proves this reading is that one instead of assuming it.
    let named_from: (i64, i64) = registration_change_time(registration.as_path());
    assert_eq!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::removal_named_by(
            linked.worktree.as_path(),
            registration.as_path(),
        ),
        handed.oid,
        "the registration's status-change time read here ({named_from:?}) is the one the hand-over named the record from"
    );
    // What: A file made inside the registration stands for the status-change time it had at another moment, and the
    //       filesystem stamps that change from a clock the kernel documents as one that advances every jiffy, so a write
    //       landing in the tick of the hand-over's own last write there would leave the stamp as it was.
    // Why: This control needs a name the hand-over's own computation did not give. Two runs of 2026-12-08 printed two equal
    //      queue names, and a landing inside one tick is the reading of the key's own inputs that would explain it, which
    //      no kept line of either log shows. So it writes and reads, and while a reading is still the one the name was
    //      built from it waits the time the clock has already held that stamp still, which doubles with each pass, and
    //      writes again.
    let mut written: usize = 0;
    let mut moved_to: (i64, i64) = named_from;
    let begin: std::time::Instant = std::time::Instant::now();
    let mut pause: std::time::Duration = std::time::Duration::ZERO;
    while !the_status_change_stamp_moved(named_from, moved_to) {
        assert!(
            begin.elapsed() < THE_STAMP_HAS_THIS_LONG_TO_MOVE,
            "the registration's status-change time reads {moved_to:?} after {written} writes inside it, which is the reading the hand-over named the record from ({named_from:?}), so two computations would give one name; {THE_STAMP_HAS_THIS_LONG_TO_MOVE:?} passed without a reading that differs"
        );
        std::thread::sleep(pause);
        written += 1;
        std::fs::write(
            registration
                .join(format!("a-note-of-another-moment-{written}"))
                .as_path(),
            b"",
        )
        .expect("a file inside the registration moves its status-change time");
        moved_to = registration_change_time(registration.as_path());
        pause = begin.elapsed();
    }
    // What: `use ... as _` puts the `MetadataExt` methods in scope under no name of their own, so only the calls below use it.
    // Why: The device, the inode and the two status-change stamps are read here off the trait, not off `Metadata`.
    use std::os::unix::fs::MetadataExt as _;
    let stamp: std::fs::Metadata =
        std::fs::metadata(registration.as_path()).expect("the registration stands");
    // The bytes the release before this one computed: the path and the registration's device, inode and change time.
    let mut earlier_bytes: Vec<u8> =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::path_bytes(
            linked.worktree.as_path(),
        );
    earlier_bytes.extend_from_slice(stamp.dev().to_le_bytes().as_slice());
    earlier_bytes.extend_from_slice(stamp.ino().to_le_bytes().as_slice());
    earlier_bytes.extend_from_slice(stamp.ctime().to_le_bytes().as_slice());
    earlier_bytes.extend_from_slice(stamp.ctime_nsec().to_le_bytes().as_slice());
    // What: `..handed.clone()` copies every other field of the record and replaces the name it was queued under.
    // Why: Only the name is this control's subject; the record must otherwise be exactly the one the hand-over wrote.
    let earlier: WorkItem = WorkItem {
        oid: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
            crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(earlier_bytes.as_slice()).as_slice(),
        ),
        ..handed.clone()
    };
    assert_ne!(
        earlier.id(),
        handed.id(),
        "the two computations are two queue entries"
    );
    std::fs::remove_file(pending_record_path(linked.common.as_path(), &handed).as_path())
        .expect("the hand-over's own record gives way to the earlier name");
    put_a_record(linked.common.as_path(), PENDING, &earlier);
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &earlier, table.as_path()),
        Verdict::Done,
        "the name a record was queued under decides nothing about whether the removal runs"
    );
    assert!(
        !linked.worktree.exists(),
        "the worktree went with the record that named it"
    );
    assert!(
        linked.repo_root().join("tracked.txt").is_file(),
        "nothing else of the repository went with it"
    );
    remove(linked.root.as_path());
}

/// What:
///  A failed record filed under another kind's name cannot send a worktree removal back to the service.
/// Why:
///  The reader once opened every kind and accepted the removal inside it.
///  The service publishes each item at its own id,
///  which always starts with the kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(failedReview, removal.encode());
/// expect(requeueRemovalsAnEarlierReleaseRefused(common)).toEqual([]);
/// ```
#[test]
fn a_failed_review_name_cannot_requeue_a_removal() {
    let linked: Linked = a_repository_with_a_linked_worktree("a-review-is-not-a-removal");
    let removal: WorkItem = worktree_removal_item(
        linked.common.as_path(),
        linked.worktree.as_path(),
        linked.common.join("worktrees/topic").as_path(),
    );
    let review: WorkItem = WorkItem {
        kind: WorkKind::Review,
        ..removal.clone()
    };
    let failed = work_of(linked.common.as_path()).join("failed");
    put_a_record(linked.common.as_path(), "failed", &removal);
    let saved = failed.join(review.id());
    std::fs::rename(failed.join(removal.id()), &saved).expect("a review name over removal bytes");
    let before = std::fs::read(&saved).expect("the failed job");
    let said = requeue_removals_an_earlier_release_refused(linked.common.as_path());
    assert!(said.is_empty(), "a review name queued a removal: {said:?}");
    assert_eq!(std::fs::read(&saved).expect("the review stayed"), before);
    assert!(!pending_record_path(linked.common.as_path(), &removal).exists());
    assert!(!pending_record_path(linked.common.as_path(), &review).exists());
    remove(linked.root.as_path());
}

/// What:
///  A whole-worktree removal that a commit service of an earlier release refused is queued once more,
///  said on the command,
///  and never queued a third time.
/// Why:
///  The record carries the kind `subvolume-delete` and a digest in `oid`,
///  and a service of the release before this one reads that field as a subvolume number and fails the record.
///  Nothing reads `failed` again,
///  so the landed worktree would stay for ever with nothing said about it
///  (an audit of the release changeover,
///  finding 2).
#[test]
fn a_removal_an_earlier_service_refused_is_queued_once_more() {
    let linked: Linked =
        a_repository_with_a_linked_worktree("worktree-removal-refused-by-an-earlier-service");
    // What the release before this one left: the record it queued, with no identity beside the registration, settled in
    // `failed` by a service that read its `oid` as a subvolume number.
    let item: WorkItem = worktree_removal_item(
        linked.common.as_path(),
        linked.worktree.as_path(),
        linked.common.join("worktrees/topic").as_path(),
    );
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    put_a_record(linked.common.as_path(), "failed", &item);
    let said: Vec<String> = requeue_removals_an_earlier_release_refused(linked.common.as_path());
    assert_eq!(said.len(), 1, "the person is told once: {said:?}");
    assert!(
        said[0].contains(linked.worktree.display().to_string().as_str()),
        "the line names the worktree: {said:?}"
    );
    let queued: PathBuf = work_of(linked.common.as_path())
        .join("pending")
        .join(item.id());
    assert!(
        queued.is_file(),
        "the record is queued again: {}",
        queued.display()
    );
    assert!(
        !work_of(linked.common.as_path())
            .join("failed")
            .join(item.id())
            .exists(),
        "and it is no longer failed"
    );
    let again: WorkItem = WorkItem::decode(
        std::fs::read_to_string(queued.as_path())
            .expect("the queued record")
            .as_str(),
    )
    .expect("a record this release reads");
    assert_eq!(
        again.tries, 1,
        "the record says it has had the one attempt it was owed"
    );
    assert!(
        requeue_removals_an_earlier_release_refused(linked.common.as_path()).is_empty(),
        "a removal is queued once more once"
    );
    // What this release's service makes of it: the record of that release carries no identity and no worktree its ignored
    // files were compared with, so nothing proves them again, and the worktree is kept and named rather than removed in
    // silence.
    assert!(
        matches!(
            delete_subvolume_of_with(Some(&git_context()), &again, table.as_path()),
            Verdict::Failed(_)
        ),
        "a record an earlier release wrote is not re-proven, so it is kept"
    );
    assert!(
        linked.worktree.is_dir(),
        "the worktree the merge landed stays"
    );
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "and the person reads why: {texts:?}");
    assert!(
        texts[0].contains(linked.worktree.display().to_string().as_str()),
        "the notice names the worktree: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A refused removal whose worktree is already gone is not queued again,
///  and neither is a record that is not a whole-worktree removal.
/// Why:
///  Queuing work that has nothing left to do costs a service round and says nothing to anyone,
///  and a refused push is a record its own settlement already reported.
#[test]
fn a_refused_record_with_nothing_left_to_do_is_left_where_it_is() {
    let linked: Linked =
        a_repository_with_a_linked_worktree("worktree-removal-refused-nothing-to-do");
    let item: WorkItem = worktree_removal_item(
        linked.common.as_path(),
        linked.worktree.as_path(),
        linked.common.join("worktrees/topic").as_path(),
    );
    // The worktree the record named is gone, as a person removing it by hand leaves it.
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.repo_root().as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            linked.worktree.to_str().expect("utf8"),
        ],
    );
    put_a_record(linked.common.as_path(), "failed", &item);
    assert!(
        requeue_removals_an_earlier_release_refused(linked.common.as_path()).is_empty(),
        "a worktree that is gone is nothing to queue"
    );
    assert!(
        !work_of(linked.common.as_path())
            .join("pending")
            .join(item.id())
            .exists(),
        "nothing was queued"
    );
    remove(linked.root.as_path());
}

/// What:
///  A record of a kind or a version this release does not know stays queued for the release that wrote it.
/// Why:
///  The queue is shared by every release of this program for one Git directory,
///  and the changeover between two releases is a matter of hours here.
///  A consumer that settled a record it cannot read in `failed` took away work nothing reads again,
///  which is what an earlier release's service did to this release's removals
///  (an audit of the release changeover,
///  finding 2).
#[test]
fn a_record_of_a_later_release_is_left_queued_for_it() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-a-later-release");
    let work: PathBuf = work_of(linked.common.as_path());
    let tracked: String = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text(
        linked.repo_root().as_path(),
        &["rev-parse", "HEAD"],
    );
    // A record of a kind this build does not know, under an id whose shape it does.
    let unknown_kind: String = format!(
        "{{\"v\":1,\"tries\":0,\"kind\":\"a kind a later release added\",\"id\":\"review-{tracked}\",\"repository\":\"{}\",\"gitDir\":\"{}\",\"ref\":\"refs/heads/main\",\"oid\":\"{tracked}\",\"parent\":\"\",\"created\":\"2026-11-01T00:00:00.000Z\"}}\n",
        linked.repo_root().display(),
        linked.common.display()
    );
    let newer_version: String = format!(
        "{{\"v\":9,\"tries\":0,\"kind\":\"review\",\"id\":\"review-{tracked}\",\"repository\":\"{}\",\"gitDir\":\"{}\",\"ref\":\"refs/heads/main\",\"oid\":\"{tracked}\",\"parent\":\"\",\"created\":\"2026-11-01T00:00:00.000Z\"}}\n",
        linked.repo_root().display(),
        linked.common.display()
    );
    let by_kind: PathBuf = work.join("pending").join(format!("review-{tracked}"));
    std::fs::create_dir_all(by_kind.parent().expect("the pending directory"))
        .expect("the pending directory");
    // A claim is published into `claimed`, which a queue that has run has made. A queue whose producer never ran has none,
    // and an entry it holds is no different: this control makes the directories every state directory of a queue has.
    std::fs::create_dir_all(work.join("claimed")).expect("the claimed directory");
    std::fs::create_dir_all(work.join("failed")).expect("the failed directory");
    std::fs::create_dir_all(work.join("recovering")).expect("the recovering directory");
    std::fs::write(by_kind.as_path(), unknown_kind.as_bytes())
        .expect("a record of a kind this build does not know");
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read()
        )
        .expect("a claim finds nothing to take")
        .is_none(),
        "a kind this build does not know is no work of its own"
    );
    assert!(
        by_kind.is_file(),
        "the record is left for the release that wrote it"
    );
    assert!(
        !work
            .join("failed")
            .join(format!("review-{tracked}"))
            .exists(),
        "and it is not settled in failed"
    );
    std::fs::remove_file(by_kind.as_path()).expect("the kind control gives its name back");
    std::fs::write(by_kind.as_path(), newer_version.as_bytes())
        .expect("a record of a version this build does not know");
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read()
        )
        .expect("a claim finds nothing to take")
        .is_none(),
        "a version this build does not know is no work of its own"
    );
    assert!(
        by_kind.is_file(),
        "the record is left for the release that wrote it"
    );
    assert!(
        !work
            .join("failed")
            .join(format!("review-{tracked}"))
            .exists(),
        "and it is not settled in failed"
    );
    // A record that is no record at all is still settled where nothing reads it again.
    std::fs::write(by_kind.as_path(), b"this is not a record\n").expect("a file that is no record");
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read()
        )
        .expect("a claim finds nothing to take")
        .is_none(),
        "a file that is no record is no work"
    );
    assert!(
        work.join("failed")
            .join(format!("review-{tracked}"))
            .is_file(),
        "a file that is no record is settled in failed"
    );
    remove(linked.root.as_path());
}

/// What:
///  A removal a kill cut short is finished by the next attempt,
///  and one that a person's file would go with is kept and said.
/// Why:
///  Git deletes a worktree's files one by one,
///  so a service killed in the middle leaves tracked files gone while the registration and the ignored state stay,
///  and Git then reads that tree as changed and refuses it.
///  Without the record that says this removal began,
///  the next attempt settled the record as failed and the half-deleted worktree stayed for good,
///  with the command the notice promises failing on a `.git` that was not there
///  (an audit of the release changeover,
///  finding 3).
#[test]
fn a_removal_a_kill_cut_short_is_finished_by_the_next_attempt() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-killed");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    // The state a service killed inside `git worktree remove` leaves: the record of a begun removal, and the tracked
    // files Git had already deleted.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::record_begun(
        linked.common.as_path(),
        item.id().as_str(),
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(linked.worktree.as_path(), admin.as_path()).expect("the removal identity").as_str(),
    );
    std::fs::remove_file(linked.worktree.join("tracked.txt").as_path())
        .expect("a tracked file Git's own removal deleted before the kill");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, table.as_path()),
        Verdict::Done,
        "the next attempt finishes this program's own half-done removal"
    );
    assert!(!linked.worktree.exists(), "the worktree is gone");
    assert!(
        !linked
            .common
            .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::BEGUN_FOLDER)
            .join(item.id())
            .exists(),
        "and the record of the beginning goes with it"
    );
    remove(linked.root.as_path());
}

/// What:
///  A removal a kill cut short is not finished when the half-deleted worktree now holds a file Git would keep.
/// Why:
///  `--force` is what finishes the half-deleted tree,
///  and `--force` deletes what Git would keep:
///  a file the person wrote there after the kill keeps the worktree,
///  and the reason names the started removal.
#[test]
fn a_half_deleted_worktree_holding_a_persons_file_is_kept_and_said() {
    let linked: Linked = a_repository_with_a_linked_worktree("worktree-removal-killed-with-a-file");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::record_begun(
        linked.common.as_path(),
        item.id().as_str(),
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(linked.worktree.as_path(), admin.as_path()).expect("the removal identity").as_str(),
    );
    std::fs::remove_file(linked.worktree.join("tracked.txt").as_path())
        .expect("a tracked file Git's own removal deleted before the kill");
    let theirs: PathBuf = linked.worktree.join("notes.txt");
    std::fs::write(theirs.as_path(), b"what the person wrote after the kill\n")
        .expect("a file the person wrote there");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("began and a kill cut it short")),
        "the worktree stays and the reason names the started removal: {verdict:?}"
    );
    assert_eq!(
        std::fs::read(theirs.as_path()).expect("the file is still there"),
        b"what the person wrote after the kill\n"
    );
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "the person is told once: {texts:?}");
    assert!(
        texts[0].contains("began and a kill cut it short"),
        "the notice says why: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A removal whose own destroy of the renamed subvolume is refused leaves that destroy queued for a round,
///  and the round takes the directory once the reason is gone.
/// Why:
///  The record is written before the rename,
///  so a round of the commit service can claim it,
///  look while the directory still stands at its old name,
///  and settle the delete as done;
///  the removal then deletes the renamed directory itself
///  (`a_record_is_queued`).
///  That destroy can be refused for a reason that lasts:
///  a subvolume that holds another one is refused with `ENOTEMPTY`,
///  a mount without `user_subvol_rm_allowed` with `EPERM`,
///  a volume gone read-only with `EROFS`.
///  A removal that answered that refusal with nothing leaves the worktree's files under a name no record names,
///  which is room on this volume that nothing ever gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleTheQueuedDelete(DONE); subvolumeCreate(join(made, 'nested'));
/// await handOverWith(...);
/// expect(exists(hidden)).toBe(true);            // the rename happened: the files stand under the name the removal chose
/// expect(exists(pendingRecordPath(common, item))).toBe(true);  // and their delete waits for a round
/// destroyTheNestedSubvolume();                   // the reason the kernel refused is gone
/// expect(deleteSubvolumeOf(claimed.item)).toBe('done'); expect(exists(hidden)).toBe(false);
/// ```
#[test]
fn a_removal_whose_own_destroy_is_refused_leaves_the_delete_queued_for_a_round() {
    let Some((root, made)): Option<(PathBuf, PathBuf)> = made_subvolume("remove-refused-destroy")
    else {
        return;
    };
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let parent_path: PathBuf = made.parent().expect("parent").to_path_buf();
    let name: OsString = made.file_name().expect("name").to_os_string();
    let parent: File = open_root(parent_path.as_path()).expect("parent handle");
    let child: File = File::open(made.as_path()).expect("child handle");
    let id: u64 =
        subvolume_id(&child, made.as_path()).expect("the subvolume id the removal records");
    let item: WorkItem = removal_item(common.as_path(), parent_path.as_path(), id);
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record");
    let claimed: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("claim")
        .expect("the record is claimable");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle(
        work.as_path(),
        &claimed,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    )
    .expect("a round looked before the rename and settled a delete it found nothing for");
    // A subvolume inside the one being removed is a reason the kernel refuses its destroy, and one that lasts while it stands.
    let nested: PathBuf = made.join("nested");
    subvolume_create_at(nested.as_path()).expect("a subvolume inside the one being removed");
    hand_over_with(
        common.as_path(),
        &parent,
        parent_path.as_path(),
        name.as_os_str(),
        id,
        made.as_path(),
        std::ffi::OsStr::new("wt"),
        &NobodyTold,
    )
    .expect("handed over");
    let hidden: PathBuf = parent_path.join(deleting_name(id));
    assert!(
        hidden.is_dir(),
        "the rename happened, so the worktree's files stand under the name the removal chose: {}",
        hidden.display()
    );
    let pending: PathBuf = pending_record_path(common.as_path(), &item);
    assert!(
        pending.is_file(),
        "the removal leaves the delete it could not make queued for a round, so the files that stand at {} are deleted: {}",
        hidden.display(),
        pending.display()
    );
    // The reason the kernel refused is gone, and the queued delete takes the directory.
    let held: File = File::open(hidden.as_path()).expect("the renamed subvolume");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::snapshot_destroy_in(
        &held,
        OsStr::new("nested"),
        nested.as_path(),
    )
    .expect("the subvolume inside it is destroyed");
    let queued: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
            work.as_path(),
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("claim")
        .expect("the queued delete is claimable");
    assert_eq!(
        delete_subvolume_of(&queued.item),
        Verdict::Done,
        "the round's own delete takes it"
    );
    assert!(!hidden.exists(), "the worktree's files are gone with it");
    remove(root.as_path());
}

/// A failed removal record that is a named pipe is skipped at the bound,
/// so the command that offers an earlier release's refusals again ends instead of waiting for a writer (issue 6415).
#[test]
fn a_failed_record_that_is_a_named_pipe_is_answered_at_once() {
    let root: PathBuf = fixture("remove-failed-named-pipe");
    let common: PathBuf = root.join("common");
    let failed: PathBuf = state_directory(
        work_directory(common.as_path()).as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED,
    );
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(failed.as_path())
        .expect("the failed folder");
    let record: PathBuf = failed.join(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
            kind: WorkKind::SubvolumeDelete,
            repository: PathBuf::new(),
            git_dir: PathBuf::new(),
            branch_ref: String::from("refs/worktree/cli-git-service/worktree-remove"),
            oid: String::from("0123456789abcdef0123456789abcdef01234567"),
            parent: String::new(),
            created: String::new(),
            tries: 0,
            transport: false,
        }
        .id(),
    );
    crate::converting_the_main_checkout::subvolume_sync_attrs_fifo::make_fifo(
        record.as_path(),
        0o600,
    )
    .expect("a named pipe where a removal record goes");
    let inside: PathBuf = common.clone();
    let answered =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return requeue_removals_an_earlier_release_refused(inside.as_path());
        });
    let Some(said) = answered else {
        panic!("a failed record that is a named pipe held the command")
    };
    assert!(
        said.is_empty(),
        "a pipe is no removal this command offers again"
    );
    assert!(
        record.exists(),
        "and it is left where it is, for a person to look at"
    );
    remove(root.as_path());
}

/// What:
///  A second removal of one worktree that would say the same words finishes over the record the first one wrote.
/// Why:
///  The merge that handed the worktree over is over,
///  and a later merge records the same worktree again,
///  so one statement is written twice:
///  the record is the only thing a person reads about that worktree,
///  and one nobody has read yet is not replaced by its own words
///  (issue 6686:
///  a removal stopped over the `File exists` an existing record answered the publish with).
#[test]
fn a_second_removal_that_would_say_the_same_words_leaves_the_record_the_first_one_wrote() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-kept-twice",
        ".claude/\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.root.as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let inside: PathBuf = linked.worktree.join(".claude/worktrees/b");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("utf8"),
        ],
    );
    let first: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&first, Verdict::Failed(words) if words.contains("another worktree this repository registers is inside it")),
        "the worktree that holds another one stays, and the reason names it: {first:?}"
    );
    let written: PathBuf = the_record_of(&linked);
    // A second name of the record: the object that stands there stays reachable, so a write over it makes a second object.
    let also_named: PathBuf = linked.root.join("the-record-as-it-was");
    std::fs::hard_link(written.as_path(), also_named.as_path())
        .expect("a second name for the record");
    let second: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&second, Verdict::Failed(words) if words.contains("another worktree this repository registers is inside it")),
        "the second removal keeps it with the words it used the first time: {second:?}"
    );
    assert!(
        the_same_object(written.as_path(), also_named.as_path()),
        "the record the first removal wrote was not written over: {}",
        written.display()
    );
    let texts: Vec<String> = kept_notice_texts(linked.common.as_path());
    assert_eq!(texts.len(), 1, "one worktree is one line: {texts:?}");
    assert!(
        texts[0].contains("another worktree this repository registers is inside it"),
        "and the line still says what kept it: {texts:?}"
    );
    remove(linked.root.as_path());
}

/// What:
///  A second removal of one worktree that would say something else leaves the first record as it is.
/// Why:
///  What keeps a worktree changes between two removals,
///  and the record that stands is the words of the removal a person has not read yet:
///  the second removal's words are said in the service's own line,
///  and the record is not replaced by them.
#[test]
fn a_second_removal_that_would_say_something_else_leaves_the_first_record_as_it_is() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-kept-changed",
        ".claude/\n",
    );
    let item: WorkItem = handed_over(&linked, Some(linked.root.as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let inside: PathBuf = linked.worktree.join(".claude/worktrees/b");
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("utf8"),
        ],
    );
    let first: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&first, Verdict::Failed(words) if words.contains("another worktree this repository registers is inside it")),
        "the worktree that holds another one stays, and the reason names it: {first:?}"
    );
    let written: PathBuf = the_record_of(&linked);
    let before: Vec<u8> =
        std::fs::read(written.as_path()).expect("the record the first removal wrote");
    // The nested worktree goes and a file Git would keep appears, so the second removal is refused for another reason.
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        linked.repo_root().as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            inside.to_str().expect("utf8"),
        ],
    );
    std::fs::write(
        linked.worktree.join("notes.txt").as_path(),
        b"what the person was in the middle of\n",
    )
    .expect("a file the person wrote");
    let second: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&second, Verdict::Failed(words) if words.contains("Git refused to remove it")),
        "the second removal is kept by Git's own sentence: {second:?}"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the record"),
        before,
        "the record the first removal wrote is unchanged, and the second removal's words are not in it"
    );
    remove(linked.root.as_path());
}

//region The cache place a removal's own Git setup does not have to be the account's

/// What:
///  How many paths stood below each of the three folders a removal's writes are watched in:
///  the home the child was given,
///  the cache place the child was given,
///  and this account's own cache place,
///  which is where the wrapper records what it learned about the real Git.
/// Why:
///  The count is what the control compares either side of a removal,
///  so a figure that grew names a write the control handed no place for,
///  and three figures say which folder moved,
///  where one figure would not.
///  A name of an entry under the account's cache place is nothing this file may print,
///  so every message names the folder and its count alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Written = { home: number; cache: number; account: number };
/// ```
struct Written {
    /// What:
    ///  The `usize` count of every path below the home the child was given.
    ///  The sibling a reader might expect is `u64`,
    ///  which no `Vec::len` returns.
    /// Why:
    ///  `paths_below` answers a `Vec` and `len` is a `usize`,
    ///  so a count needs no conversion.
    home: usize,
    /// What:
    /// the count of every path below the cache place the child was given.
    /// Why:
    ///  the place the fixture hands its work is the one the wrapper is told to record in.
    cache: usize,
    /// What:
    /// the count of every path below this account's own cache place.
    /// Why:
    ///  a route that ignored both places the child named would still be seen here.
    account: usize,
}

/// What:
///  The three counts above,
///  read now,
///  for one window of a removal.
/// Why:
///  One reading either side of the removal is the whole measurement the control makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenBelow = (home, cache, account) => ({ home: pathsBelow(home, []).length, cache: pathsBelow(cache, []).length, account: pathsBelow(account, []).length });
/// ```
fn written_below(
    home: &Path,
    cache: &Path,
    account: &Path,
) -> Written {
    // What: the crate's one listing that walks with a stack, so a deep tree costs no call stack.
    // Why:  the account's cache place is made by another program and holds whatever depth it wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = pathsBelow(home, []); // sorted relative names, or none when the folder cannot be read
    // ```
    return Written {
        home: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::paths_below(home, &[]).len(),
        cache: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::paths_below(cache, &[]).len(),
        account: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::paths_below(account, &[]).len(),
    };
}

/// What:
///  A removal a control starts records nothing under the home and the cache place the control gave its child,
///  and nothing under this account's own cache place.
/// Why:
///  The removal resolves the Git it starts from the process's own environment when no caller hands it a setup,
///  and that Git's learning is recorded under `XDG_CACHE_HOME` or the home the process names:
///  a control that handed nothing wrote `git-system-config-<digest>` under the account's home cache,
///  which every session shares and which outlives the run (issue 6571;
///  `AGENTS.md`'s THR and HOM).
///  It is the guard of the whole route:
///  every other control of this file hands `git_context` to `delete_subvolume_of_with`,
///  and a control added without one writes the account's cache again unless this control fails.
///  The child's environment names a fixture folder for both places,
///  so a write it was not given a place for lands
///  where this control reads it,
///  and the account's own place is read as the net for a route that ignores both.
/// Gotcha:
///  The two readings of the account's place stand either side of the child,
///  so a wrapper of another session that learns a Git in that window moves the count too:
///  the assertion names the folder and the two counts,
///  and never a name of an entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('aRemoval...', () => {
///   const accountCache = cacheDirectory(process.env);
///   const home = fixture('removal-given-home'); const cache = fixture('removal-given-cache-home');
///   runTheBodyWithAnEnvironmentOfItsOwn(modulePath(), 'aRemoval...', [['HOME', home], ['XDG_CACHE_HOME', cache]], ['XDG_RUNTIME_DIR', 'DBUS_SESSION_BUS_ADDRESS'], () => {
///     const before = writtenBelow(env.HOME, env.XDG_CACHE_HOME, accountCache);
///     assert(deleteSubvolumeOfWith(gitContext(), item, emptyProcessTable) === 'Done');
///     const after = writtenBelow(env.HOME, env.XDG_CACHE_HOME, accountCache);
///     assert(after.home === before.home && after.cache === before.cache && after.account === before.account);
///   });
/// });
/// ```
#[test]
fn a_removal_a_control_starts_writes_nothing_into_the_home_or_the_cache_place_it_was_given() {
    // What: the cache place a process with this test process's environment records what it learns about real Git in.
    // Why:  the child's own environment names a fixture folder instead, so this account's place is read here, once,
    //       and the child is handed the path it must leave alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const accountCache = cacheDirectory(Object.entries(process.env));
    // ```
    let account_cache: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::cache_directory(
        std::env::vars_os().collect::<Vec<_>>().as_slice(),
    )
    .expect("this account's environment names a cache place");
    // What: the home and the cache place the child is given, each a folder of this test's fixtures.
    // Why:  a folder that exists and holds nothing is what makes "wrote nothing here" a count of zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const givenHome = fixture('removal-given-home'); const givenCache = fixture('removal-given-cache-home');
    // ```
    let given_home: PathBuf = fixture("removal-given-home");
    let given_cache: PathBuf = fixture("removal-given-cache-home");
    // What: the two variables the child's environment names, and the two session places it is told nothing of.
    // Why:  the environment belongs to the process, so a control that changes what it names runs its body in a child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = [['HOME', givenHome], ['XDG_CACHE_HOME', givenCache]]; const cleared = ['XDG_RUNTIME_DIR', 'DBUS_SESSION_BUS_ADDRESS'];
    // ```
    let named: [(&str, &std::ffi::OsStr); 2] = [
        ("HOME", given_home.as_os_str()),
        ("XDG_CACHE_HOME", given_cache.as_os_str()),
    ];
    let cleared: [&str; 2] = ["XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS"];
    // What: the body, run in a child of this test binary whose home and cache place are the two folders above.
    // Why:  the removal reads the variables of the process it runs in, so only a child of the control can name places
    //       this process's other tests never see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheBodyWithAnEnvironmentOfItsOwn(modulePath(), 'aRemoval...', named, cleared, () => { /* the body below */ });
    // ```
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_removal_a_control_starts_writes_nothing_into_the_home_or_the_cache_place_it_was_given",
        named.as_slice(),
        cleared.as_slice(),
        || {
            // What: the two places the child was given, read from its own environment so the control uses what arrived.
            // Why:  a name the child did not receive would make every count below read an empty path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const home = env.HOME; const cache = env.XDG_CACHE_HOME;
            // ```
            let home: PathBuf =
                PathBuf::from(std::env::var_os("HOME").expect("the home the child was given"));
            let cache: PathBuf = PathBuf::from(
                std::env::var_os("XDG_CACHE_HOME").expect("the cache place the child was given"),
            );
            let linked: Linked = a_repository_with_a_linked_worktree("removal-writes-no-cache");
            let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
            let table: PathBuf = an_empty_process_table(linked.root.as_path());
            // What: the three counts before the removal, and the removal's own verdict.
            // Why:  everything between the two readings is the removal, so a count that grew is the removal's write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const before = writtenBelow(home, cache, accountCache);
            // const verdict = deleteSubvolumeOfWith(gitContext(), item, table);
            // ```
            let before: Written =
                written_below(home.as_path(), cache.as_path(), account_cache.as_path());
            let verdict: Verdict =
                delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
            let after: Written =
                written_below(home.as_path(), cache.as_path(), account_cache.as_path());
            assert_eq!(
                verdict,
                Verdict::Done,
                "Git removes the worktree the record names, so the control measured a removal that ran"
            );
            assert_eq!(
                after.home, before.home,
                "the removal records nothing under the home the control gave it ({} paths there before and {} after)",
                before.home, after.home
            );
            assert_eq!(
                after.cache, before.cache,
                "the removal records nothing under the cache place the control gave it, because the setup it was handed names the fixture's own ({} paths there before and {} after)",
                before.cache, after.cache
            );
            assert_eq!(
                after.account,
                before.account,
                "the removal writes nothing under this account's own cache place, {}, which needs no care about the names of its entries ({} paths there before and {} after)",
                account_cache.display(),
                before.account,
                after.account
            );
            remove(linked.root.as_path());
        },
    );
}

//endregion

/// What:
///  The two directories a removal reads from a worktree's `.git` pointer file are the ones Git reads from it,
///  so a Git directory whose name ends in a space is that directory and its common directory.
/// Why:
///   Git removes only the carriage returns and line feeds at the file's end (`read_gitfile_raw`,
///  `setup.c`),
///   and a reader that trimmed the whitespace Git keeps named a directory that does not exist,
///   so a removal found no pool to empty into (issue 6411).
#[test]
fn a_pointer_names_the_git_directory_git_reads_from_it() {
    let root: PathBuf = fixture("hand-over-pointer-space");
    // What:     the root as the file system spells it, which is the spelling the pool reader resolves to.
    // Why:      the common directory is resolved before it is answered, so the expectation has to be resolved too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = realpathSync(root);
    // ```
    let real: PathBuf = std::fs::canonicalize(root.as_path()).expect("the fixture root resolves");
    // What:     the repository, its common Git directory, and a registration whose name ends in a space.
    // Why:      the space is the byte a whitespace trim takes and Git's reader keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = join(real, 'repository'); const common = join(repo, '.git'); const admin = join(common, 'worktrees/wt ');
    // ```
    let repo: PathBuf = real.join("repository");
    let common: PathBuf = repo.join(".git");
    let admin: PathBuf = common.join("worktrees/wt ");
    std::fs::create_dir_all(admin.as_path()).expect("a registration whose name ends in a space");
    std::fs::write(admin.join("commondir"), b"../..\n").expect("the registration's commondir");
    // What:     the worktree whose pointer names that registration, written as Git's writer writes it.
    // Why:      the pool reader reads Git's own file, so the fixture is Git's shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(real, 'worktree'); mkdirSync(worktree); writeFileSync(join(worktree, '.git'), `gitdir: ${admin}\n`);
    // ```
    let worktree: PathBuf = real.join("worktree");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()).as_bytes(),
    )
    .expect("the pointer Git writes");
    assert_eq!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_git_and_pool::the_pool_of(
            worktree.as_path()
        ),
        Some((common.clone(), admin.clone())),
        "the space at the end of the registration's name is part of the path Git names"
    );
    remove(root.as_path());
}

/// What:
///  A queued removal carries the ordinary path marker but a clone binding stands at the same slot.
/// Why:
///  The missing managed lock cannot let Git erase a mounted clone through its ordinary removal.
///  Use a real Git registration and the binding writer without a ZFS device.
#[cfg(target_os = "linux")]
#[test]
fn the_service_never_gives_a_bound_slot_to_ordinary_git_even_when_its_managed_lock_is_missing() {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
        binding_encoding::FolderIdentity,
        binding_words::Phase,
        fixture_zfs_binding_record::{publish_under, record_naming},
        registration_home::home_folder,
        slot_state_readings::{BindingReading, read_binding_reading},
    };

    let linked: Linked = a_repository_with_a_linked_worktree("keep-bound-after-handover");
    let admin: PathBuf = linked.common.join("worktrees/topic");
    let pointer: Vec<u8> = std::fs::read(linked.worktree.join(".git")).expect("a real Git pointer");

    // What: write the binding separately from the registration's ordinary creation marker.
    // Why: a second creation record must never let the service discard a clone by ordinary Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishBinding(common, 'topic', filledBinding(worktree, admin, pointer))
    // ```
    let mut binding = record_naming(Phase::Filled, &linked.worktree, &admin, Some(pointer));
    binding.repository = linked.common.as_os_str().as_encoded_bytes().to_vec();
    binding.repository_identity =
        FolderIdentity::of_folder(&linked.common).expect("repository identity");
    binding.registration_identity =
        Some(FolderIdentity::of_folder(&admin).expect("registration identity"));
    binding.clone_dataset = String::from("tank/monochromatic-git-worktree-clone-datasets/topic");
    publish_under(&linked.common, &binding, "topic");
    assert!(matches!(
        read_binding_reading(&home_folder(&linked.common), "topic"),
        BindingReading::Record(_)
    ));

    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains("ZFS clone")),
        "{verdict:?}"
    );
    assert!(linked.worktree.join("tracked.txt").exists());
    assert!(admin.join("gitdir").is_file());
    let notices: Vec<String> = kept_notice_texts(&linked.common);
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("ZFS clone"), "{notices:?}");
    remove(&linked.root);
}

/// What:
///  Give the service a clone's long queue key and an ordinary registration at the same path.
/// Why:
///  Even a newly written removal identity beside a replacement must never redirect a clone request to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(service({ ...job, oid: sha256OfEarlierBinding })).toKeep(replacement)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_service_never_spends_a_clone_request_on_an_ordinary_replacement() {
    let linked = a_repository_with_a_linked_worktree("keep-the-replacement");
    let mut item = handed_over(&linked, Some(linked.repo_root().as_path()));
    item.oid = String::from("5c18e4c28e3647cbee5582170a8f2c913b2d105cdef99d5c3cb4f9d08056eb20");
    let table = an_empty_process_table(&linked.root);
    let verdict = delete_subvolume_of_with(Some(&git_context()), &item, &table);
    assert!(
        matches!(&verdict, Verdict::Skipped(why) if why.contains("creation")),
        "{verdict:?}"
    );
    assert!(linked.worktree.join("tracked.txt").is_file());
    assert!(linked.common.join("worktrees/topic/gitdir").is_file());
}

/// What:
///  Land the same clone again after a failed service attempt.
/// Why:
///  The creation digest and the removal name remain stable across landings,
///  but the old failed record must not absorb a new request:
///  a refusal can pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await enqueueAfterRefusal(work, next); // same id, failed stays, a new pending record is written
/// expect(next.id).toEqual(first.id)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_later_landing_can_queue_the_same_clone_after_a_refusal() {
    let linked = a_repository_with_a_linked_worktree("retry-clone-on-second-landing");
    let admin = linked.common.join("worktrees/topic");
    let work = work_directory(&linked.common);
    let mut first = worktree_removal_item(&linked.common, &linked.worktree, &admin);
    first.oid = "7".repeat(64);
    first.created = String::from("2026-12-14T23:59:59.000Z");
    enqueue(&work, &first).expect("enqueue the first landing");
    let failed = state_directory(&work, FAILED).join(first.id());
    std::fs::rename(pending_record_path(&linked.common, &first), &failed)
        .expect("the service kept it");
    let mut next = first.clone();
    next.created = String::from("2026-12-15T00:00:01.000Z");
    enqueue_worktree_removal_again(&work, &next, true).expect("enqueue another landing");
    assert!(failed.is_file());
    let path = pending_record_path(&linked.common, &next);
    assert!(
        path.is_file(),
        "the later landing queues the same removal again after a refusal: {path:?}"
    );
    let on_disk =
        WorkItem::decode(&std::fs::read_to_string(&path).expect("pending")).expect("work item");
    assert_eq!(on_disk.oid, first.oid);
    assert_eq!(on_disk.id(), next.id());
    assert_eq!(first.id(), next.id());
}

/// What:
///  Complete the tracked-file scan while another Git makes an empty commit on a detached HEAD.
/// Why:
///  Every byte is still clean but only the worktree to be removed names the new commit.
///  Losing its registration would strand that commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkCloneContents(commitWhileClean)).toKeepTheCommit()
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_clean_clone_stays_when_its_detached_commit_arrives_during_the_content_proof() {
    use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::{
        TheSlotToCheck, TheSlotsCleanliness,
    };
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::managed_clone::check_clone_contents;
    use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
        fixture_git_commands::with_no_account_setting::git, git_text,
    };
    struct CommittingScan;
    impl TheSlotsCleanliness for CommittingScan {
        fn the_slot_is_clean(
            &self,
            places: &TheSlotToCheck<'_>,
        ) -> Result<(), CleanRefusal> {
            git(places.slot, &["checkout", "--quiet", "--detach", "HEAD"]);
            git(
                places.slot,
                &["commit", "--quiet", "--allow-empty", "--message=late"],
            );
            return Ok(());
        }
    }
    let linked = a_repository_with_a_linked_worktree("keep-late-detached-head");
    let admin = linked.common.join("worktrees/topic");
    let places = TheSlotToCheck {
        slot: &linked.worktree,
        registration: &admin,
        common_dir: &linked.common,
    };
    let reason = check_clone_contents(&git_context(), "topic", &places, &CommittingScan, false)
        .expect_err("a detached commit made during the scan must keep the clone");
    let head = git_text(&linked.worktree, &["rev-parse", "HEAD"]);
    assert!(reason.contains(&head[..12]), "{reason}");
    assert!(admin.join("gitdir").is_file());
}

/// The old service wrote the device and inode of each directory.
/// Exercise both of the old files through a retry on the new executable.
#[cfg(target_os = "linux")]
#[test]
fn a_removal_started_by_the_device_and_inode_release_can_finish_after_an_upgrade() {
    use std::os::unix::fs::MetadataExt as _;
    let linked = a_repository_with_a_linked_worktree("upgrade-removal-in-progress");
    let item = handed_over(&linked, Some(&linked.repo_root()));
    let table = an_empty_process_table(&linked.root);
    let admin = linked.common.join("worktrees/topic");
    let a = std::fs::metadata(&admin).expect("the old registration");
    let t = std::fs::metadata(&linked.worktree).expect("the old worktree");
    let legacy = format!("{}:{} {}:{}", a.dev(), a.ino(), t.dev(), t.ino());
    std::fs::write(
        admin.join("monochromatic-git-policy-cli-removal-identity"),
        format!("{legacy}\n"),
    )
    .expect("the previous release's queued identity");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::record_begun(
        &linked.common,
        &item.id(),
        &legacy,
    );
    std::fs::remove_file(linked.worktree.join("tracked.txt"))
        .expect("the old removal stopped after deleting a tracked file");
    assert_eq!(
        delete_subvolume_of_with(Some(&git_context()), &item, &table),
        Verdict::Done,
        "a matching older record still authorizes the same interrupted removal"
    );
    assert!(!linked.worktree.exists());
    remove(&linked.root);
}

/// Only the still-matching legacy pair can authorize an old request.
#[cfg(target_os = "linux")]
#[test]
fn an_upgrade_keeps_a_registration_whose_old_device_pair_names_another_worktree() {
    use std::os::unix::fs::MetadataExt as _;
    let linked = a_repository_with_a_linked_worktree("upgrade-removal-different-worktree");
    let item = handed_over(&linked, Some(&linked.repo_root()));
    let table = an_empty_process_table(&linked.root);
    let admin = linked.common.join("worktrees/topic");
    let a = std::fs::metadata(&admin).expect("the old registration");
    let other = std::fs::metadata(linked.repo_root()).expect("another root");
    let foreign = format!("{}:{} {}:{}\n", a.dev(), a.ino(), other.dev(), other.ino());
    let path = admin.join("monochromatic-git-policy-cli-removal-identity");
    std::fs::write(&path, foreign.as_bytes()).expect("a foreign queued identity");
    assert!(matches!(
        delete_subvolume_of_with(Some(&git_context()), &item, &table),
        Verdict::Skipped(_)
    ));
    assert!(linked.worktree.join("tracked.txt").is_file());
    assert_eq!(
        std::fs::read_to_string(&path).expect("the older record"),
        foreign
    );
    remove(&linked.root);
}

/// A second deletion record of one worktree skips the unchanged entries the first one already named,
/// and names the entries again when a person changed what the removal takes.
/// Why:
///  The first service attempt can leave the worktree where it is,
///  and a later attempt must still name a changed ignored entry while the unchanged shared record is not written twice.
#[test]
fn a_deletion_record_names_changed_entries_on_a_later_attempt_and_skips_an_unchanged_one() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-deletion-record-changed",
        ".env\n*.log\n",
    );
    let secret: &[u8] = b"SECRET=1\n";
    std::fs::write(linked.repo_root().join(".env"), secret)
        .expect("the source worktree's ignored file");
    std::fs::write(linked.worktree.join(".env"), secret).expect("the worktree's ignored file");
    let context: GitContext = git_context();
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    let log: PathBuf = linked.common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
        &item,
    );
    let first: String =
        std::fs::read_to_string(log.as_path()).expect("the first attempt names the ignored entry");
    let first_lines: Vec<&str> = first.lines().collect();
    assert_eq!(
        first_lines.len(),
        1,
        "the first attempt writes one line for one ignored entry: {first}"
    );
    let parsed: serde_json::Value =
        serde_json::from_str(first_lines[0]).expect("the ignored entry line is JSON");
    assert_eq!(parsed["takes"].as_str(), Some(".env"));
    assert_eq!(parsed["worktree"].as_str(), linked.worktree.to_str());
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
        &item,
    );
    let unchanged: String =
        std::fs::read_to_string(log.as_path()).expect("the deletion record still stands");
    assert_eq!(
        unchanged.lines().count(),
        1,
        "the same unchanged entries are not written again: {unchanged}"
    );
    std::fs::write(linked.worktree.join("new.log"), b"a later ignored entry\n")
        .expect("an ignored entry a person added later");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
        &item,
    );
    let changed: String =
        std::fs::read_to_string(log.as_path()).expect("the deletion record still stands");
    let changed_lines: Vec<&str> = changed.lines().collect();
    assert_eq!(
        changed_lines.len(),
        3,
        "the later attempt names the changed reading: {changed}"
    );
    for line in changed_lines {
        let changed_parsed: serde_json::Value =
            serde_json::from_str(line).expect("every deletion line is JSON");
        assert!(changed_parsed["takes"].is_string());
    }
    assert!(
        changed.contains("\"takes\":\"new.log\""),
        "the later attempt names the entry a person added: {changed}"
    );
    remove(linked.root.as_path());
}

/// What:
///  An ordinary typed removal and a new service work item log their own lines even for unchanged names.
/// Why:
///  Only a retry of the same service item may skip a duplicate;
///  another intent,
///  even with the same ignored entries,
///  must record that it took them.
#[test]
fn an_ordinary_removal_and_a_new_work_item_each_log_the_same_unchanged_entries() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-deletion-record-different-intent",
        ".env\n",
    );
    let secret: &[u8] = b"SECRET=1\n";
    std::fs::write(linked.repo_root().join(".env"), secret)
        .expect("the source worktree's ignored file");
    std::fs::write(linked.worktree.join(".env"), secret).expect("the worktree's ignored file");
    let context: GitContext = git_context();
    let admin: PathBuf = linked.common.join("worktrees").join("topic");
    let log: PathBuf = linked.common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
        &item,
    );
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
    );
    let after_typed: String =
        std::fs::read_to_string(log.as_path()).expect("the typed removal names the entries");
    assert_eq!(
        after_typed.lines().count(),
        2,
        "the ordinary typed removal logs the same names again: {after_typed}"
    );
    let mut later: WorkItem = item.clone();
    later.created = String::from("a later hand-over's creation time");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::record_the_entries_a_removal_takes_for_service_work(
        &context,
        linked.common.as_path(),
        admin.as_path(),
        linked.worktree.as_path(),
        &later,
    );
    let after_new: String =
        std::fs::read_to_string(log.as_path()).expect("the new work item names the entries");
    assert_eq!(
        after_new.lines().count(),
        3,
        "a new service work item logs the same names again: {after_new}"
    );
    for line in after_new.lines() {
        let parsed: serde_json::Value =
            serde_json::from_str(line).expect("every deletion line is JSON");
        assert_eq!(parsed["takes"].as_str(), Some(".env"));
    }
    remove(linked.root.as_path());
}

/// What:
///  A handed-over removal stays queued,
///  with the worktree standing and no kept notice,
///  wherever this service cannot see every program.
/// Why:
///  A container's table holds only the container's programs,
///  so it showed nobody in the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(deleteSubvolumeOfWith(git, item, containerTable).kind).toBe('leftForAServiceThatSees');
/// ```
fn assert_the_removal_waits(
    linked: &Linked,
    verdict: &Verdict,
) {
    assert!(
        matches!(verdict, Verdict::LeftForAServiceThatSees(_)),
        "the record stays for a service that can see: {verdict:?}"
    );
    assert!(linked.worktree.exists(), "the worktree stands");
    assert!(
        kept_notice_texts(linked.common.as_path()).is_empty(),
        "nothing was judged, so nothing is named kept"
    );
}

#[test]
fn a_service_in_another_user_namespace_leaves_a_handed_over_worktree_queued() {
    let linked: Linked = a_repository_with_a_linked_worktree("hand-over-another-namespace");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = linked.root.join("container-proc");
    std::fs::create_dir_all(table.join("self").join("ns")).expect("the namespace folder");
    std::os::unix::fs::symlink(
        "user:[4026532392]",
        table.join("self").join("ns").join("user"),
    )
    .expect("the link of another namespace");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert_the_removal_waits(&linked, &verdict);
    remove(linked.root.as_path());
}

#[test]
fn a_service_in_another_user_namespace_does_not_take_a_missing_folder_for_removed() {
    let linked: Linked = a_repository_with_a_linked_worktree("hand-over-unseen-folder");
    let mut item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    // A folder a container does not mount reads as gone.
    item.parent = linked.root.join("not-mounted-here").display().to_string();
    let table: PathBuf = linked.root.join("container-proc");
    let verdict: Verdict = delete_subvolume_of_with(Some(&git_context()), &item, table.as_path());
    assert!(
        matches!(verdict, Verdict::LeftForAServiceThatSees(_)),
        "{verdict:?}"
    );
    remove(linked.root.as_path());
}

#[test]
fn a_table_lost_during_the_second_look_leaves_a_handed_over_worktree_queued() {
    let linked: Linked = a_repository_with_a_linked_worktree("hand-over-table-lost");
    let item: WorkItem = handed_over(&linked, Some(linked.repo_root().as_path()));
    let table: PathBuf = an_empty_process_table(linked.root.as_path());
    let sight = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table(table.as_path());
    std::fs::remove_dir_all(table.as_path()).expect("the table goes after the question");
    let verdict: Verdict = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::remove_the_worktree_of(
        Some(&git_context()),
        &item,
        &sight,
    );
    assert_the_removal_waits(&linked, &verdict);
    remove(linked.root.as_path());
}

/// What:
///  A queued removal of a landed worktree compares with the checkout of the branch its landing record names,
///  whatever folder the hand-over wrote beside the registration.
/// Why:
///  The written folder can be any checkout an earlier command ran in (issue 7273),
///  and here it holds the ignored file while `main`'s checkout does not.
#[test]
fn a_queued_landing_is_compared_with_the_checkout_of_its_branch_and_not_the_written_folder() {
    let linked: Linked = a_repository_with_a_linked_worktree_and_ignore_rules(
        "worktree-hand-over-landed-on",
        "*.secret\n",
    );
    let repo: PathBuf = linked.repo_root();
    crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        repo.as_path(),
        &["branch", "-M", "main"],
    );
    std::fs::write(linked.worktree.join("draft.secret"), b"draft\n").expect("the ignored file");
    let written: PathBuf = linked.root.join("written");
    std::fs::create_dir(written.as_path()).expect("the written folder");
    std::fs::write(written.join("draft.secret"), b"draft\n").expect("the same bytes there");
    let registration: PathBuf = linked.common.join("worktrees").join("topic");
    // What: `RememberedKept { .. }` builds the landing record; `String::from` makes owned text.
    // Why:  it is what a landed sweep places in the registration before it hands a worktree over.
    let landing = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: linked.worktree.clone(),
        registration: registration.clone(),
        identity: String::from("1:2 3:4"),
        branch: String::from("refs/heads/topic"),
        destination: String::from("main"),
        tip: String::from("1111111111111111111111111111111111111111"),
        source_root: Some(written.clone()),
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        registration.as_path(),
        &landing,
    )
    .expect("the landing record");
    let item: WorkItem = handed_over(&linked, Some(written.as_path()));
    let table: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::an_empty_process_table(linked.root.as_path());
    let sight = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table(table.as_path());
    let verdict: Verdict = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::remove_the_worktree_of(
        Some(&git_context()),
        &item,
        &sight,
    );
    assert!(linked.worktree.is_dir(), "the worktree stays: {verdict:?}");
    let said: String = kept_notice_texts(linked.common.as_path()).join("\n");
    let named: String = format!(
        "{}, the checkout of main,",
        std::fs::canonicalize(repo.as_path())
            .expect("canonical")
            .display()
    );
    assert!(
        said.contains(named.as_str()),
        "the reason names the place: {said} / {verdict:?}"
    );
    remove(linked.root.as_path());
}
