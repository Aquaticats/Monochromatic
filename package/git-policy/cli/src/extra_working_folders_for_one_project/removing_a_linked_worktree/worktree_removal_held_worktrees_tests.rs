//! What:
//!  Controls of the held-worktree record and the automatic removal's gate:
//!  a running recorded holder keeps the removal away,
//!  a holder that has ended clears the record and lets the removal go ahead,
//!  the service skips a queued removal while its recorded holder runs,
//!  and the one line names the count and the command that lists the holders.
//! Why:
//!  The gate is what keeps every command from attempting a held removal again,
//!  and the record is what later tells a gone holder from a running one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordHeldWorktree(common, 'slot', worktree, [{ pid: process.pid, ... }]);
//! expect(theWorktreeIsStillHeld(common, worktree)).toBe(true);
//! ```

use super::*;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    AHolderOfAHeldWorktree,
    held_directory,
    hold_of,
    holders_alive,
    record_held_worktree,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::an_empty_process_table;
use std::path::PathBuf;

/// A process number above the largest the kernel gives,
///  so a holder recorded under it has ended.
const A_PROCESS_NUMBER_NOBODY_HAS: u32 = 4_000_000_000;

/// One holder of the test process itself,
/// which is running.
fn the_running_holder() -> AHolderOfAHeldWorktree {
    return AHolderOfAHeldWorktree {
        pid: std::process::id(),
        namespace: String::from("mnt:[4026532001]"),
        mount_point: String::from("/srv/holder"),
        process_words: String::from(
            "process 1 (one), which has run since 2026-12-15T17:20:14.000Z",
        ),
    };
}

/// What:
///  A held record whose holder runs keeps the automatic removal away,
///  and its words are the ones the record was written with.
#[test]
fn a_running_recorded_holder_keeps_the_automatic_removal_away() {
    let root: PathBuf = fixture("held-worktree-running-holder");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let worktree: PathBuf = root.join("slot");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
    record_held_worktree(
        common.as_path(),
        "slot",
        worktree.as_path(),
        &[the_running_holder()],
    )
    .expect("the held record is written");
    assert!(
        the_worktree_is_still_held(common.as_path(), worktree.as_path()),
        "a running holder keeps the removal away"
    );
    let held = hold_of(common.as_path(), "slot").expect("the record stands");
    assert_eq!(held.worktree, worktree);
    assert_eq!(held.holders.len(), 1);
    assert_eq!(held.holders[0].namespace, "mnt:[4026532001]");
    assert_eq!(held.holders[0].mount_point, "/srv/holder");
    assert!(held.holders[0].process_words.contains("has run since"));
    assert!(holders_alive(&held));
    assert_eq!(held_worktrees_left(common.as_path()), 1);
    remove(root.as_path());
}

/// What:
///  A held record whose holder has ended is cleared,
///  so the caller tries the removal at once.
#[test]
fn a_record_whose_holder_gone_is_cleared_and_the_removal_goes_ahead() {
    let root: PathBuf = fixture("held-worktree-gone-holder");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let worktree: PathBuf = root.join("slot");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
    let holder: AHolderOfAHeldWorktree = AHolderOfAHeldWorktree {
        pid: A_PROCESS_NUMBER_NOBODY_HAS,
        namespace: String::from("mnt:[4026532001]"),
        mount_point: String::from("/srv/holder"),
        process_words: String::from("process (gone), which has ended"),
    };
    record_held_worktree(common.as_path(), "slot", worktree.as_path(), &[holder])
        .expect("the held record is written");
    assert!(
        !the_worktree_is_still_held(common.as_path(), worktree.as_path()),
        "no holder runs, so the removal may go ahead"
    );
    assert!(
        hold_of(common.as_path(), "slot").is_none(),
        "the record of ended holders is cleared"
    );
    remove(root.as_path());
}

/// What:
///  The service skips a queued removal while its recorded holder runs.
/// Why:
///  A record queued before the held record was written is not tried while the holder lives.
#[test]
fn the_service_skips_a_queued_removal_while_its_recorded_holder_runs() {
    let root: PathBuf = fixture("held-worktree-service-skip");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let worktree: PathBuf = root.join("slot");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
    let admin: PathBuf = common.join("worktrees/slot");
    record_held_worktree(
        common.as_path(),
        "slot",
        worktree.as_path(),
        &[the_running_holder()],
    )
    .expect("the held record is written");
    let item = worktree_removal_item(common.as_path(), worktree.as_path(), admin.as_path());
    let table: PathBuf = an_empty_process_table(root.as_path());
    let verdict: Verdict = delete_subvolume_of_with(None, &item, table.as_path());
    assert!(
        matches!(&verdict, Verdict::Skipped(why) if why.contains("still held")),
        "the service leaves the held worktree alone: {verdict:?}"
    );
    assert!(
        hold_of(common.as_path(), "slot").is_some(),
        "the held record stands while its holder runs"
    );
    assert!(worktree.is_dir(), "the worktree was not touched");
    remove(root.as_path());
}

/// What:
///  A repository with one linked worktree the wrapper recorded that it made.
/// Why:
///  The retry of a held removal enqueues the same work item a landed sweep does,
///  and that needs the repository's registration and creation record.
fn a_repository_with_a_linked_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let tracked: PathBuf = repo.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let written: PathBuf = root.join("topic");
    git(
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
    crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record(
        common.as_path(),
        worktree.as_path(),
    )
    .expect("the record of a worktree this program made");
    return (root, common, worktree);
}

/// What:
///  A held worktree is queued again only once its recorded holder has ended.
/// Why:
///  Every command checks the record;
///  a holder that still runs keeps the removal away,
///  and the first command after it ends hands the removal back to the commit service.
#[test]
fn a_held_worktree_is_retried_only_after_its_recorded_holder_ends() {
    let (root, common, worktree) = a_repository_with_a_linked_worktree("held-worktree-retry");
    let context = git_context();
    record_held_worktree(
        common.as_path(),
        "topic",
        worktree.as_path(),
        &[the_running_holder()],
    )
    .expect("the held record of a live holder");
    assert_eq!(
        retry_held_worktrees_when_holders_gone(&context, common.as_path()),
        0,
        "a live holder keeps the removal from being queued again"
    );
    assert!(
        hold_of(common.as_path(), "topic").is_some(),
        "the record of a live holder stands"
    );
    let holder: AHolderOfAHeldWorktree = AHolderOfAHeldWorktree {
        pid: A_PROCESS_NUMBER_NOBODY_HAS,
        namespace: String::from("mnt:[4026532001]"),
        mount_point: String::from("/srv/holder"),
        process_words: String::from("process (gone), which has ended"),
    };
    record_held_worktree(common.as_path(), "topic", worktree.as_path(), &[holder])
        .expect("the held record of an ended holder");
    assert_eq!(
        retry_held_worktrees_when_holders_gone(&context, common.as_path()),
        1,
        "the record of an ended holder queues the removal once"
    );
    assert!(
        hold_of(common.as_path(), "topic").is_none(),
        "the record of ended holders is cleared after the hand-over"
    );
    let pending: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common.as_path()).as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    );
    assert!(
        std::fs::read_dir(pending.as_path())
            .expect("the pending folder")
            .flatten()
            .any(|entry| return entry
                .file_name()
                .to_string_lossy()
                .starts_with("subvolume-delete-")),
        "the removal waits in the work queue"
    );
    remove(root.as_path());
}

/// What:
///  The one line a kept worktree's notice gives names the holder count and `doctor`.
#[test]
fn a_kept_held_notice_names_the_holder_count_and_doctor() {
    let root: PathBuf = fixture("held-worktree-notice-count");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let worktree: PathBuf = root.join("slot");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
    record_held_worktree(
        common.as_path(),
        "slot",
        worktree.as_path(),
        &[the_running_holder()],
    )
    .expect("the held record is written");
    let said: String = held_after_an_attempt(common.as_path(), worktree.as_path())
        .expect("a live held record gives its one line");
    assert!(said.contains('1'), "{said}");
    assert!(said.contains("holder"), "{said}");
    assert!(
        said.contains("git monochromatic-git-policy-cli doctor"),
        "{said}"
    );
    assert!(!said.contains('\n'), "one line only: {said}");
    remove(root.as_path());
}

/// What:
///  A recorded process number that now names another start is no holder.
/// Why:
///  A holder is matched by process number and start time,
///  so a reused number does not keep the removal away.
#[test]
fn a_reused_process_number_with_another_start_is_no_holder() {
    let root: PathBuf = fixture("held-worktree-reused-pid");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let worktree: PathBuf = root.join("slot");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
    record_held_worktree(
        common.as_path(),
        "slot",
        worktree.as_path(),
        &[the_running_holder()],
    )
    .expect("the held record is written");
    let path: PathBuf = held_directory(common.as_path()).join("slot.held");
    let text: String = std::fs::read_to_string(path.as_path()).expect("the held record");
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if line.starts_with("holder: ") {
                let fields: Vec<&str> = line.splitn(5, '\t').collect();
                return format!(
                    "{}\tlinux:1\t{}\t{}\t{}",
                    fields[0], fields[2], fields[3], fields[4]
                );
            }
            return String::from(line);
        })
        .collect();
    std::fs::write(path.as_path(), format!("{}\n", lines.join("\n")))
        .expect("the rewritten record");
    let held = hold_of(common.as_path(), "slot").expect("the rewritten record reads");
    assert!(
        !holders_alive(&held),
        "the same process number with another start is no holder"
    );
    assert!(
        !the_worktree_is_still_held(common.as_path(), worktree.as_path()),
        "the removal goes ahead after a reused process number"
    );
    remove(root.as_path());
}

/// What:
///  The one line names the count and the command that lists each holder.
#[test]
fn the_one_line_names_the_count_and_the_doctor_command() {
    let line: String = held_worktrees_line(3);
    assert!(line.contains("3"), "{line}");
    assert!(line.contains("held worktree"), "{line}");
    assert!(
        line.contains("git monochromatic-git-policy-cli doctor"),
        "{line}"
    );
    assert!(!line.contains('\n'), "it is one line: {line}");
}

/// What:
///  A file whose text is not a held record names no holder and is left as it is.
#[test]
fn a_foreign_file_is_not_read_as_a_held_record() {
    let root: PathBuf = fixture("held-worktree-foreign-record");
    let common: PathBuf = root.join("common");
    let directory: PathBuf = held_directory(common.as_path());
    std::fs::create_dir_all(directory.as_path()).expect("the held directory");
    let foreign: PathBuf = directory.join("slot.held");
    std::fs::write(foreign.as_path(), b"another program's note\n").expect("a foreign file");
    assert!(
        hold_of(common.as_path(), "slot").is_none(),
        "a foreign file names no held worktree"
    );
    assert!(
        foreign.is_file(),
        "a foreign file is left where it is: {}",
        foreign.display()
    );
    remove(root.as_path());
}
