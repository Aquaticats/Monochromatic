//! What:
//!  The two readers of a work directory's `failed` folder:
//!  the sweep that removes a failed record once nothing can use it any more,
//!  and the lines `doctor` prints about the failures that are still recent,
//!  one line for each kind with its count and its most frequent reason.
//! Why:
//!  `failed` is written by every kind of the service's work and read by no drain,
//!  so before this file it only grew;
//!  a person who asks `doctor` what failed lately needs a summary rather than a page of records.
//!  A failed record is kept while its worktree still stands,
//!  for the same time a finished record is kept,
//!  because a person's command may still put a removal an earlier release refused back in the queue.
//!  A record whose worktree is gone,
//!  or whose target path for a removal is gone,
//!  can be used by nothing,
//!  so it goes at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removed = sweepFailedRecords(workDir, now); const lines = failedWorkLines(gitDir, now);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_bounds_of_one_entry::MESSAGE_LIMIT;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::one_line;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::{
    GoneBecause,
    Mounts,
    Proof,
    prove,
    the_mounts,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    state_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::is_where_drives_are_mounted;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The reason a record written into `failed` carries when no handler supplied one.
/// Why:
///   Every failed record says why it failed and when,
///  even when its try ran out and no tool answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GAVE_UP_REASON = 'the commit service gave up on this record after its last try';
/// ```
pub(crate) const GAVE_UP_REASON: &str =
    "the commit service gave up on this record after its last try";

/// What:
///  The reason a record the service refused to run carries in `failed`.
/// Why:
///   A record whose repository,
///  Git directory,
///  reference or commit does not fit this place is failed for good,
///   and its record says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNACCEPTABLE_REASON = 'the record is not acceptable for this work directory';
/// ```
pub(crate) const UNACCEPTABLE_REASON: &str = "the record is not acceptable for this work directory";

/// The prefix every doctor line about failed work records carries.
const DOCTOR_PREFIX: &str = "git monochromatic-git-policy-cli doctor: ";

/// What:
///  The path whose absence means nothing can use a failed record any more.
/// Why:
///   A subvolume delete names the thing it deletes in `parent`,
///   while every other kind names its worktree root in `repository`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordPath = (item) => item.kind === 'subvolume-delete' ? item.parent : item.repository;
/// ```
fn record_path(item: &WorkItem) -> PathBuf {
    if item.kind == WorkKind::SubvolumeDelete {
        return PathBuf::from(item.parent.as_str());
    }
    return item.repository.clone();
}

/// What:
///  Whether the path a failed record names is proven gone,
///  by the proof a removed repository's plans are judged by.
/// Why:
///   A missing path on a drive that is not mounted may come back,
///   and a record of work that may return is kept;
///   a path whose nearest existing folder is an ordinary folder that holds other entries is deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = (item, mounts) => { const p = recordPath(item); return !exists(p) && prove(p, mounts).gone !== undefined; };
/// ```
fn record_worktree_is_gone(
    item: &WorkItem,
    mounts: &dyn Mounts,
) -> bool {
    let path: PathBuf = record_path(item);
    if !path.is_absolute() {
        return false;
    }
    match std::fs::symlink_metadata(path.as_path()) {
        Ok(_found) => return false,
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return false,
        Err(_absent) => {}
    }
    return match prove(path.as_path(), None, mounts) {
        Proof::Gone(gone) => {
            gone.because == GoneBecause::MountedFilesystemRoot
                || !is_where_drives_are_mounted(gone.nearest.as_path())
        }
        Proof::MayReturn(_may_return) => false,
    };
}

/// What:
///  Whether `stamp` is at least `age` before `now`.
/// Why:
///   A time in the future,
///  or one that cannot be read,
///  is not old enough to remove a record for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oldEnough = (stamp, now, age) => stamp !== undefined && now - stamp >= age;
/// ```
fn old_enough(
    stamp: Option<SystemTime>,
    now: SystemTime,
    age: Duration,
) -> bool {
    let Some(written) = stamp else {
        return false;
    };
    return match now.duration_since(written) {
        Ok(elapsed) => elapsed >= age,
        Err(_in_future) => false,
    };
}

/// What:
///  The moment a failed record's text says it failed,
///  or the file's own modification time for a record an earlier release wrote.
/// Why:
///   New failed records carry `failedAt`,
///   and old ones are judged from the moment they were moved into the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureTime = (text, modified) => instantOfIso(failureFieldsOf(text).failedAt ?? '') ?? modified;
/// ```
fn failure_time_of(
    text: &str,
    modified: Option<SystemTime>,
) -> Option<SystemTime> {
    let failed_at: Option<String> = WorkItem::failure_fields_of(text).and_then(|(_reason, at)| at);
    if let Some(stamp) = failed_at
        && let Some(instant) = instant_of_iso(stamp.as_str())
    {
        return Some(instant);
    }
    return modified;
}

/// What:
///  Removes the failed records of `work_dir` that nothing can use any more,
///  answering the ids of those it removed.
/// Why:
///   A record whose worktree is gone goes at once;
///   one whose worktree still stands goes after the time a finished record is kept,
///   which is the same constant the package already uses for finished records.
///   A person's command can still put a refused removal back in the queue until then,
///   so it is kept until that time as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = sweepFailedRecords(workDir, now); // for each failed record: gone || now - failedAt >= A_FINISHED_RECORD_IS_READ
/// ```
pub(crate) fn sweep_failed_records(
    work_dir: &Path,
    now: SystemTime,
) -> Vec<String> {
    let mut removed: Vec<String> = Vec::new();
    let folder: PathBuf = state_directory(work_dir, FAILED);
    let Ok(listing) = std::fs::read_dir(folder.as_path()) else {
        return removed;
    };
    let mounts = the_mounts();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if is_a_staging_name(name.as_str()) {
            continue;
        }
        let path: PathBuf = entry.path();
        let modified: Option<SystemTime> = entry.metadata().ok().and_then(|meta| meta.modified().ok());
        let Ok(text) = read_plain_text(path.as_path()) else {
            if old_enough(modified, now, A_FINISHED_RECORD_IS_READ) {
                let _unlinked = std::fs::remove_file(path.as_path());
            }
            continue;
        };
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            if old_enough(modified, now, A_FINISHED_RECORD_IS_READ) {
                let _unlinked = std::fs::remove_file(path.as_path());
            }
            continue;
        };
        let gone: bool = record_worktree_is_gone(&item, &mounts);
        let old: bool = old_enough(
            failure_time_of(text.as_str(), modified),
            now,
            A_FINISHED_RECORD_IS_READ,
        );
        if gone || old {
            if std::fs::remove_file(path.as_path()).is_ok() {
                removed.push(name);
            }
        }
    }
    return removed;
}

/// What:
///  How many records of each kind failed lately,
///  by the kind's name.
/// Why:
///   The doctor prints one line per kind from this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counts = new Map<string, number>();
/// ```
fn recent_counts(
    work_dir: &Path,
    now: SystemTime,
) -> BTreeMap<String, (usize, BTreeMap<String, usize>)> {
    let mut counts: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    let folder: PathBuf = state_directory(work_dir, FAILED);
    let Ok(listing) = std::fs::read_dir(folder.as_path()) else {
        return counts;
    };
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if is_a_staging_name(name.as_str()) {
            continue;
        }
        let Ok(text) = read_plain_text(entry.path().as_path()) else {
            continue;
        };
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        let modified: Option<SystemTime> = entry.metadata().ok().and_then(|meta| meta.modified().ok());
        let Some(changed) = failure_time_of(text.as_str(), modified) else {
            continue;
        };
        let recent: bool = match now.duration_since(changed) {
            Ok(age) => age <= A_FINISHED_RECORD_IS_READ,
            Err(_in_future) => true,
        };
        if !recent {
            continue;
        }
        let reason: String = WorkItem::failure_fields_of(text.as_str())
            .and_then(|(last_failure, _at)| last_failure)
            .unwrap_or_else(|| String::from("no reason recorded"));
        let entry_counts = counts
            .entry(String::from(item.kind.name()))
            .or_insert_with(|| (0, BTreeMap::new()));
        entry_counts.0 += 1;
        let seen: usize = entry_counts.1.get(reason.as_str()).copied().unwrap_or(0);
        entry_counts.1.insert(reason, seen + 1);
    }
    return counts;
}

/// What:
///  The most frequent reason of a table of reason counts,
///  and its count.
/// Why:
///   Ties pick the reason that sorts first,
///  so every run prints the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let best = ['', 0]; for (const [reason, count] of reasons) if (count > best[1]) best = [reason, count]; return best;
/// ```
fn most_frequent(reasons: &BTreeMap<String, usize>) -> (String, usize) {
    let mut best_reason: String = String::new();
    let mut best_count: usize = 0;
    for (reason, count) in reasons {
        if *count > best_count {
            best_reason = reason.clone();
            best_count = *count;
        }
    }
    return (best_reason, best_count);
}

/// What:
///  The text `doctor` prints about failed work records of a Git directory:
///  one line for each kind that failed lately,
///  with how many failed and the reason that repeated most,
///  and nothing when none failed lately.
/// Why:
///   A person learns what is failing without a page per record,
///   and the most frequent reason is the one a repair is likely to meet.
///   Records that failed more than the time a finished record is kept in the past are not counted,
///   because the sweep is removing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let text = ''; for (const [kind, [count, reasons]] of counts) text += `${PREFIX}failed work records: ${kind}: ${count} failed lately, most often because: ${oneLine(best[0])}\n`;
/// ```
pub(crate) fn failed_work_lines(
    git_dir: &Path,
    now: SystemTime,
) -> String {
    let work_dir: PathBuf = work_directory(git_dir);
    let counts = recent_counts(work_dir.as_path(), now);
    let mut text: String = String::new();
    for (kind, (count, reasons)) in counts {
        let (reason, _times) = most_frequent(&reasons);
        let said: String = one_line(reason.as_str(), MESSAGE_LIMIT);
        text.push_str(
            format!(
                "{DOCTOR_PREFIX}failed work records: {kind}: {count} failed lately, most often because: {said}\n"
            )
            .as_str(),
        );
    }
    return text;
}

/// Controls of the failed records' reasons,
/// sweep and doctor lines stay out of the release executable.
#[cfg(test)]
#[path = "failed_work_records_that_say_why_and_go_in_time_tests.rs"]
mod tests;
