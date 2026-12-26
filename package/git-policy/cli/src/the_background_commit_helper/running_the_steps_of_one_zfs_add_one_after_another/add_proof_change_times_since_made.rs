//! What:
//!  The question a settle asks of a mounted clone that counts more written space than when it was made:
//!  did any entry's change time move since?
//! Why:
//!  ZFS raises the count on its own too,
//!  for files no entry of the clone names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const watch = noEntryChangedSinceItWasMade(place, record); // throws why the clone must be compared
//! ```

/// Import when the clone was made.
/// What:
///  `when_the_copy_was_made` reads the clocks the add recorded.
/// Why:
///  Change times are compared with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whenTheCopyWasMade } from './add_proof_clone_written_record';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::when_the_copy_was_made;
/// Import the place of one proof.
/// What:
///  `TheProofPlace` gathers the record folder,
///  the slot,
///  its path and the pool device.
/// Why:
///  The walk runs at the slot's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheProofPlace } from './add_proof_objects';
/// ```
use super::add_proof_objects::TheProofPlace;
/// Import the clocks now and whether change times can be compared.
/// What:
///  `read_when_now` reads the clocks,
///  and `why_change_times_cannot_say` answers a reason or nothing.
/// Why:
///  A restart or a clock set back ends the comparison of change times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWhenNow, whyChangeTimesCannotSay } from './add_proof_when_a_clone_was_made';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_when_a_clone_was_made::{
    read_when_now,
    why_change_times_cannot_say,
};
/// Import the watch the walk leaves.
/// What:
///  `WritesAfterTheComparison` holds a write watch on every folder of a clone.
/// Why:
///  The walk arms it,
///  and the settle asks it after the unmount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WritesAfterTheComparison } from './add_proof_writes_after_the_comparison';
/// ```
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
/// Import the type of a change time.
/// What:
///  `ChangeTime` is seconds and nanoseconds since 1970.
/// Why:
///  The time of the copy's making is answered in the form the change times have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangeTime } from './add_proof_watching_every_folder';
/// ```
use super::add_proof_watching_every_folder::ChangeTime;
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  The record of the clone's making is read for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the timing of one step.
/// What:
///  `begin_step` and `end_step` time a named step of the add.
/// Why:
///  The walk shows in the add's timing record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beginStep, endStep } from './add_timing_steps';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};

/// What:
///  The time from which a change in the copy counts,
///  when the recorded clocks still allow comparing change times with it.
/// Why:
///  The walk and the question to the pool both compare with this one time.
///
/// # Errors
/// The sentence saying why change times cannot be compared with the copy's making.
pub(crate) fn the_time_a_change_counts_from(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<ChangeTime, String> {
    let Some(made) = when_the_copy_was_made(place.home, place.slot, record) else {
        return Err(String::from(
            "the copy counts more written space than when it was made, and its record does not say when that was",
        ));
    };
    let Some(now) = read_when_now() else {
        return Err(String::from("the computer's clocks cannot be read"));
    };
    if let Some(reason) = why_change_times_cannot_say(&made, &now) {
        return Err(String::from(reason));
    }
    // The clock is the change times' own, so its whole seconds and nanoseconds compare with theirs.
    let (Ok(seconds), Ok(nanoseconds)) = (
        i64::try_from(made.realtime / 1_000_000_000),
        i64::try_from(made.realtime % 1_000_000_000),
    ) else {
        return Err(String::from(
            "the recorded time of the copy is out of range",
        ));
    };
    return Ok((seconds, nanoseconds));
}

/// What:
///  Walk the mounted copy for an entry changed since it was made,
///  and answer the watch the walk left on its folders when there is none.
/// Why:
///  The written space rose,
///  and ZFS raises it too for files nobody can see.
///  The watch holds every change made while the walk runs and until the unmount.
///
/// # Errors
/// The sentence saying why the change times cannot show the copy untouched.
pub(crate) fn no_entry_changed_since_it_was_made(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<WritesAfterTheComparison, String> {
    let since: ChangeTime = the_time_a_change_counts_from(place, record)?;
    let entered: bool = begin_step("zfsProofChangeTimes");
    let walked: Result<(WritesAfterTheComparison, Option<Vec<u8>>), String> =
        WritesAfterTheComparison::watch_every_folder_reading_change_times(place.destination, since);
    end_step(entered);
    let (watch, changed) = walked?;
    return match changed {
        None => Ok(watch),
        Some(path) if path.is_empty() => Err(String::from(
            "the copy's own folder was changed since the copy was made",
        )),
        Some(path) => Err(format!(
            "`{}` was changed since the copy was made",
            String::from_utf8_lossy(path.as_slice())
        )),
    };
}
