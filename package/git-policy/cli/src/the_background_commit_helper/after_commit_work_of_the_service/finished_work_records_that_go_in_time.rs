//! What:
//!  The sweep that removes finished work records from a work directory's `done` folder
//!  once the longest reader that can still look for them no longer needs them.
//! Why:
//!  `done` is written by every settled item of the service and read by no drain,
//!  so before this file it only grew:
//!  the main checkout held 56,879 records on 2026-12-25,
//!  52,694 of them older than a day.
//!  Every reader needs a finished record only while a command or a person can still use it:
//!  - a record that must not be queued twice is read by `write_the_round`
//!    (`work_item_enqueue.rs:248`),
//!    `settled_or_taken` (`work_item_holding.rs:476`),
//!    `existing_removal_of_this_worktree` (`worktree_remove_hand_over_queue_and_wake.rs:446`),
//!    and `state_of_leftover` (`worktree_removal_leftover_records.rs:198`);
//!    the removal records are keyed by the worktree's own identity since 0.6.1-alpha.145,
//!    so a new worktree at an old path has a new key and the old record blocks nothing.
//!  - a caller that waits for its answer waits at most `A_FINISHED_RECORD_IS_READ`
//!    (the commit client's whole life,
//!    `longest_waits.rs:1025`);
//!    `doctor` reads the `failed` folder only,
//!    and no `done` record is in its report.
//!  - a person reads a `done` record a merge's notice names (`worktree_landed_sweep_notice.rs:183`),
//!    and the same life of a command covers the notice and its next command.
//!  So each kind's age is the longest reader's wait,
//!    named and reasoned beside it below.
//!  A slice removes a bounded number of records with a lowered disk priority,
//!  so the first pass over tens of thousands of old records holds up no command and starts no burst of disk work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = FinishedRecordsSweep.begin(workDir); const slice = sweep.slice(limit, now, wallNow);
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::A_FINISHED_RECORD_IS_READ;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    state_directory,
};
use std::fs::{
    ReadDir,
    read_dir,
    remove_file,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  How long a finished push record is kept.
/// Why:
///   `write_the_round` (`work_item_enqueue.rs:248`) and `settled_or_taken` (`work_item_holding.rs:476`)
///   read it to refuse a repeated landing of the same commit on the same branch,
///   and a command can repeat that inside the whole life of its answer wait,
///   `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_PUSH_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished review record is kept.
/// Why:
///   Only `write_the_round` (`work_item_enqueue.rs:248`) reads it,
///  to refuse queuing the same commit's review again,
///   and a repeated landing lives no longer than `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REVIEW = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_REVIEW_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished maintenance record is kept.
/// Why:
///   Only `write_the_round` (`work_item_enqueue.rs:248`) reads it,
///  to refuse queuing the same maintenance again,
///   and a repeated landing lives no longer than `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAINTENANCE = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_MAINTENANCE_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished trash record is kept.
/// Why:
///   Only `write_the_round` (`work_item_enqueue.rs:248`) reads it,
///  to refuse emptying the same folder again,
///   and a repeated landing lives no longer than `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRASH = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_TRASH_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished prewarm record is kept.
/// Why:
///   Only `write_the_round` (`work_item_enqueue.rs:248`) reads it,
///  to refuse filling the same build directory again,
///   and a repeated add lives no longer than `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREWARM = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_PREWARM_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished relink record is kept.
/// Why:
///   `write_the_round` (`work_item_enqueue.rs:248`) reads it to refuse relinking the same worktree again,
///   and the add's hand-over lives no longer than `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELINK = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_RELINK_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished removal record is kept.
/// Why:
///   `existing_removal_of_this_worktree` (`worktree_remove_hand_over_queue_and_wake.rs:446`)
///   and `enqueue_worktree_removal_again` (`work_item_enqueue.rs:248`) read a finished removal only while its folder is gone;
///   since 0.6.1-alpha.145 the record is keyed by the worktree's own identity,
///   so a new worktree at the same path has another key and is not refused by the old record,
///   and the record is needed only while another command may repeat the hand-over inside `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVAL = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_REMOVAL_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished snapshot-ahead record is kept.
/// Why:
///   Only `write_the_round` (`work_item_enqueue.rs:248`) reads it,
///  to refuse asking the same random request again,
///   and the add's wait for its answer ends inside `A_FINISHED_RECORD_IS_READ`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_AHEAD = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_SNAPSHOT_AHEAD_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished landed-sweep record is kept.
/// Why:
///   `state_of_leftover` (`worktree_removal_leftover_records.rs:198`) reads it to keep from queuing one leftover look twice,
///   and a merge's notice names it to the person (`worktree_landed_sweep_notice.rs:183`);
///   the next command's life is `A_FINISHED_RECORD_IS_READ`,
///   and a moved `main` requeues the look by deleting the settled record itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LANDED_SWEEP = A_FINISHED_RECORD_IS_READ;
/// ```
pub(crate) const A_FINISHED_LANDED_SWEEP_RECORD_IS_KEPT: Duration = A_FINISHED_RECORD_IS_READ;

/// What:
///  How long a finished record of one kind is kept.
/// Why:
///   Each kind's longest reader sets its age,
///   and every age is a named constant with that reader's reason beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ageOf = (kind) => ({ push: PUSH, review: REVIEW, ... }[kind.name()]);
/// ```
pub(crate) fn age_of_finished_record(kind: WorkKind) -> Duration {
    return match kind {
        WorkKind::Review => A_FINISHED_REVIEW_RECORD_IS_KEPT,
        WorkKind::Push => A_FINISHED_PUSH_RECORD_IS_KEPT,
        WorkKind::Maintenance => A_FINISHED_MAINTENANCE_RECORD_IS_KEPT,
        WorkKind::Trash => A_FINISHED_TRASH_RECORD_IS_KEPT,
        WorkKind::Prewarm => A_FINISHED_PREWARM_RECORD_IS_KEPT,
        WorkKind::Relink => A_FINISHED_RELINK_RECORD_IS_KEPT,
        WorkKind::SubvolumeDelete => A_FINISHED_REMOVAL_RECORD_IS_KEPT,
        WorkKind::SnapshotAhead => A_FINISHED_SNAPSHOT_AHEAD_RECORD_IS_KEPT,
        WorkKind::LandedSweep => A_FINISHED_LANDED_SWEEP_RECORD_IS_KEPT,
    };
}

/// What:
///  The kind a finished record's file name begins with,
///  or nothing when no kind names it.
/// Why:
///  Every record's id is its kind's name and a hyphen before the rest,
///  so the age is chosen without opening the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kindOfName = (name) => WorkKind.fromName(name.split('-')[0]);
/// ```
fn kind_of_name(name: &str) -> Option<WorkKind> {
    for kind in [
        WorkKind::Review,
        WorkKind::Push,
        WorkKind::Maintenance,
        WorkKind::Trash,
        WorkKind::Prewarm,
        WorkKind::Relink,
        WorkKind::SubvolumeDelete,
        WorkKind::SnapshotAhead,
        WorkKind::LandedSweep,
    ] {
        if name.starts_with(format!("{}-", kind.name()).as_str()) {
            return Some(kind);
        }
    }
    return None;
}

/// What:
///  Whether a finished record written at `written` is at least `age` before `now`.
/// Why:
///   A time in the future or one that cannot be read is not old enough to remove a record for,
///   so a clock that jumped back removes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oldEnough = (written, now, age) => written !== undefined && now.durationSince(written) >= age;
/// ```
fn wall_old_enough(
    written: Option<SystemTime>,
    now: SystemTime,
    age: Duration,
) -> bool {
    let Some(stamp) = written else {
        return false;
    };
    return match now.duration_since(stamp) {
        Ok(elapsed) => elapsed >= age,
        Err(_in_future) => false,
    };
}

/// What:
///  Whether a finished record's own clock reading says a reader of it is gone,
///  or its wall time says so when it carries no reading.
/// Why:
///   A record settled in this boot carries the reading of the clocks it was settled by,
///   so a wall clock that stepped forward does not make a record a living command still waits for look old.
///   A reading of an earlier boot of the same machine is past at once,
///   because a restart ended every reader of that boot.
///   A record with no reading,
///  written before this release stamped settled records,
///  is judged by its file time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const old = (reading, modified, now, age) => reading
///   ? (now.isPastTheBootOf(reading) || now.elapsedSince(reading) >= age)
///   : wallOldEnough(modified, now.wall, age);
/// ```
fn finished_record_old_enough(
    reading: Option<ClaimTime>,
    modified: Option<SystemTime>,
    now: &ClaimTime,
    wall_now: SystemTime,
    age: Duration,
) -> bool {
    let Some(written) = reading else {
        return wall_old_enough(modified, wall_now, age);
    };
    if now.is_past_the_boot_of(&written) {
        return true;
    }
    return now.elapsed_since(&written) >= age;
}

/// What:
///  What one slice of the finished-records sweep did:
///  how many entries it met,
///  how many records it opened,
///  how many entries it stated,
///  how many records it removed,
///  their ids,
///  and whether the folder has no entry left.
/// Why:
///   The service reads a slice at a time so old records do not hold up work a person waits for,
///   and a control counts what one pass costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FinishedSlice = { entries: number; opens: number; stats: number; removals: number; removed: string[]; ended: boolean };
/// ```
pub(crate) struct FinishedSlice {
    /// How many directory entries the slice met.
    pub(crate) entries: usize,
    /// How many records were opened for reading.
    pub(crate) opens: usize,
    /// How many entries had their metadata read.
    pub(crate) stats: usize,
    /// How many records were removed.
    pub(crate) removals: usize,
    /// The ids of the records removed by this slice.
    pub(crate) removed: Vec<String>,
    /// Whether the folder has no entry left to read.
    pub(crate) ended: bool,
}

/// What:
///  A sweep of a work directory's `done` folder that reads and removes a bounded slice at a time.
/// Why:
///   The first pass over tens of thousands of old records must hold up no command and start no burst of disk work.
///   The open listing keeps its place between slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FinishedRecordsSweep { listing: Dir; slice(limit, now, wallNow): FinishedSlice }
/// ```
pub(crate) struct FinishedRecordsSweep {
    /// The folder's open listing,
    /// which keeps its place between slices.
    listing: ReadDir,
}

impl FinishedRecordsSweep {
    /// What:
    ///  Begin a sweep of the `done` folder of `work_dir`,
    ///  or nothing when that folder cannot be listed.
    /// Why:
    ///   A folder that is missing or cannot be read holds nothing this sweep can judge.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const sweep = FinishedRecordsSweep.begin(workDir);
    /// ```
    pub(crate) fn begin(work_dir: &Path) -> Option<Self> {
        let folder: PathBuf = state_directory(work_dir, DONE);
        let listing: ReadDir = read_dir(folder.as_path()).ok()?;
        return Some(Self {
            listing,
        });
    }

    /// What:
    ///  Judge at most `limit` entries of the folder against `now`.
    /// Why:
    ///   Each slice opens,
    ///  states and removes at most its own entries,
    ///   so a pause between slices leaves the disk to work a person waits for.
    ///   A record another service removed first is no error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const slice = sweep.slice(limit, now);
    /// ```
    pub(crate) fn slice(
        &mut self,
        limit: usize,
        now: &ClaimTime,
        wall_now: SystemTime,
    ) -> FinishedSlice {
        let mut slice: FinishedSlice = FinishedSlice {
            entries: 0,
            opens: 0,
            stats: 0,
            removals: 0,
            removed: Vec::new(),
            ended: false,
        };
        let mut taken: usize = 0;
        while taken < limit {
            let next = self.listing.next();
            let Some(entry) = next else {
                slice.ended = true;
                break;
            };
            taken += 1;
            slice.entries += 1;
            let Ok(record_entry) = entry else {
                continue;
            };
            let name: String = record_entry.file_name().to_string_lossy().into_owned();
            if is_a_staging_name(name.as_str()) {
                continue;
            }
            let Some(kind) = kind_of_name(name.as_str()) else {
                continue;
            };
            let age: Duration = age_of_finished_record(kind);
            slice.stats += 1;
            let modified: Option<SystemTime> = record_entry
                .metadata()
                .ok()
                .and_then(|meta| return meta.modified().ok());
            if !wall_old_enough(modified, wall_now, age) {
                continue;
            }
            let path: PathBuf = record_entry.path();
            slice.opens += 1;
            let reading: Option<ClaimTime> = match read_plain_text(path.as_path()) {
                Ok(text) => WorkItem::settled_at_of(text.as_str()),
                Err(_unreadable) => None,
            };
            if !finished_record_old_enough(reading, modified, now, wall_now, age) {
                continue;
            }
            if remove_file(path.as_path()).is_ok() {
                slice.removals += 1;
                slice.removed.push(name);
            }
        }
        return slice;
    }
}

/// What:
///  Remove every finished record of `work_dir` that no reader needs any more,
///  answering the ids of those it removed.
/// Why:
///   The whole sweep as one call is used by controls and one-off callers;
///   the service uses `FinishedRecordsSweep` so each slice can pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removed = sweep_finished_records(workDir, now, wallNow);
/// ```
#[cfg(test)]
pub(crate) fn sweep_finished_records(
    work_dir: &Path,
    now: &ClaimTime,
    wall_now: SystemTime,
) -> Vec<String> {
    let mut removed: Vec<String> = Vec::new();
    let Some(mut sweep) = FinishedRecordsSweep::begin(work_dir) else {
        return removed;
    };
    loop {
        let slice: FinishedSlice = sweep.slice(usize::MAX, now, wall_now);
        removed.extend(slice.removed);
        if slice.ended {
            break;
        }
    }
    return removed;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "finished_work_records_that_go_in_time_tests.rs"]
mod tests;
