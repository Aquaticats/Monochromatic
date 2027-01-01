//! Controls of the failed records' reasons,
//! their sweep,
//! and the doctor's summary lines.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  A slice reads at most its bounded batch of records,
///  opens and checks at most one path per record,
///  and the counts add up over the whole folder.
/// Why:
///  The first sweep after an installation meets hundreds of old records;
///  a slice at a time keeps its stats,
///  opens and removals bounded so work a person waits for is not held up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = FailedRecordsSweep.begin(work); const first = sweep.slice(5, now);
/// assert(first.entries === 5 && first.opens === 5 && first.stats === 5 && first.removals === 5);
/// ```
#[test]
fn a_slice_reads_only_its_bounded_batch_and_counts_its_work() {
    let root: PathBuf = fixture("failed-sweep-slices");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let gone: PathBuf = root.join("worktrees/gone");
    let planted: usize = 12;
    for number in 0..planted {
        let oid: String = format!("{number:040x}");
        let item: WorkItem = WorkItem {
            oid,
            ..item_of(WorkKind::Relink, gone.as_path(), "p", 0)
        };
        failed_now(work.as_path(), &item, "the tool failed");
    }
    let mut sweep: FailedRecordsSweep =
        FailedRecordsSweep::begin(work.as_path()).expect("a failed folder to sweep");
    let now: SystemTime = SystemTime::now();
    let first: FailedSlice = sweep.slice(5, now);
    assert_eq!(
        (
            first.entries,
            first.opens,
            first.stats,
            first.removals,
            first.ended
        ),
        (5, 5, 5, 5, false),
        "the first slice handles only its five records"
    );
    let second: FailedSlice = sweep.slice(5, now);
    assert_eq!(
        (
            second.entries,
            second.opens,
            second.stats,
            second.removals,
            second.ended
        ),
        (5, 5, 5, 5, false),
        "the second slice handles only the next five records"
    );
    let last: FailedSlice = sweep.slice(5, now);
    assert_eq!(
        (
            last.entries,
            last.opens,
            last.stats,
            last.removals,
            last.ended
        ),
        (2, 2, 2, 2, true),
        "the last slice handles the two records left"
    );
    assert_eq!(
        first.entries + second.entries + last.entries,
        planted,
        "the slices read every record once"
    );
    assert!(
        std::fs::read_dir(state_directory(work.as_path(), FAILED))
            .expect("the failed folder")
            .next()
            .is_none(),
        "every record of a gone worktree went"
    );
    remove(root.as_path());
}

/// A record of one kind whose worktree is `repository`,
/// with the given tries.
fn item_of(
    kind: WorkKind,
    repository: &Path,
    parent: &str,
    tries: u32,
) -> WorkItem {
    return WorkItem {
        kind,
        repository: repository.to_path_buf(),
        git_dir: PathBuf::from("/fixture/common"),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::from(parent),
        created: String::from("2026-12-25T00:00:00.000Z"),
        tries,
        transport: false,
    };
}

/// Write one failed record into the work directory's `failed` folder.
fn write_failed(
    work: &Path,
    item: &WorkItem,
    text: &str,
) {
    let folder: PathBuf = state_directory(work, FAILED);
    std::fs::create_dir_all(folder.as_path()).expect("the failed folder");
    std::fs::write(folder.join(item.id().as_str()).as_path(), text).expect("the record");
}

/// A record that failed now,
/// keeping the reason `reason`.
fn failed_now(
    work: &Path,
    item: &WorkItem,
    reason: &str,
) {
    write_failed(
        work,
        item,
        item.encode_failed(reason, now_iso().as_str()).as_str(),
    );
}

#[test]
fn a_failed_record_whose_worktree_is_gone_goes_at_once() {
    let root: PathBuf = fixture("failed-sweep-gone");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let gone: PathBuf = root.join("worktrees/gone");
    let item: WorkItem = item_of(WorkKind::Relink, gone.as_path(), "p", 0);
    failed_now(work.as_path(), &item, "the tool failed");
    assert!(
        state_directory(work.as_path(), FAILED)
            .join(item.id())
            .is_file(),
        "the record stands before the sweep"
    );
    let removed: Vec<String> = sweep_failed_records(work.as_path(), SystemTime::now());
    assert_eq!(removed, vec![item.id()]);
    assert!(
        !state_directory(work.as_path(), FAILED)
            .join(item.id())
            .is_file(),
        "a record whose worktree is gone is removed at once"
    );
    remove(root.as_path());
}

#[test]
fn a_failed_record_whose_worktree_stands_goes_after_the_finished_record_time() {
    let root: PathBuf = fixture("failed-sweep-stands");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let standing: PathBuf = root.join("worktrees/standing");
    std::fs::create_dir_all(standing.as_path()).expect("the worktree");
    let item: WorkItem = item_of(WorkKind::Relink, standing.as_path(), "p", 0);
    failed_now(work.as_path(), &item, "the tool failed");
    let now: SystemTime = SystemTime::now();
    let kept: Vec<String> = sweep_failed_records(work.as_path(), now);
    assert!(
        kept.is_empty(),
        "a young record of a standing worktree stays"
    );
    let later: SystemTime = now + A_FINISHED_RECORD_IS_READ + Duration::from_secs(1);
    let removed: Vec<String> = sweep_failed_records(work.as_path(), later);
    assert_eq!(removed, vec![item.id()]);
    assert!(
        !state_directory(work.as_path(), FAILED)
            .join(item.id())
            .is_file(),
        "past the finished record time the record goes"
    );
    remove(root.as_path());
}

#[test]
fn a_removal_an_earlier_release_refused_stays_until_the_finished_record_time() {
    let root: PathBuf = fixture("failed-sweep-requeueable");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let target: PathBuf = root.join("worktrees/refused");
    std::fs::create_dir_all(target.as_path()).expect("the worktree folder");
    let item: WorkItem = WorkItem {
        kind: WorkKind::SubvolumeDelete,
        repository: root.join("worktrees"),
        git_dir: git_dir.clone(),
        branch_ref: String::from(WORKTREE_REMOVAL_REFERENCE),
        oid: String::from("a".repeat(64)),
        parent: target.display().to_string(),
        created: now_iso(),
        tries: 0,
        transport: false,
    };
    failed_now(work.as_path(), &item, "the removal failed");
    let now: SystemTime = SystemTime::now();
    let kept: Vec<String> = sweep_failed_records(work.as_path(), now);
    assert!(
        kept.is_empty(),
        "a removal a person's command can queue again stays until the time"
    );
    let later: SystemTime = now + A_FINISHED_RECORD_IS_READ + Duration::from_secs(1);
    let removed: Vec<String> = sweep_failed_records(work.as_path(), later);
    assert_eq!(removed, vec![item.id()]);
    remove(root.as_path());
}

#[test]
fn the_doctor_lines_count_each_kind_and_name_the_most_frequent_reason() {
    let root: PathBuf = fixture("failed-doctor-lines");
    let git_dir: PathBuf = root.join("git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the git directory");
    let work: PathBuf = work_directory(git_dir.as_path());
    let standing: PathBuf = root.join("worktree");
    std::fs::create_dir_all(standing.as_path()).expect("the worktree");
    let relink_a: WorkItem = item_of(WorkKind::Relink, standing.as_path(), "p", 0);
    let relink_b: WorkItem = WorkItem {
        oid: String::from("1111111111111111111111111111111111111111"),
        ..relink_a.clone()
    };
    let relink_c: WorkItem = WorkItem {
        oid: String::from("2222222222222222222222222222222222222222"),
        ..relink_a.clone()
    };
    let push: WorkItem = item_of(WorkKind::Push, standing.as_path(), "p", 0);
    failed_now(work.as_path(), &relink_a, "the first reason");
    failed_now(work.as_path(), &relink_b, "the first reason");
    failed_now(work.as_path(), &relink_c, "another reason");
    failed_now(work.as_path(), &push, "the push reason");
    let old: WorkItem = item_of(WorkKind::Trash, standing.as_path(), "p", 0);
    write_failed(
        work.as_path(),
        &old,
        old.encode_failed("an old reason", "2000-01-01T00:00:00.000Z")
            .as_str(),
    );
    let lines: String = failed_work_lines(git_dir.as_path(), SystemTime::now());
    let shown: Vec<&str> = lines.lines().collect();
    assert_eq!(
        shown.len(),
        2,
        "one line for each kind that failed lately: {lines}"
    );
    assert!(
        lines.contains(
            "failed work records: relink: 3 failed lately, most often because: the first reason"
        ),
        "{lines}"
    );
    assert!(
        lines.contains(
            "failed work records: push: 1 failed lately, most often because: the push reason"
        ),
        "{lines}"
    );
    assert!(
        !lines.contains("trash"),
        "a record from before the finished record time is not counted: {lines}"
    );
    assert!(
        !lines.contains(relink_a.id().as_str()),
        "the report does not list the records one by one: {lines}"
    );
    remove(root.as_path());
}
