//! Controls for the list of worktrees a landed sweep already looked at.

use super::{
    LINE_END,
    forget_looked_at_whose_record_is_gone,
    looked_at_worktrees,
    mark_worktree_looked_at,
    progress_path,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_every_pending_record_for_controls::claim_all_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

/// The path of the sweep record `id`.
fn record_path(
    common_dir: &std::path::Path,
    id: &str,
) -> PathBuf {
    return progress_path(common_dir, id)
        .parent()
        .expect("the sweep folder")
        .join(id);
}

/// A common directory of a fixture with one sweep record standing under `id`.
fn with_record(
    name: &str,
    id: &str,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(
        progress_path(common.as_path(), id)
            .parent()
            .expect("progress folder"),
    )
    .expect("the sweep folder");
    std::fs::write(record_path(common.as_path(), id).as_path(), b"record\n")
        .expect("the sweep record");
    return common;
}

#[test]
fn a_worktree_is_appended_one_line_and_a_torn_line_is_passed_over() {
    let id: &str = "landed-sweep-torn";
    let common: PathBuf = with_record("progress-torn", id);
    let first: PathBuf = common.join("first-admin");
    let second: PathBuf = common.join("second-admin");
    let third: PathBuf = common.join("third-admin");
    mark_worktree_looked_at(common.as_path(), id, first.as_path()).expect("first mark");
    mark_worktree_looked_at(common.as_path(), id, second.as_path()).expect("second mark");
    assert_eq!(
        looked_at_worktrees(common.as_path(), id),
        vec![first.clone(), second.clone()]
    );
    let file: PathBuf = progress_path(common.as_path(), id);
    let mut handle = std::fs::OpenOptions::new()
        .append(true)
        .open(file.as_path())
        .expect("append a torn line");
    let torn: String = path_bytes::hex_of_path(third.as_path());
    handle
        .write_all(&torn.as_bytes()[..4])
        .expect("a cut line with no end marker and no newline");
    drop(handle);
    assert_eq!(
        looked_at_worktrees(common.as_path(), id),
        vec![first.clone(), second.clone()],
        "a line cut off by a crash is passed over"
    );
    mark_worktree_looked_at(common.as_path(), id, third.as_path()).expect("third mark");
    assert_eq!(
        looked_at_worktrees(common.as_path(), id),
        vec![first, second, third.clone()],
        "a mark after the torn line is read and the torn line is still passed over"
    );
    let text: String = std::fs::read_to_string(file.as_path()).expect("the progress file");
    assert!(
        text.lines()
            .filter(|line| return !line.is_empty())
            .all(|line| return line.ends_with(LINE_END) || line.len() == 4),
        "every complete line ends with the marker: {text:?}"
    );
    remove(common.parent().expect("root").to_path_buf().as_path());
}

#[test]
fn the_progress_list_goes_with_a_record_that_is_gone() {
    let id: &str = "landed-sweep-record-gone";
    let common: PathBuf = with_record("progress-record-gone", id);
    let admin: PathBuf = common.join("admin");
    mark_worktree_looked_at(common.as_path(), id, admin.as_path()).expect("mark");
    let file: PathBuf = progress_path(common.as_path(), id);
    assert!(file.exists());
    std::fs::remove_file(record_path(common.as_path(), id).as_path()).expect("the record is gone");
    forget_looked_at_whose_record_is_gone(common.as_path());
    assert!(!file.exists(), "a list whose record is gone does not stay");
    remove(common.parent().expect("root").to_path_buf().as_path());
}

#[test]
fn the_progress_list_goes_when_recovery_gives_the_sweep_up() {
    let root: PathBuf = fixture("progress-given-up");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("common");
    let item: WorkItem = WorkItem {
        kind: WorkKind::LandedSweep,
        repository: common.clone(),
        git_dir: common.clone(),
        branch_ref: String::from("refs/worktree/cli-git-service/landed-sweep"),
        oid: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        parent: String::new(),
        created: now_iso(),
        tries: MAX_TRIES + 10,
        transport: false,
    };
    let id: String = item.id();
    std::fs::create_dir_all(
        progress_path(common.as_path(), id.as_str())
            .parent()
            .expect("folder"),
    )
    .expect("sweep folder");
    std::fs::write(
        record_path(common.as_path(), id.as_str()).as_path(),
        b"record\n",
    )
    .expect("record");
    let admin: PathBuf = common.join("admin");
    mark_worktree_looked_at(common.as_path(), id.as_str(), admin.as_path()).expect("mark");
    let file: PathBuf = progress_path(common.as_path(), id.as_str());
    assert!(file.exists());
    enqueue(work_directory(common.as_path()).as_path(), &item).expect("queued");
    let _claimed = claim_all_of(
        work_directory(common.as_path()).as_path(),
        &[WorkKind::LandedSweep],
    )
    .expect("claimed");
    let now: ClaimTime = ClaimTime::read().advanced(Duration::from_secs(1000));
    assert_eq!(
        requeue_expired(
            work_directory(common.as_path()).as_path(),
            &now,
            Duration::from_secs(1),
            MAX_TRIES,
        ),
        1
    );
    assert!(!file.exists(), "the list goes when the sweep is given up");
    assert!(
        !record_path(common.as_path(), id.as_str()).exists(),
        "its record goes with it"
    );
    remove(root.as_path());
}
