//! What:
//!  Controls for finishing a removal whose destroy happened and whose registration did not go.
//! Why:
//!   The finish is the one path that ends a removal a kill left half done,
//! and it refuses anything below the registration it would not delete,
//! so the wrapper's own state in that registration has to be out of its way before it looks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(finishInterruptedDestroys(common)).toEqual([]); expect(admin.exists()).toBe(false);
//! ```

use super::*;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;`
//           imports the finish these controls drive.
// Why:      The finish is the subject of a file of its own, and these controls used to
//           reach it through the record file's re-export.
//
// In TS you'd write (pseudocode):
// ```ts
// import { finishInterruptedDestroys } from './worktree_removal_finishes_an_interrupted_destroy';
// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::{
    subvolume_create_at,
    subvolume_destroy_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::removal_allowed;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Import the published-file writer the broken-record control fills a record through.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the maker and the writer whose sibling this control holds and whose publication it then makes.
use crate::converting_the_main_checkout::subvolume_file_write_steps::{
    staging_sibling_beside,
    write_beside_then_rename,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;
use std::fs::File;
use std::path::PathBuf;

/// What:
///  The answer the hand-over's wake gives,
///  so a control reaches no commit service and no session bus.
/// Why:
///   This tree's hand-over asks a value that says who is told,
/// not a closure,
/// and a control needs one answer:
/// `Some(..)` is a wake that did not reach a service,
/// `None` one that did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = new Answer('nothing answered'); // told(commonDir) throws that reason
/// ```
struct Answer(Option<String>);

impl crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::ToldOfHandOver for Answer {
    fn told(
        &self,
        _common_dir: &Path,
    ) -> Result<(), String> {
        return match self.0.as_ref() {
            Some(reason) => Err(reason.clone()),
            None => Ok(()),
        };
    }
}

/// What:
///  A removal whose destroy happened and whose registration stayed is finished by the next command even when the only
///  thing below that registration is the pool of snapshots the wrapper made ahead of an add.
/// Why:
///   A worktree that was the source of one `git worktree add` holds that pool,
/// whose members are subvolumes,
/// and the registration's emptying refuses a nested subvolume,
/// so every such removal ended as "the files are gone and the registration is not",
/// with the whole pool left behind until the person ran `git worktree prune`
///  (a Sonnet finding,
/// F1).
///  A pool is the wrapper's own cache of the worktree,
/// and a later add that finds none makes its own.
#[test]
fn btrfs_a_recorded_destroy_is_finished_when_the_snapshots_ahead_are_the_only_thing_left() {
    let Some(root) = btrfs_fixture("recorded-destroy-ahead-pool") else {
        return;
    };
    if !removal_allowed(root.as_path()) {
        // The destroy this record names cannot be made here at all, so there is nothing to finish.
        return;
    }
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    subvolume_create_at(root.join("wt").as_path()).expect("the subvolume of the worktree");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt").as_path()).expect("canonical");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = common_dir.join("worktrees/wt");
    // The pool the commit service fills for a worktree an add copies from, with one finished snapshot in it.
    let pool: PathBuf =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::pool_folder(admin.as_path());
    std::fs::create_dir_all(pool.as_path()).expect("the folder of the snapshots ahead");
    let member: PathBuf = pool.join(".cli-git-worktree-ahead-0123456789abcdef-000001a1cae683dc-0123456789abcdef0123456789abcdef");
    subvolume_create_at(member.as_path()).expect("a snapshot the wrapper made ahead of an add");
    std::fs::write(member.join("tracked.txt"), b"the worktree's own file\n").expect("its files");
    // The state a removal killed between its kernel call and the emptying of the registration leaves.
    let identity = identity_of(&std::fs::File::open(admin.as_path()).expect("the registration"))
        .expect("its identity");
    record_destroy(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
    )
    .expect("the record of the destroy");
    subvolume_destroy_at(worktree.as_path()).expect("the destroy the record names");
    record_destroyed(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "the pool is the wrapper's own, so nothing stands in the way of finishing: {problems:?}"
    );
    assert!(
        !admin.exists(),
        "the registration is gone and the path is free again"
    );
    assert!(!pool.exists(), "and the pool went with it");
    remove(root.as_path());
}

/// What:
///  A removal whose destroy happened and whose registration stayed is finished by the next command even when the only
///  thing below that registration is a pool a killed clear left under its taken name.
/// Why:
///   A clear renames the pool of snapshots ahead to a name no fill reads before it deletes a member of it,
///  so a command killed in that moment leaves a member under that name,
///  and the finish's walk refuses every nested subvolume:
///  a clear that took only the pool's own name would refuse its own leftover for ever,
///  and every later command would say the
///  removal cannot be finished (the incident of 2026-11-11 named exactly such a member under the pool's own name).
#[test]
fn btrfs_a_recorded_destroy_is_finished_when_a_pool_a_killed_clear_left_is_the_only_thing_left() {
    let Some(root) = btrfs_fixture("recorded-destroy-pool-left-taken") else {
        return;
    };
    if !removal_allowed(root.as_path()) {
        // The destroy this record names cannot be made here at all, so there is nothing to finish.
        return;
    }
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    subvolume_create_at(root.join("wt").as_path()).expect("the subvolume of the worktree");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt").as_path()).expect("canonical");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = common_dir.join("worktrees/wt");
    // The state a clear killed between its rename and its deletions leaves: a member of the pool under the taken name.
    let data: PathBuf = admin.join("monochromatic-git-policy-cli");
    let left: PathBuf = data.join("removing-0f0e0d0c-0b0a-4908-8706-050403020100");
    std::fs::create_dir_all(left.as_path()).expect("the folder a killed clear had renamed");
    let member: PathBuf = left.join(".cli-git-worktree-ahead-0123456789abcdef-000001a1cae683dc-0123456789abcdef0123456789abcdef");
    subvolume_create_at(member.as_path())
        .expect("the member a killed clear left under its taken name");
    std::fs::write(member.join("tracked.txt"), b"a copy of the worktree\n").expect("its files");
    let identity = identity_of(&std::fs::File::open(admin.as_path()).expect("the registration"))
        .expect("its identity");
    record_destroy(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
    )
    .expect("the record of the destroy");
    subvolume_destroy_at(worktree.as_path()).expect("the destroy the record names");
    record_destroyed(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "the leftover of the wrapper's own clear is not something to report: {problems:?}"
    );
    assert!(
        !admin.exists(),
        "the registration is gone and the path is free again"
    );
    assert!(
        !left.exists(),
        "and the pool the killed clear left went with it"
    );
    remove(root.as_path());
}

/// What:
///  A record an earlier removal of the same registration left behind is replaced when this removal records its own
///  destroy,
///  so the next command never reads an older removal's proof as this one's,
///  and a sweep never drops the record of a removal that is still running.
/// Why:
///   A worktree name is used again and again,
/// and a record is named by the registration's id,
/// so a stale record marked as destroyed stood for a removal that had not destroyed anything yet:
/// a sweep found the older removal's target gone and forgot the record the running removal had just written,
///  which is why a successful removal warned that its record "cannot be marked (No such file or directory)" twice on
///  2026-11-11 (22:30:57 and 22:37:25 -05:00).
/// The record that is written says only that a destroy was intended,
///  which is what a record of a running removal must say.
#[test]
fn a_record_left_by_an_earlier_removal_is_replaced_and_never_read_as_this_removals_proof() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("recorded-destroy-stale");
    let common_dir: PathBuf = root.join("common");
    let admin: PathBuf = common_dir.join("worktrees/wt");
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    let identity = identity_of(&std::fs::File::open(admin.as_path()).expect("the registration"))
        .expect("its identity");
    // The record of an earlier removal of a worktree of the same name, whose destroy happened and whose target is gone.
    record_destroy_with_owner(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        root.join("an-earlier-worktree").as_path(),
        Some("1:ended"),
    )
    .expect("the older record");
    record_destroyed(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    let record: PathBuf = record_path(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    let older: String = std::fs::read_to_string(record.as_path()).expect("the older record");
    assert!(
        older.starts_with("destroyed=1\n"),
        "the older record is the proof of an earlier destroy: {older:?}"
    );
    // This removal records its own destroy for the worktree that stands at its own path.
    let worktree: PathBuf = root.join("wt");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    record_destroy(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
    )
    .expect("the record of this destroy");
    let mine: String = std::fs::read_to_string(record.as_path()).expect("this removal's record");
    assert!(
        !mine.starts_with("destroyed=1\n"),
        "nothing is proved destroyed before this removal destroys it: {mine:?}"
    );
    assert!(
        mine.contains(worktree.display().to_string().as_str()),
        "the record names the worktree of this removal: {mine:?}"
    );
    // A sweep leaves a record whose owner may still be running, so this removal can still mark it.
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "nothing is reported about a removal that is still running: {problems:?}"
    );
    assert!(
        record.is_file(),
        "the record of the running removal stays for it to mark"
    );
    assert!(
        admin.is_dir(),
        "and its registration was not emptied by a sweep reading an older removal's proof"
    );
    remove(root.as_path());
}

/// What:
///  A repository with one subvolume worktree registered as `wt`,
///  and what a removal of it records its destroy with.
/// Why:
///   A removal killed at any step leaves files on disk and a record,
/// and the step under test is the one that follows the record,
/// so a control builds the state before the kill and lets the next command read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { common, worktree, admin, identity } = aRemovalReadyToBeKilled(root, name);
/// ```
fn a_removal_ready_to_be_killed(
    root: &Path,
    name: &str,
) -> (PathBuf, PathBuf, PathBuf, ObjectId) {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    subvolume_create_at(root.join("wt").as_path()).expect("the subvolume of the worktree");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt").as_path()).expect("canonical");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = common_dir.join("worktrees/wt");
    let identity = identity_of(&std::fs::File::open(admin.as_path()).expect("the registration"))
        .expect("its identity");
    record_destroy_with_owner(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some("1:ended"),
    )
    .expect("the record of the destroy");
    return (common_dir, worktree, admin, identity);
}

/// What:
///  A removal killed after it recorded its destroy and before it renamed anything leaves the worktree where it was,
///  and the next command drops the record and changes nothing.
/// Why:
///   The first of the three steps of a hand-over is the record,
/// and the removal wrote no proof yet that the files left the path,
/// so the path that still holds them is what the next command reads.
#[test]
fn btrfs_a_removal_killed_after_its_destroy_is_recorded_leaves_the_worktree_and_nothing_to_finish()
{
    let Some(root) = btrfs_fixture("recorded-kill-before-the-rename") else {
        return;
    };
    let (common_dir, worktree, admin, _identity) =
        a_removal_ready_to_be_killed(root.as_path(), "repo");
    let record: PathBuf = record_path(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    assert!(record.is_file(), "the record of the removal was written");
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "nothing is reported about a removal that took nothing: {problems:?}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is where it was, with its files"
    );
    assert!(
        admin.is_dir(),
        "and its registration stays, so the worktree can be removed again"
    );
    assert!(
        !record.exists(),
        "the record of a removal that took nothing is dropped"
    );
    remove(root.as_path());
}

/// What:
///  A removal killed after it renamed its subvolume out of the worktree and before it marked the record
///  is finished by the next command,
///  so the path is free again and nothing is left for the person.
/// Why:
///   The rename and the mark are not one step,
/// and the whole wait of the wake of the service sits between them;
///  a command killed there left a record that said only that a destroy was intended,
/// with nothing at the worktree's path,
/// and the next command reported the state once and kept the registration,
/// after which
///  `git worktree add` at that path failed with "missing but already registered worktree" (a review finding,
/// F4).
/// The place the subvolume takes is written into the record before the rename,
///  which is what makes this state decidable.
#[test]
fn btrfs_a_removal_killed_after_the_rename_and_before_the_mark_is_finished_by_the_next_command() {
    let Some(root) = btrfs_fixture("recorded-kill-in-the-window") else {
        return;
    };
    let (common_dir, worktree, admin, _identity) =
        a_removal_ready_to_be_killed(root.as_path(), "repo");
    let parent_path: PathBuf = worktree
        .parent()
        .expect("the folder the worktree stands in")
        .to_path_buf();
    let parent: File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(parent_path.as_path())
        .expect("the folder the worktree stands in");
    let id: u64 = crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_id(
        &std::fs::File::open(worktree.as_path()).expect("the worktree"),
        worktree.as_path(),
    )
    .expect("the id of its subvolume");
    let handed = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over::hand_over_with(
        common_dir.as_path(),
        &parent,
        parent_path.as_path(),
        worktree.file_name().expect("its name"),
        id,
        worktree.as_path(),
        std::ffi::OsStr::new("wt"),
        &Answer(Some(String::from(
            "the kill took the process before the service answered",
        ))),
    );
    handed.expect("the record, the place and the rename are the hand-over's own steps");
    // The kill lands here, between the rename and the mark.
    let leaving: PathBuf = parent_path.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::deleting_name(id),
    );
    assert!(
        leaving.is_dir(),
        "the subvolume stands where the record says it will"
    );
    assert!(
        !worktree.exists(),
        "and nothing is at the path the person named"
    );
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "the record names where the files stand, so nothing is left for a person: {problems:?}"
    );
    assert!(
        !admin.exists(),
        "the registration is gone, which is what the killed removal had left"
    );
    let repo: PathBuf = root.join("repo");
    let again = git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "again",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    assert!(
        again.status.success(),
        "the path is free again: {}",
        String::from_utf8_lossy(again.stderr.as_slice())
    );
    remove(root.as_path());
}

/// What:
///  A removal killed after it marked the record and before its registration was removed
///  is finished by the next command,
///  as a marked record always was.
/// Why:
///   The mark is the proof that the files left the path,
/// and the registration is the only thing a kill after it can leave.
#[test]
fn btrfs_a_removal_killed_after_the_mark_is_finished_by_the_next_command() {
    let Some(root) = btrfs_fixture("recorded-kill-after-the-mark") else {
        return;
    };
    let (common_dir, worktree, admin, _identity) =
        a_removal_ready_to_be_killed(root.as_path(), "repo");
    let parent_path: PathBuf = worktree
        .parent()
        .expect("the folder the worktree stands in")
        .to_path_buf();
    let parent: File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(parent_path.as_path())
        .expect("the folder the worktree stands in");
    let id: u64 = crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_id(
        &std::fs::File::open(worktree.as_path()).expect("the worktree"),
        worktree.as_path(),
    )
    .expect("the id of its subvolume");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over::hand_over_with(
        common_dir.as_path(),
        &parent,
        parent_path.as_path(),
        worktree.file_name().expect("its name"),
        id,
        worktree.as_path(),
        std::ffi::OsStr::new("wt"),
        &Answer(None),
    )
    .expect("the hand-over");
    record_destroyed(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    // The kill lands after the mark and before the registration is removed.
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "a marked record is finished with nothing to report: {problems:?}"
    );
    assert!(!admin.exists(), "the registration is gone");
    assert!(
        !record_path(common_dir.as_path(), std::ffi::OsStr::new("wt")).exists(),
        "and its record with it"
    );
    remove(root.as_path());
}

/// What:
///  The finish leaves the sibling a record's writer is still filling exactly where it stands.
///  It drops the record of a destroy that did not happen,
///  and the writer's own publication then lands.
/// Why:
///  The folder is the one `record_destroy_with_owner` fills through `write_beside_then_rename`,
///  whose staging name is the record's own name plus `.tmp.` and two numbers.
/// This look read every name of the folder as a destroy record:
///  the sibling another command had yet to publish was read as a record that cannot be used,
///  said so to the person,
///  and removed,
///  so that command's record of a destroy was lost whole.
///  The sibling is made by the writer's own function,
///  and held here exactly as the writer holds it between making it and renaming it,
///  so no name of this shape is typed into the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [sibling, handle] = stagingSiblingBeside(record);      // empty, as the writer leaves it
/// expect(finishInterruptedDestroys(common)).toEqual([]);        // the record goes, the sibling stays
/// expect(read(sibling)).toEqual(before);
/// await writeBesideThenRename(record, bytes);                   // the writer's publication lands
/// expect(read(record)).toEqual(bytes);
/// ```
#[test]
fn the_finish_leaves_the_staging_file_of_a_record_where_it_stands() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("recorded-destroy-staging-file");
    let common_dir: PathBuf = root.join("common");
    let admin: PathBuf = common_dir.join("worktrees/wt");
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    let identity = identity_of(&std::fs::File::open(admin.as_path()).expect("the registration"))
        .expect("its identity");
    let worktree: PathBuf = root.join("wt");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    record_destroy_with_owner(
        common_dir.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some("1:ended"),
    )
    .expect("the record of the destroy");
    let record: PathBuf = record_path(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    let bytes: Vec<u8> = std::fs::read(record.as_path()).expect("the record's bytes");
    let (sibling, handle): (PathBuf, File) =
        staging_sibling_beside(record.as_path()).expect("the writer's sibling beside the record");
    assert_ne!(
        sibling, record,
        "the writer fills a name of its own and renames it over the record"
    );
    let before: Vec<u8> = std::fs::read(sibling.as_path()).expect("the sibling's bytes");
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert!(
        problems.is_empty(),
        "the look says nothing about a record still being written: {problems:?}"
    );
    assert_eq!(
        std::fs::read(sibling.as_path()).ok(),
        Some(before),
        "the sibling another command is filling stands where it stood, byte for byte"
    );
    assert!(
        !record.exists(),
        "the record of a destroy that did not happen is still dropped"
    );
    drop(handle);
    write_beside_then_rename(record.as_path(), bytes.as_slice())
        .expect("the writer publishes its sibling over the record");
    assert_eq!(
        std::fs::read(record.as_path()).expect("the record's bytes after the publication"),
        bytes,
        "the publication landed, so the record is the one the writer wrote"
    );
    remove(root.as_path());
}

/// What:
///  A published record that holds no destroy record this build wrote is still answered with its one line,
///  and is still forgotten.
/// Why:
///  The mend passes over a name that is a writer's sibling and no other.
/// A record another release or a person published under a registration's own name must still reach the person once,
///  and must still leave the folder,
///  rather than being read by every command for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await replacePrivateFile(record, 'this file is no destroy record\n');
/// expect(finishInterruptedDestroys(common).length).toBe(1); expect(exists(record)).toBe(false);
/// ```
#[test]
fn a_published_record_that_is_no_destroy_record_is_still_answered_and_still_forgotten() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("recorded-destroy-broken-record");
    let common_dir: PathBuf = root.join("common");
    let folder: PathBuf = common_dir.join(RECORD_FOLDER);
    std::fs::create_dir_all(folder.as_path()).expect("the records' folder");
    let record: PathBuf = record_path(common_dir.as_path(), std::ffi::OsStr::new("wt"));
    replace_private_file_unsynced(record.as_path(), b"this file is no destroy record\n")
        .expect("a published record of another shape");
    let problems: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
    assert_eq!(
        problems.len(),
        1,
        "the record that cannot be used is said once: {problems:?}"
    );
    assert!(
        problems[0].contains("cannot be used"),
        "and the line is the one this look says of it: {problems:?}"
    );
    assert!(
        !record.exists(),
        "a published record that cannot be used is still forgotten"
    );
    remove(root.as_path());
}

/// What:
///  The three records one removal writes ask the disk for nothing.
/// Why:
///  The person waits for this command,
///  and a disk that is busy with the files of the removal before it answers a flush only after them:
///  removals of 2026-12-29 took 1.7 to 3.7 seconds that way in place of a tenth of one.
///  The count is the whole process's,
///  so this control runs its body in a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncCounts.take(); await recordDestroy(...); await recordLeaving(...); await recordDestroyed(...);
/// expect(syncCounts.take()).toEqual({ made: 0, skipped: 0 });
/// ```
#[test]
fn the_records_of_a_removal_wait_for_no_disk() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_records_of_a_removal_wait_for_no_disk",
        || {
            let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("recorded-destroy-no-disk");
            let common_dir: PathBuf = root.join("common");
            let admin: PathBuf = common_dir.join("worktrees/wt");
            std::fs::create_dir_all(admin.as_path()).expect("the registration");
            let identity = identity_of(&File::open(admin.as_path()).expect("the registration"))
                .expect("its identity");
            let id: &std::ffi::OsStr = std::ffi::OsStr::new("wt");
            let _before = crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
            record_destroy(common_dir.as_path(), id, &identity, root.join("wt").as_path())
                .expect("the record");
            record_leaving(common_dir.as_path(), id, root.join("hidden").as_path());
            record_destroyed(common_dir.as_path(), id);
            let counts = crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
            let record: String =
                std::fs::read_to_string(record_path(common_dir.as_path(), id)).expect("the record");
            assert!(
                record.starts_with("destroyed=1\n") && record.contains(LEAVING_PREFIX),
                "all three writes reached the record: {record:?}"
            );
            assert_eq!(
                (counts.made, counts.skipped),
                (0, 0),
                "no write asked the disk: {counts:?}"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  A record a power cut left absent,
///  empty or torn keeps nothing of a person from them and stops no later command,
///  whether the worktree still stands at its path or was already renamed aside.
/// Why:
///  The records wait for no disk,
///  so each of these states can be what the next command finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const left of [undefined, '', record.slice(0, record.length / 2)]) {
///   expect(finishInterruptedDestroys(common).length).toBeLessThanOrEqual(1);
///   expect(finishInterruptedDestroys(common)).toEqual([]);
/// }
/// ```
#[test]
fn a_record_a_power_cut_lost_or_tore_stops_nothing_and_loses_nothing() {
    for (label, kept_part) in [("absent", None), ("empty", Some(0)), ("torn", Some(2))] {
        for renamed_aside in [false, true] {
            let case: String = format!("{label}, renamed aside: {renamed_aside}");
            let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
                format!("recorded-destroy-power-cut-{label}-{renamed_aside}").as_str(),
            );
            let repo: PathBuf = repository(root.as_path(), "repo");
            std::fs::write(repo.join("tracked.txt"), b"committed\n").expect("a tracked file");
            git(repo.as_path(), &["add", "--", "tracked.txt"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
            let worktree: PathBuf = root.join("wt");
            let place: String = worktree.display().to_string();
            git(
                repo.as_path(),
                &["worktree", "add", "--quiet", "--detach", place.as_str()],
            );
            let common_dir: PathBuf = repo.join(".git");
            let id: &std::ffi::OsStr = std::ffi::OsStr::new("wt");
            let admin: PathBuf = common_dir.join("worktrees/wt");
            let identity = identity_of(&File::open(admin.as_path()).expect("the registration"))
                .expect("its identity");
            let hidden: PathBuf = root.join("hidden");
            record_destroy(common_dir.as_path(), id, &identity, worktree.as_path())
                .expect("the record");
            record_leaving(common_dir.as_path(), id, hidden.as_path());
            if renamed_aside {
                std::fs::rename(worktree.as_path(), hidden.as_path()).expect("the rename aside");
            }
            let record: PathBuf = record_path(common_dir.as_path(), id);
            let whole: Vec<u8> = std::fs::read(record.as_path()).expect("the record's bytes");
            match kept_part {
                None => std::fs::remove_file(record.as_path()).expect("the lost record"),
                Some(0) => std::fs::write(record.as_path(), b"").expect("the empty record"),
                Some(part) => std::fs::write(record.as_path(), &whole[..whole.len() / part])
                    .expect("the torn record"),
            }
            let first: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
            assert!(
                first.len() <= 1,
                "{case}: a record is said at most once: {first:?}"
            );
            let second: Vec<String> = finish_interrupted_destroys(common_dir.as_path());
            assert!(second.is_empty(), "{case}: and never again: {second:?}");
            let files: &PathBuf = if renamed_aside { &hidden } else { &worktree };
            assert_eq!(
                std::fs::read(files.join("tracked.txt")).expect("the committed file"),
                b"committed\n",
                "{case}: no file is lost"
            );
            // Git's own end of a registration whose folder is gone, and the same path taken again.
            git(repo.as_path(), &["worktree", "prune"]);
            assert_eq!(
                admin.exists(),
                !renamed_aside,
                "{case}: only a registration without its folder ends"
            );
            if renamed_aside {
                git(
                    repo.as_path(),
                    &["worktree", "add", "--quiet", "--detach", place.as_str()],
                );
            }
            git(worktree.as_path(), &["status", "--short"]);
            remove(root.as_path());
        }
    }
}
