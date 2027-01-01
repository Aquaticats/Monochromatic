//! Controls of the ordinary worktree's plain-folder hand-over:
//! the rename and the records,
//! the service's deletion,
//! a replaced folder kept and named,
//! the kills before the rename and in the middle of the deletion,
//! the wake failure that leaves today's removal to run,
//! and the fallback when the rename cannot be made.

use super::*;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::{
    leaving_records,
    record_a_leaving_with_owner,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leavings_a_command_queues_again::queue_the_leavings_a_record_no_longer_names;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    forget_destroy,
    record_destroy,
    record_leaving,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::pending_record_path;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::RemoveOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registration_of;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::hold;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    an_empty_process_table,
    remove,
};
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The record a wake was asked for,
///  and the answer the wake gave.
/// Why:
///  A control proves the wake was tried before it checks the fallback,
///  so a stub that never asks cannot pass.
struct RememberingTold {
    /// One common directory per wake call.
    told_of: RefCell<Vec<PathBuf>>,
    /// The wake's answer.
    answer: Result<(), String>,
}

impl ToldOfHandOver for RememberingTold {
    fn told(
        &self,
        common_dir: &Path,
    ) -> Result<(), String> {
        self.told_of.borrow_mut().push(common_dir.to_path_buf());
        return match &self.answer {
            Ok(()) => Ok(()),
            Err(reason) => Err(reason.clone()),
        };
    }
}

/// What:
///  A repository with one tracked file and an ignore rule,
///  and a clean plain linked worktree `topic`.
/// Why:
///  Every control needs the ordinary worktree the plain route accepts.
fn a_plain_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("an ignore rule");
    git(repo.as_path(), &["add", "--", "tracked.txt", ".gitignore"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let worktree: PathBuf = root.join("topic");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    age(worktree.join("tracked.txt").as_path());
    age(worktree.join(".gitignore").as_path());
    git(worktree.as_path(), &["update-index", "--refresh"]);
    return (root, repo, worktree);
}

/// What:
///  A held plain worktree of `repo`,
///  its registration,
///  and its canonical paths.
/// Why:
///  The hand-over needs the held parent descriptor and the identity the removal proved.
struct HeldPlain {
    /// Canonical common Git directory.
    common: PathBuf,
    /// Canonical worktree root.
    target: PathBuf,
    /// The registration of the worktree.
    registration: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration,
    /// The held descriptors and identities.
    held: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held,
}

/// Hold the plain worktree at `worktree` of `repo`.
fn hold_plain(
    repo: &Path,
    worktree: &Path,
) -> HeldPlain {
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let target: PathBuf = std::fs::canonicalize(worktree).expect("canonical worktree");
    let registration = registration_of(common.as_path(), target.as_path(), target.as_os_str())
        .expect("the worktree's registration");
    let held = hold(target.as_path(), &registration).expect("the held worktree");
    return HeldPlain {
        common,
        target,
        registration,
        held,
    };
}

/// Hand the held plain worktree over with the wake's answer given.
fn hand_over_held(
    held: &HeldPlain,
    told: &dyn ToldOfHandOver,
) -> Result<(), String> {
    let parent_path: &Path = held.target.parent().expect("a parent directory");
    let parent = open_root(parent_path).expect("the parent descriptor");
    return hand_over_plain_removal_with(
        held.common.as_path(),
        &parent,
        parent_path,
        held.target.file_name().expect("a worktree name"),
        &held.held.identity,
        Some(&held.held.admin_identity),
        held.target.as_path(),
        held.registration.id.as_os_str(),
        told,
    );
}

/// A hand-over that renames the folder,
/// writes both records and tells the service,
/// and a service delete that takes it and leaves nothing of the hidden name.
#[test]
fn a_plain_hand_over_renames_writes_the_records_and_the_service_deletes_the_folder() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-records");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    hand_over_held(&held, &told).expect("the plain worktree is handed over");
    let hidden: PathBuf = hidden_path_of(
        held.target.parent().expect("a parent directory"),
        &held.held.identity,
    );
    assert!(!held.target.exists(), "the person's path is gone");
    assert!(hidden.is_dir(), "the files stand under the hidden name");
    assert!(
        hidden.join("tracked.txt").is_file(),
        "the tracked file stands there"
    );
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        held.target.parent().expect("a parent directory"),
        &held.held.identity,
    )
    .expect("the item");
    assert_eq!(PathBuf::from(item.parent.as_str()), hidden);
    assert_eq!(item.branch_ref, PLAIN_WORKTREE_DELETE_REFERENCE);
    assert!(
        pending_record_path(held.common.as_path(), &item).is_file(),
        "the service has a record of the delete"
    );
    assert_eq!(
        leaving_records(held.common.as_path()).len(),
        1,
        "the leaving record stands until the next command proves the folder gone"
    );
    assert_eq!(told.told_of.borrow().len(), 1, "the service is told once");
    let table: PathBuf = an_empty_process_table(root.as_path());
    assert_eq!(
        delete_subvolume_of_with(None, &item, table.as_path()),
        Verdict::Done,
        "the service deletes the renamed folder"
    );
    assert!(!hidden.exists(), "the hidden folder is gone");
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("the record of a command that has ended");
    let again = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(!again.queued, "nothing is queued for a folder that is gone");
    assert!(
        again.said.is_empty(),
        "and nothing is said: {:?}",
        again.said
    );
    assert!(
        leaving_records(held.common.as_path()).is_empty(),
        "the leaving record goes with the folder"
    );
    remove(root.as_path());
}

/// A folder that takes the hidden name with another identity is left exactly as it is and named,
/// both by the service and by the next command.
#[test]
fn a_folder_with_another_identity_at_the_hidden_name_is_left_alone_and_named() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-replacement");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    hand_over_held(&held, &told).expect("the plain worktree is handed over");
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    let hidden: PathBuf = hidden_path_of(parent_path.as_path(), &held.held.identity);
    let moved: PathBuf = root.join("the-original");
    std::fs::rename(hidden.as_path(), moved.as_path()).expect("the original moved aside");
    std::fs::create_dir(hidden.as_path()).expect("another folder takes the name");
    let kept: PathBuf = hidden.join("kept.txt");
    std::fs::write(kept.as_path(), b"another folder's bytes\n").expect("the replacement's file");
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        parent_path.as_path(),
        &held.held.identity,
    )
    .expect("the item");
    let table: PathBuf = an_empty_process_table(root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(None, &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains(hidden.display().to_string().as_str())),
        "the replacement is left and the answer names it: {verdict:?}"
    );
    assert!(kept.is_file(), "the replacement and its file are untouched");
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("a leaving record whose command is gone");
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(
        answer
            .said
            .iter()
            .any(|line| return line.contains(hidden.display().to_string().as_str())),
        "the next command names the folder it left alone: {:?}",
        answer.said
    );
    assert!(!answer.queued, "it queues no delete of another folder");
    assert!(kept.is_file(), "the replacement is still untouched");
    assert!(
        moved.is_dir(),
        "the original folder stays where the control moved it"
    );
    remove(root.as_path());
}

/// What:
///  A record whose device number has changed since is still carried out,
///  both by the next command's look at the leaving and by the service's delete.
/// Why:
///  A file system without a disk device of its own can give the same folder another device number at the next mount,
///  while its inode and birth time still name the folder the removal renamed aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = { ...identity, device: identity.device + 1 };
/// handOver(before); expect(queueTheLeavings(common).queued).toBe(true); expect(deleteSubvolumeOf(item)).toBe('done');
/// ```
#[test]
fn a_record_whose_device_number_changed_since_is_still_carried_out() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-device-changed");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    // What:     the identity the record carries from before the folder got another device number.
    // Why:      only the device number differs from the folder that stands here now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = { ...held.identity, device: held.identity.device + 1 };
    // ```
    let before: ObjectId = ObjectId {
        device: held.held.identity.device.wrapping_add(1),
        ..held.held.identity
    };
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    let parent: File = open_root(parent_path.as_path()).expect("the parent descriptor");
    hand_over_plain_removal_with(
        held.common.as_path(),
        &parent,
        parent_path.as_path(),
        held.target.file_name().expect("a worktree name"),
        &before,
        Some(&held.held.admin_identity),
        held.target.as_path(),
        held.registration.id.as_os_str(),
        &told,
    )
    .expect("the plain worktree is handed over");
    let item: WorkItem =
        plain_folder_item(held.common.as_path(), parent_path.as_path(), &before).expect("the item");
    let hidden: PathBuf = PathBuf::from(item.parent.as_str());
    assert!(hidden.is_dir(), "the folder is renamed to the hidden name");
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("the leaving record of a command that has ended");
    let pending: PathBuf = pending_record_path(held.common.as_path(), &item);
    std::fs::remove_file(pending.as_path())
        .expect("the earlier delete was settled before the folder stood there");
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(
        answer.queued,
        "the next command queues the delete of the same folder: {:?}",
        answer.said
    );
    assert!(
        answer.said.is_empty(),
        "and says nothing about it: {:?}",
        answer.said
    );
    let queued: WorkItem = WorkItem::decode(
        std::fs::read_to_string(pending.as_path())
            .expect("the queued record")
            .as_str(),
    )
    .expect("a readable record");
    let table: PathBuf = an_empty_process_table(root.as_path());
    assert_eq!(
        delete_subvolume_of_with(None, &queued, table.as_path()),
        Verdict::Done,
        "the service deletes the folder whose device number has changed"
    );
    assert!(!hidden.exists(), "the hidden folder is gone");
    remove(root.as_path());
}

/// What:
///  A replacement at the hidden name with the same inode number and another birth time is left alone and named,
///  both by the service and by the next command.
/// Why:
///  An inode number can be reused by another folder,
///  so the birth time is what tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const other = { ...actual, birth: [actual.birth[0] + 1, actual.birth[1]] };
/// expect(deleteSubvolumeOf(itemWith(other))).toBe('failed'); expect(queueTheLeavings(common).queued).toBe(false);
/// ```
#[test]
fn a_replacement_with_the_same_inode_and_another_birth_time_is_left_alone_and_named() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-same-inode-birth");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    hand_over_held(&held, &told).expect("the plain worktree is handed over");
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    let hidden: PathBuf = hidden_path_of(parent_path.as_path(), &held.held.identity);
    let moved: PathBuf = root.join("the-original");
    std::fs::rename(hidden.as_path(), moved.as_path()).expect("the original moved aside");
    std::fs::create_dir(hidden.as_path()).expect("another folder takes the name");
    let kept: PathBuf = hidden.join("kept.txt");
    std::fs::write(kept.as_path(), b"another folder's bytes\n").expect("the replacement's file");
    let replacement: File = open_root(hidden.as_path()).expect("the replacement opens");
    let actual: ObjectId = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&replacement)
        .expect("the replacement's identity");
    // What:     the same inode number with a later birth time, which is another folder.
    // Why:      the record must not delete the replacement even though its inode number is the one recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const other = { ...actual, birth: [actual.birth[0] + 1, actual.birth[1]] };
    // ```
    let other_birth: ObjectId = ObjectId {
        birth: Some(match actual.birth {
            Some((seconds, nanos)) => (seconds + 1, nanos),
            None => (1, 0),
        }),
        ..actual
    };
    let mut item: WorkItem =
        plain_folder_item(held.common.as_path(), parent_path.as_path(), &other_birth)
            .expect("the item");
    item.parent = hidden.display().to_string();
    let table: PathBuf = an_empty_process_table(root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(None, &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Failed(words) if words.contains(hidden.display().to_string().as_str())),
        "the replacement is left and the answer names it: {verdict:?}"
    );
    assert!(kept.is_file(), "the replacement and its file are untouched");
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("a leaving record whose command is gone");
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(
        answer
            .said
            .iter()
            .any(|line| return line.contains(hidden.display().to_string().as_str())),
        "the next command names the folder it left alone: {:?}",
        answer.said
    );
    assert!(!answer.queued, "it queues no delete of another folder");
    assert!(kept.is_file(), "the replacement is still untouched");
    assert!(
        moved.is_dir(),
        "the original folder stays where the control moved it"
    );
    remove(root.as_path());
}

/// What:
///  An unreadable record of a plain folder is not called a subvolume and gives no btrfs command.
/// Why:
///  The record cannot be read,
///  so its kind is unknown and the advice must not send a person to a subvolume delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// corrupt(record); const answer = queueTheLeavings(common);
/// expect(answer.said[0]).not.toContain('subvolume'); expect(answer.said[0]).not.toContain('btrfs subvolume delete');
/// ```
#[test]
fn an_unreadable_record_of_a_plain_folder_is_not_called_a_subvolume() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-unreadable-record");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    hand_over_held(&held, &told).expect("the plain worktree is handed over");
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        parent_path.as_path(),
        &held.held.identity,
    )
    .expect("the item");
    let hidden: PathBuf = PathBuf::from(item.parent.as_str());
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("the leaving record of a command that has ended");
    let records: Vec<(String, PathBuf)> = leaving_records(held.common.as_path());
    assert_eq!(records.len(), 1, "one leaving record stands: {records:?}");
    std::fs::write(
        records[0].1.as_path(),
        b"this file is no record of a leaving\n",
    )
    .expect("the record is overwritten with bytes no reader can use");
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert_eq!(
        answer.said.len(),
        1,
        "the unreadable record is answered once: {:?}",
        answer.said
    );
    let words: &str = answer.said[0].as_str();
    assert!(words.contains("cannot be used"), "it says why: {words}");
    assert!(
        !words.contains("renamed subvolume"),
        "it does not call it a subvolume: {words}"
    );
    assert!(
        !words.contains("btrfs subvolume delete"),
        "it gives no subvolume command: {words}"
    );
    assert!(hidden.is_dir(), "the folder is left exactly as it is");
    remove(root.as_path());
}

/// A kill between the record and the rename leaves the whole worktree and its registration,
/// and the next command drops the record that names a hidden folder that does not exist.
#[test]
fn a_kill_between_the_record_and_the_rename_leaves_the_whole_worktree() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-kill-before-rename");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        parent_path.as_path(),
        &held.held.identity,
    )
    .expect("the item");
    let hidden: PathBuf = PathBuf::from(item.parent.as_str());
    record_destroy(
        held.common.as_path(),
        held.registration.id.as_os_str(),
        &held.held.admin_identity,
        held.target.as_path(),
    )
    .expect("the destroy record");
    record_leaving(
        held.common.as_path(),
        held.registration.id.as_os_str(),
        hidden.as_path(),
    );
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("the leaving record a killed command left");
    let problems: Vec<String> = finish_interrupted_destroys(held.common.as_path());
    assert!(problems.is_empty(), "nothing to report: {problems:?}");
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(
        !answer.queued,
        "the hidden path does not exist to be queued"
    );
    assert!(answer.said.is_empty(), "nothing to say: {:?}", answer.said);
    assert!(
        held.target.is_dir(),
        "the whole worktree stands in its place"
    );
    assert!(
        held.target.join("tracked.txt").is_file(),
        "with its files still there"
    );
    assert!(
        repo.join(".git/worktrees/topic").is_dir(),
        "and its registration still stands"
    );
    assert!(
        !pending_record_path(held.common.as_path(), &item).is_file(),
        "no delete is queued for a path that was never renamed"
    );
    assert!(
        leaving_records(held.common.as_path()).is_empty(),
        "the leaving record is dropped as naming nothing"
    );
    remove(root.as_path());
}

/// A deletion cut short after some entries went is queued again by the next command
/// and the service deletes the remainder from the folder whose identity the record names.
#[test]
fn a_deletion_cut_short_is_queued_again_by_the_next_command_and_the_service_finishes_it() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-cut-deletion");
    std::fs::create_dir_all(worktree.join("ignored").as_path()).expect("an ignored folder");
    std::fs::write(worktree.join("ignored/one.txt").as_path(), b"one\n").expect("an ignored file");
    std::fs::write(worktree.join("ignored/two.txt").as_path(), b"two\n")
        .expect("another ignored file");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Ok(()),
    };
    hand_over_held(&held, &told).expect("the plain worktree is handed over");
    let parent_path: PathBuf = held
        .target
        .parent()
        .expect("a parent directory")
        .to_path_buf();
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        parent_path.as_path(),
        &held.held.identity,
    )
    .expect("the item");
    let hidden: PathBuf = PathBuf::from(item.parent.as_str());
    std::fs::remove_file(hidden.join("tracked.txt").as_path())
        .expect("one entry a killed deletion already took");
    record_a_leaving_with_owner(held.common.as_path(), &item, Some("1:ended"))
        .expect("the leaving record of a killed command");
    // The queue record was settled before the cut, so the next command is what notices the folder still stands.
    let pending: PathBuf = pending_record_path(held.common.as_path(), &item);
    let _gone: std::io::Result<()> = std::fs::remove_file(pending.as_path());
    let answer = queue_the_leavings_a_record_no_longer_names(held.common.as_path());
    assert!(
        answer.queued,
        "the next command queues the remainder: {:?}",
        answer.said
    );
    let queued: WorkItem = WorkItem::decode(
        std::fs::read_to_string(pending.as_path())
            .expect("the queued record")
            .as_str(),
    )
    .expect("a readable record");
    let table: PathBuf = an_empty_process_table(root.as_path());
    assert_eq!(
        delete_subvolume_of_with(None, &queued, table.as_path()),
        Verdict::Done,
        "the service finishes the remainder"
    );
    assert!(!hidden.exists(), "no entry of the folder remains");
    remove(root.as_path());
}

/// A wake that cannot be made renames the folder back and leaves today's removal running here.
#[test]
fn a_wake_that_fails_puts_the_folder_back_and_leaves_no_record() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-wake-fails");
    let held: HeldPlain = hold_plain(repo.as_path(), worktree.as_path());
    let told: RememberingTold = RememberingTold {
        told_of: RefCell::new(Vec::new()),
        answer: Err(String::from(
            "no commit service can be started from this session",
        )),
    };
    let answer = hand_over_held(&held, &told);
    assert!(
        answer.is_err(),
        "the hand-over answers why it did not stand"
    );
    assert_eq!(
        told.told_of.borrow().len(),
        1,
        "the removal tried to wake the service before falling back"
    );
    assert!(
        held.target.is_dir(),
        "the folder is back at the person's path"
    );
    let hidden: PathBuf = hidden_path_of(
        held.target.parent().expect("a parent directory"),
        &held.held.identity,
    );
    assert!(!hidden.exists(), "nothing stands under the hidden name");
    let item: WorkItem = plain_folder_item(
        held.common.as_path(),
        held.target.parent().expect("a parent directory"),
        &held.held.identity,
    )
    .expect("the item");
    assert!(
        !pending_record_path(held.common.as_path(), &item).is_file(),
        "no delete record is left"
    );
    assert!(
        leaving_records(held.common.as_path()).is_empty(),
        "no leaving record is left"
    );
    forget_destroy(held.common.as_path(), held.registration.id.as_os_str());
    remove(root.as_path());
}

/// What:
///  A stand-in removal whose plain hand-over cannot rename the folder.
/// Why:
///  The fallback is the same path a real rename refusal takes,
///  and the stand-in lets the control name that refusal without a second filesystem.
struct RefusesThePlainRename {
    /// Whether the plain hand-over was asked for.
    asked: RefCell<bool>,
}

impl RemoveOperations for RefusesThePlainRename {
    fn is_subvolume_root(
        &self,
        _path: &Path,
    ) -> bool {
        return false;
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return false;
    }

    fn check_clean(
        &self,
        _request: &RemoveRequest<'_>,
        _admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        return Ok(());
    }

    fn plain_removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn hand_over_plain(
        &self,
        _context: &GitContext,
        _common_dir: &Path,
        _held: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held,
        _target: &Path,
        _registration: &OsStr,
    ) -> Result<(), String> {
        self.asked.replace(true);
        return Err(String::from(
            "the folder cannot be renamed out of the way (EXDEV)",
        ));
    }

    fn destroy(
        &self,
        _held: &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held,
    ) -> Result<(), String> {
        return Err(String::from("this stand-in destroys nothing"));
    }
}

/// Where the plain hand-over's rename cannot be made,
/// today's plain removal runs unchanged.
#[test]
fn the_fallback_removes_the_plain_worktree_here_when_the_rename_fails() {
    let (root, repo, worktree) = a_plain_worktree("plain-hand-over-rename-fails");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let plan: RemovePlan = RemovePlan {
        target: canonical.clone(),
        operand: canonical.as_os_str().to_os_string(),
        force: false,
    };
    let stand: RefusesThePlainRename = RefusesThePlainRename {
        asked: RefCell::new(false),
    };
    let context = git_context();
    let outcome: RemoveOutcome = remove_with(
        &stand,
        &RemoveRequest {
            context: &context,
            plan: &plan,
            common_dir: common.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
    assert!(*stand.asked.borrow(), "the hand-over was tried first");
    assert_eq!(
        outcome,
        RemoveOutcome::RemovedFileByFile,
        "today's plain removal ran after the refused rename: {outcome:?}"
    );
    assert!(!canonical.exists(), "the worktree folder is gone");
    assert!(
        !repo.join(".git/worktrees/topic").exists(),
        "its registration is gone"
    );
    remove(root.as_path());
}
