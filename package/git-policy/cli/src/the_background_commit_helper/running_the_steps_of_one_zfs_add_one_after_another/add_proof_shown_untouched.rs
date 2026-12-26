//! What:
//!  Showing a mounted copy that counts more written space than when it was made untouched,
//!  by the pool's list of rewritten objects or by the walk of every change time,
//!  and asking once more after its unmount.
//! Why:
//!  ZFS raises the written space on its own too,
//!  for files no entry of the copy names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shown = showTheMountedCopyUntouched(place, record); // throws why the copy must be compared
//! unmount();
//! const reason = whyItChangedSinceItWasShown(shown, record);
//! ```

/// Import the walk and the time a change counts from.
/// What:
///  `the_time_a_change_counts_from` reads when the copy was made,
///  and `no_entry_changed_since_it_was_made` walks the copy.
/// Why:
///  Both ways compare with the one time,
///  and the walk answers where the pool cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noEntryChangedSinceItWasMade, theTimeAChangeCountsFrom } from './add_proof_change_times_since_made';
/// ```
use super::add_proof_change_times_since_made::{
    no_entry_changed_since_it_was_made,
    the_time_a_change_counts_from,
};
/// Import the question to the pool.
/// What:
///  `what_the_pool_says_changed` asks which rewritten objects of the copy are as new as the copy,
///  and `WhatTheObjectsSay` is its answer.
/// Why:
///  It takes a fraction of the walk's time where the account may ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatThePoolSaysChanged, type WhatTheObjectsSay } from './add_proof_no_object_changed_since_it_was_made';
/// ```
use super::add_proof_no_object_changed_since_it_was_made::{
    WhatTheObjectsSay,
    what_the_pool_says_changed,
};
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
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::{
    ReadsWrittenSpace,
    say,
};
use super::add_proof_objects::TheProofPlace;
/// Import the type of a change time.
/// What:
///  `ChangeTime` is seconds and nanoseconds since 1970.
/// Why:
///  The time of the copy's making is kept for the second question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangeTime } from './add_proof_watching_every_folder';
/// ```
use super::add_proof_watching_every_folder::ChangeTime;
/// Import the watch the walk leaves.
/// What:
///  `WritesAfterTheComparison` holds a write watch on every folder of a copy,
///  and `LateChange` is one change it saw.
/// Why:
///  The walk's answer holds until the unmount only with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WritesAfterTheComparison, type LateChange } from './add_proof_writes_after_the_comparison';
/// ```
use super::add_proof_writes_after_the_comparison::{
    LateChange,
    WritesAfterTheComparison,
};
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  The clone's name and origin snapshot come from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the timing of one step.
/// What:
///  `begin_step` and `end_step` time a named step of the add,
///  and `note` keeps a fact beside them.
/// Why:
///  The question to the pool shows in the add's timing record with what it counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beginStep, endStep, note } from './add_timing_steps';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
    note,
};
/// What:
///  What showed a mounted copy untouched,
///  kept for the question after its unmount.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  Each way covers the time between the two in its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shown = { walk: Watch } | { pool: ChangeTime };
/// ```
pub(super) enum Shown {
    /// The walk read the change times and left its watch.
    Walk(WritesAfterTheComparison),
    /// The pool named no object changed since this time.
    Pool(ChangeTime),
}

/// What:
///  Ask the pool which rewritten objects changed since `since`,
///  timed and counted in the add's timing record.
/// Why:
///  The record shows the work the question did.
///
/// # Errors
/// The sentence saying why the pool cannot answer.
fn ask_the_pool(
    record: &BindingRecord,
    since: ChangeTime,
    counted_as: &str,
) -> Result<WhatTheObjectsSay, String> {
    let entered: bool = begin_step("zfsProofChangedObjects");
    let said: Result<WhatTheObjectsSay, String> = what_the_pool_says_changed(
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
        since,
    );
    end_step(entered);
    if let Ok(answer) = &said {
        note(counted_as, answer.asked.to_string().as_str());
    }
    return said;
}

/// The reason a changed path keeps the copy,
/// in the words the walk uses.
fn changed_since_it_was_made(path: &[u8]) -> String {
    if path.is_empty() || path == b"/" {
        return String::from("the copy's own folder was changed since the copy was made");
    }
    return format!(
        "`{}` was changed since the copy was made",
        String::from_utf8_lossy(path)
    );
}

/// What:
///  Whether every entry of the copy may be read to show it untouched.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  Reading every entry of a large checkout takes many minutes,
///  so it is done only where no person waits for the answer (issue 7310).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EveryEntry = 'may-be-read' | 'is-not-read-while-somebody-waits';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EveryEntry {
    /// The walk of every change time answers where the pool cannot.
    MayBeRead,
    /// Where the pool cannot answer,
    /// the copy is not shown untouched and the commit service looks through it later.
    IsNotReadWhileSomebodyWaits,
}

/// What:
///  Show a mounted copy that counts more written space than when it was made untouched:
///  by the pool's list of rewritten objects,
///  and by the walk of every change time where the pool cannot answer and the walk is allowed.
/// Why:
///  ZFS raises the count on its own too.
///
/// # Errors
/// The sentence saying why the copy is not shown untouched.
pub(super) fn show_the_mounted_copy_untouched(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
    every_entry: EveryEntry,
) -> Result<Shown, String> {
    let since: ChangeTime = the_time_a_change_counts_from(place, record)?;
    return match ask_the_pool(record, since, "zfsProofObjectsAskedMounted") {
        Ok(WhatTheObjectsSay {
            changed: None,
            asked: _,
        }) => Ok(Shown::Pool(since)),
        Ok(WhatTheObjectsSay {
            changed: Some(path),
            asked: _,
        }) => Err(changed_since_it_was_made(path.as_slice())),
        Err(reason) => {
            note("zfsProofObjectsUnavailable", reason.as_str());
            // `match` takes the two variants apart.
            match every_entry {
                EveryEntry::MayBeRead => Ok(Shown::Walk(no_entry_changed_since_it_was_made(
                    place, record,
                )?)),
                // `format!` builds a new owned text with the reason in it.
                EveryEntry::IsNotReadWhileSomebodyWaits => Err(format!(
                    "the pool cannot say which objects of the copy changed ({reason}), and every entry is not read while you wait"
                )),
            }
        }
    };
}

/// What:
///  Why the unmounted copy is no longer shown untouched,
///  or nothing when it still is.
///  A walk's watch holds every change made since the walk,
///  a write through a mapping included:
///  the mapping's last release reports the file closed after writing.
///  The pool is asked again as before.
/// Why:
///  A writer may have written between the first answer and the unmount.
///
/// # Errors
/// The walk's watch cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whyItChangedSinceItWasShown(shown: Shown, record): string | undefined
/// ```
pub(super) fn why_it_changed_since_it_was_shown(
    shown: Shown,
    record: &BindingRecord,
) -> Result<Option<String>, String> {
    return match shown {
        Shown::Walk(watch) => {
            let late: Option<LateChange> = watch.what_changed_since_it_was_armed()?;
            Ok(late.map(the_reason_of_a_late_change))
        }
        Shown::Pool(since) => Ok(
            match ask_the_pool(record, since, "zfsProofObjectsAskedUnmounted") {
                Ok(WhatTheObjectsSay {
                    changed: None,
                    asked: _,
                }) => None,
                Ok(WhatTheObjectsSay {
                    changed: Some(path),
                    asked: _,
                }) => Some(changed_since_it_was_made(path.as_slice())),
                Err(reason) => Some(reason),
            },
        ),
    };
}

/// The reason a change the walk's watch saw keeps the copy.
fn the_reason_of_a_late_change(change: LateChange) -> String {
    let path: String = match change.path {
        Some(path) => String::from_utf8_lossy(path.as_slice()).into_owned(),
        None => String::from("the copy's own folder"),
    };
    return format!("`{path}` was changed while the copy's change times were read");
}

/// What:
///  Whether the copy still counts the written space it had when it was made.
///  A read that fails is said and answers no.
/// Why:
///  Only the very same value proves nobody wrote:
///  every change to a file rewrites its metadata in new space.
pub(super) fn the_copy_holds_what_it_was_made_with(
    pool: &dyn ReadsWrittenSpace,
    slot: &str,
    record: &BindingRecord,
    made_with: u64,
) -> bool {
    return match pool.written_after_a_sync(
        record.pool.as_str(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    ) {
        Ok(now) if now == made_with => true,
        Ok(now) => {
            say(format!(
                "the first copy for `{slot}` counts {now} bytes as written and counted {made_with} when it was made, so something may have written into it"
            )
            .as_str());
            false
        }
        Err(reason) => {
            say(format!(
                "the pool cannot say what was written into the first copy for `{slot}` ({reason})"
            )
            .as_str());
            false
        }
    };
}

/// The written space the copy counts now,
/// or the sentence saying why the pool cannot say.
pub(super) fn written_now(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<u64, String> {
    return match place.device.written_after_a_sync(
        record.pool.as_str(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    ) {
        Ok(written) => Ok(written),
        Err(reason) => Err(format!(
            "the pool cannot say what was written into the copy ({reason})"
        )),
    };
}
