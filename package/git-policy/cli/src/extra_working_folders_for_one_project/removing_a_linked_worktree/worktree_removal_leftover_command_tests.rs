//! Controls of the wrapper command's half of the leftover folder rule:
//!  a failed removal record leaves durable provenance and queues a background lookup without comparing,
//!  a later command queues a settled lookup again,
//!  and a folder no record proves is never queued or removed.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_folder_a_failed_removal_left::the_folders_a_failed_removal_left;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_folder::LEFTOVER_FOLDER_CHECKED;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::{
    leftover_work_item,
    requeue_leftovers_for_a_command,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository_without_automatic_maintenance;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use std::path::PathBuf;

/// What:
///  A repository on main with a `.gitignore` and a leftover folder whose files are all removable.
/// Why:
///  The command half's controls need a real repository to prove provenance is written there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryAndLeftover(name: string): { common: PathBuf; folder: PathBuf }
/// ```
fn a_repository_and_leftover(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository_without_automatic_maintenance(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b"*.log\n").expect("main's ignore rules");
    std::fs::write(repo.join("tracked.txt"), b"main\n").expect("a tracked file");
    git(repo.as_path(), &["add", ".gitignore", "tracked.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=init",
            "--",
            ".gitignore",
            "tracked.txt",
        ],
    );
    let folder: PathBuf = root.join("leftover");
    std::fs::create_dir_all(folder.as_path()).expect("the leftover folder");
    std::fs::write(folder.join("one.log"), b"a log\n").expect("an ignored file");
    std::fs::write(folder.join("tracked.txt"), b"main\n").expect("a file equal to main");
    return (repo.join(".git"), folder);
}

/// What:
///  The failed removal record of one folder in the fixture's failed state.
/// Why:
///  The conversion reads the same record a real failed removal wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedRemovalRecord(common: string, folder: string): PathBuf
/// ```
fn failed_removal_record(
    common: &Path,
    folder: &Path,
) -> PathBuf {
    let registration: PathBuf = common.join("worktrees").join("a-registration-that-went");
    let item: WorkItem = worktree_removal_item(common, folder, registration.as_path());
    let failed: PathBuf = state_directory(work_directory(common).as_path(), FAILED);
    std::fs::create_dir_all(failed.as_path()).expect("the failed state folder");
    let record: PathBuf = failed.join(item.id());
    write_private_file_unsynced(record.as_path(), item.encode().as_bytes())
        .expect("the failed removal record");
    return record;
}

/// What:
///  The wrapper command reads a failed removal record,
///  queues the leftover lookup,
///  says the old sentence once,
///  and leaves the folder for the service.
/// Why:
///  The person's command must not wait for the comparison,
///  and a kill after it leaves the folder reachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theFoldersAFailedRemovalLeft(common, () => true); expect(answer.queued).toBe(true); expect(existsSync(join(work,'pending', leftover.id()))).toBe(true); expect(existsSync(folder)).toBe(true);
/// ```
#[test]
fn a_failed_removal_record_queues_the_lookup_without_comparing() {
    let (common, folder): (PathBuf, PathBuf) = a_repository_and_leftover("leftover-command-queues");
    let record: PathBuf = failed_removal_record(common.as_path(), folder.as_path());
    let mut said: Vec<String> = Vec::new();
    let answer = the_folders_a_failed_removal_left(common.as_path(), &mut |line: &str| {
        said.push(line.to_owned());
        return true;
    });
    assert_eq!(
        answer.taken, 1,
        "the failed record is taken with its sentence"
    );
    assert_eq!(said.len(), 1, "the old sentence is said once: {said:?}");
    assert!(answer.queued, "the command queues the background lookup");
    assert!(
        !record.exists(),
        "the failed record goes once the provenance record holds the folder"
    );
    let item: WorkItem =
        leftover_work_item(common.as_path(), folder.display().to_string().as_str())
            .expect("the provenance item");
    let pending: PathBuf =
        state_directory(work_directory(common.as_path()).as_path(), PENDING).join(item.id());
    assert!(
        pending.is_file(),
        "the provenance record is queued for the service at {}",
        pending.display()
    );
    assert!(
        folder.is_dir(),
        "the command made no comparison and removed nothing"
    );
    assert!(
        folder.join("tracked.txt").is_file(),
        "the folder is untouched"
    );
    let _ = LEFTOVER_FOLDER_CHECKED;
}

/// What:
///  A settled leftover lookup is queued again by the next command,
///  and a settled record whose folder is gone is dropped without queueing.
/// Why:
///  A kept folder is looked at again later,
///  and a finished one is not compared again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeDone(item); expect(requeueLeftoversForACommand(common)).toBe(true); expect(existsSync(pending)).toBe(true); expect(existsSync(done)).toBe(false);
/// ```
#[test]
fn a_settled_leftover_is_queued_again_and_a_gone_folder_is_dropped() {
    let (common, folder): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-requeues");
    let item: WorkItem =
        leftover_work_item(common.as_path(), folder.display().to_string().as_str())
            .expect("the provenance item");
    let work: PathBuf = work_directory(common.as_path());
    let done: PathBuf = state_directory(work.as_path(), DONE).join(item.id());
    std::fs::create_dir_all(done.parent().expect("the done state folder"))
        .expect("the done state folder");
    write_private_file_unsynced(done.as_path(), item.encode().as_bytes())
        .expect("a settled record");
    assert!(
        requeue_leftovers_for_a_command(common.as_path()),
        "a still-standing leftover is queued again"
    );
    let pending: PathBuf = state_directory(work.as_path(), PENDING).join(item.id());
    assert!(pending.is_file(), "the lookup waits in pending again");
    assert!(!done.exists(), "the old settled record is gone");

    // Settle it as done again after its folder has gone: nothing is queued and the stale record is dropped.
    let _removed: Result<(), std::io::Error> = std::fs::remove_file(pending.as_path());
    std::fs::remove_dir_all(folder.as_path()).expect("the folder goes");
    write_private_file_unsynced(done.as_path(), item.encode().as_bytes())
        .expect("a settled record");
    assert!(
        !requeue_leftovers_for_a_command(common.as_path()),
        "a folder that is gone is not queued again"
    );
    assert!(
        !done.exists(),
        "the settled record of a gone folder is dropped"
    );
}

/// What:
///  A person's folder beside the worktrees,
///  which no recorded failure names,
///  is never queued or removed.
/// Why:
///  A folder no record proves is not a leftover,
///  whatever its name or place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(requeueLeftoversForACommand(common)).toBe(false); expect(existsSync(personFolder)).toBe(true);
/// ```
#[test]
fn a_folder_no_record_proves_is_never_queued() {
    let (common, _leftover): (PathBuf, PathBuf) =
        a_repository_and_leftover("leftover-command-person-folder");
    let person: PathBuf = common
        .parent()
        .expect("the repository's folder")
        .join(".claude/worktrees/person-made");
    std::fs::create_dir_all(person.as_path()).expect("a person's folder");
    std::fs::write(person.join("notes.txt"), b"mine\n").expect("a person's file");
    assert!(
        !requeue_leftovers_for_a_command(common.as_path()),
        "no record queues anything for a person's folder"
    );
    assert_eq!(
        std::fs::read(person.join("notes.txt")).expect("the person's file"),
        b"mine\n",
        "the person's folder is untouched"
    );
}
