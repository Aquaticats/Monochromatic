//! What:
//!  Telling a copy nobody wrote into from one that somebody did,
//!  by the written space ZFS counted for it when it was made.
//! Why:
//!  OpenZFS writes a new clone's root block when the origin snapshot's write log header is not clean,
//!  so `written@<snapshot>` of a fresh copy need not be zero
//!  (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`).
//!  The value is read once before anybody can mount the copy and kept beside the add's other records,
//!  with the time it was read.
//!  A settle that finds the same value after the copy was unmounted destroys it at once.
//!  ZFS raises the value on its own too,
//!  when a mount frees files that were removed while a program held them open at the snapshot,
//!  so a higher value only asks the next question:
//!  did any entry's change time move since the copy was made?
//!  The pool is asked for the objects it rewrote since the copy's origin snapshot,
//!  where the account may ask that,
//!  and every entry is walked where it may not.
//!  A settle that finds none destroys the copy with no second copy to compare.
//!  Any other answer goes the way of the frozen proof,
//!  which compares,
//!  and the add's timing record says why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheWrittenSpaceOfANewClone(pool, home, slot, record);
//! const answer = unmountACloneNobodyWroteInto(place, record); // 'untouched' | 'prove-it' | 'held'
//! ```

use super::add_proof_change_times_since_made::{
    no_entry_changed_since_it_was_made,
    the_time_a_change_counts_from,
};
/// Import the question to the pool.
/// What:
///  `what_the_pool_says_changed` asks which rewritten objects of the clone are as new as the clone,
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
use super::add_proof_clone_written_record::{
    ReadsWrittenSpace,
    say,
    written_space_when_made,
};
use super::add_proof_shared_by_the_settle_and_the_comparison::{
    COMPARE_REASON_NOTE,
    sync_the_folder,
};
use super::add_proof_objects::TheProofPlace;
use super::add_proof_writes_after_the_comparison::{
    LateChange,
    WritesAfterTheComparison,
};
use super::add_proof_unmount::{
    AddedCloneUnmount,
    a_mount_is_asked_for,
    cancel_a_pending_mount,
    unmount_a_recorded_clone,
};
use super::add_proof_unmounted_clone::{
    mount_the_clone_at_its_slot,
    refuse_a_slot_that_holds_other_entries,
    the_clone_is_mounted,
    the_clone_stands,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
    note,
};
use std::path::{
    Path,
    PathBuf,
};

/// The hold-step word a guest control names to write into the copy after the read while it is mounted
/// and before its unmount.
const HOLD_BEFORE_THE_UNMOUNT_STEP: &str = "untouched-before-unmount";

/// The hold-step word a guest control names to stop a settle between the unmount and the last read.
const HOLD_AFTER_THE_UNMOUNT_STEP: &str = "untouched-unmounted";

/// What:
///  Whether the copy still counts the written space it had when it was made.
///  A read that fails is said and answers no.
/// Why:
///  Only the very same value proves nobody wrote:
///  every change to a file rewrites its metadata in new space.
pub(crate) fn the_copy_holds_what_it_was_made_with(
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
                "the first copy for `{slot}` counts {now} bytes as written and counted {made_with} when it was made, so something wrote into it. It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
            )
            .as_str());
            false
        }
        Err(reason) => {
            say(format!(
                "the pool cannot say what was written into the first copy for `{slot}` ({reason}). It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
            )
            .as_str());
            false
        }
    };
}

/// What:
///  What asking about an untouched copy came to.
/// Why:
///  A settle destroys at once,
///  proves the tree first,
///  or takes the way for a copy another mount namespace holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AsItWasMade = 'untouched' | 'prove-it' | 'held-by-another-namespace';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AsItWasMade {
    /// The copy is unmounted and nobody wrote into it,
    /// so it may be destroyed.
    Untouched,
    /// Nothing proves the copy untouched,
    /// so the frozen proof decides.
    ProveIt,
    /// Another mount namespace keeps the copy mounted.
    HeldByAnotherNamespace,
}

/// Wait at one step when a guest control names it.
fn hold_at(step: &str) -> Result<(), StepRefusal> {
    let stops: Stops = Stops::from_environment().map_err(StepRefusal::refused)?;
    return stops.hold(step).map_err(StepRefusal::refused);
}

/// Why a copy is compared after all,
/// said to the person and written in the add's timing record.
fn compare_after_all(
    slot: &str,
    reason: &str,
) -> AsItWasMade {
    note(COMPARE_REASON_NOTE, reason);
    say(format!(
        "the first copy for `{slot}` is not thrown away at once: {reason}. It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
    )
    .as_str());
    return AsItWasMade::ProveIt;
}

/// What:
///  What proves a mounted copy untouched,
///  decided before its unmount and asked again after it.
/// Why:
///  Each way covers the time between the two in its own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Proof = { writtenSpace: true } | { walk: Watch } | { pool: ChangeTime };
/// ```
enum Proof {
    /// The written space is what it was when the copy was made.
    WrittenSpace,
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
///  Show a mounted copy that counts more written space than when it was made untouched:
///  by the pool's list of rewritten objects,
///  and by the walk of every change time where the pool cannot answer.
/// Why:
///  ZFS raises the count on its own too.
///
/// # Errors
/// The sentence saying why the copy is not shown untouched.
fn show_the_mounted_copy_untouched(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<Proof, String> {
    let since: ChangeTime = the_time_a_change_counts_from(place, record)?;
    return match ask_the_pool(record, since, "zfsProofObjectsAskedMounted") {
        Ok(WhatTheObjectsSay {
            changed: None,
            asked: _,
        }) => Ok(Proof::Pool(since)),
        Ok(WhatTheObjectsSay {
            changed: Some(path),
            asked: _,
        }) => Err(changed_since_it_was_made(path.as_slice())),
        Err(reason) => {
            note("zfsProofObjectsUnavailable", reason.as_str());
            Ok(Proof::Walk(no_entry_changed_since_it_was_made(
                place, record,
            )?))
        }
    };
}

/// The written space the copy counts now,
/// or the sentence saying why the pool cannot say.
fn written_now(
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

/// The read and unmount behind [`unmount_a_clone_nobody_wrote_into`],
/// apart so its timing step ends on every return.
fn ask_and_unmount(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
    made_with: u64,
) -> Result<(AsItWasMade, Vec<String>), StepRefusal> {
    let mut mounted: bool =
        the_clone_is_mounted(place.destination, record).map_err(StepRefusal::refused)?;
    let mut lines: Vec<String> = Vec::new();
    // A kill after the add asked for the mount leaves a request the root handler answers on its own, at any
    // moment. Waiting for that mount first leaves nothing to race the destroy.
    if !mounted
        && a_mount_is_asked_for(place.device, record.clone_dataset.as_str())
            .map_err(StepRefusal::refused)?
    {
        if mount_the_clone_at_its_slot(place.device, record, place.slot, place.destination).is_err()
        {
            // The proof asks for the mount again and says what stands in the way.
            note(
                COMPARE_REASON_NOTE,
                "the mount the add asked for did not happen",
            );
            return Ok((AsItWasMade::ProveIt, lines));
        }
        mounted = true;
    }
    if !mounted && refuse_a_slot_that_holds_other_entries(place.destination, record).is_err() {
        // The proof mounts the copy and names what stands in the slot's folder.
        note(
            COMPARE_REASON_NOTE,
            "the slot's folder holds entries while the copy is not mounted",
        );
        return Ok((AsItWasMade::ProveIt, lines));
    }
    let mut proof: Proof = Proof::WrittenSpace;
    if mounted {
        // Pages written through `mmap` move their file's times and take their space only once written out.
        if let Err(reason) = sync_the_folder(place.destination) {
            return Ok((compare_after_all(place.slot, reason.as_str()), lines));
        }
        // A read while mounted only spares a touched copy an unmount and a mount. It proves nothing by itself:
        // a writer may stand.
        let counted: u64 = match written_now(place, record) {
            Ok(now) => now,
            Err(reason) => return Ok((compare_after_all(place.slot, reason.as_str()), lines)),
        };
        if counted != made_with {
            match show_the_mounted_copy_untouched(place, record) {
                Ok(shown) => proof = shown,
                Err(reason) => return Ok((compare_after_all(place.slot, reason.as_str()), lines)),
            }
        }
        hold_at(HOLD_BEFORE_THE_UNMOUNT_STEP)?;
        let (answer, unmount_lines) =
            unmount_a_recorded_clone(place.common_dir, place.destination, record, place.device)?;
        lines = unmount_lines;
        if answer == AddedCloneUnmount::HeldByAnotherNamespace {
            return Ok((AsItWasMade::HeldByAnotherNamespace, lines));
        }
    }
    hold_at(HOLD_AFTER_THE_UNMOUNT_STEP)?;
    // No writer is left after the unmount, so each way asks once more about what happened before it. A walk's
    // watch holds every change made since the walk, a write through a mapping included: the mapping's last
    // release reports the file closed after writing. The pool is asked again as before. Elsewhere the value
    // recorded when the copy was made has to stand.
    match proof {
        Proof::Walk(watch) => {
            let late: Option<LateChange> = watch
                .what_changed_since_it_was_armed()
                .map_err(StepRefusal::refused)?;
            if let Some(change) = late {
                let path: String = match change.path {
                    Some(path) => String::from_utf8_lossy(path.as_slice()).into_owned(),
                    None => String::from("the copy's own folder"),
                };
                let reason: String =
                    format!("`{path}` was changed while the copy's change times were read");
                return Ok((compare_after_all(place.slot, reason.as_str()), lines));
            }
        }
        Proof::Pool(since) => {
            let found: Option<String> =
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
                };
            if let Some(reason) = found {
                return Ok((compare_after_all(place.slot, reason.as_str()), lines));
            }
        }
        Proof::WrittenSpace => {
            if !the_copy_holds_what_it_was_made_with(place.device, place.slot, record, made_with) {
                note(
                    COMPARE_REASON_NOTE,
                    "something was written into the copy while it was being thrown away",
                );
                return Ok((AsItWasMade::ProveIt, lines));
            }
        }
    }
    return Ok((AsItWasMade::Untouched, lines));
}

/// What:
///  Unmount the copy and say whether nobody wrote into it since it was made.
/// Why:
///  After a real unmount no writer is left and every page is on disk,
///  so the same written space proves the copy untouched,
///  however many files it holds.
///  A copy that ZFS itself wrote into counts more,
///  and its change times then answer.
///  A copy that the add has filled and a copy somebody wrote into hold entries changed since.
///
/// # Errors
/// The mount table or the copy's properties cannot be read,
/// or the handler refuses the unmount for another reason than a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountACloneNobodyWroteInto(place, record): [AsItWasMade, string[]]
/// ```
pub(crate) fn unmount_a_clone_nobody_wrote_into(
    place: TheProofPlace<'_>,
    record: &BindingRecord,
) -> Result<(AsItWasMade, Vec<String>), StepRefusal> {
    if record.clone_guid.is_none()
        || !the_clone_stands(place.device, record).map_err(StepRefusal::refused)?
    {
        return Ok((AsItWasMade::ProveIt, Vec::new()));
    }
    let Some(made_with) = written_space_when_made(place.home, place.slot, record) else {
        let reason: String = format!(
            "no record says what the first copy for `{}` counted as written when it was made",
            place.slot
        );
        return Ok((compare_after_all(place.slot, reason.as_str()), Vec::new()));
    };
    let entered: bool = begin_step("zfsProofUntouched");
    let asked: Result<(AsItWasMade, Vec<String>), StepRefusal> =
        ask_and_unmount(place, record, made_with);
    end_step(entered);
    return asked;
}

/// What:
///  [`unmount_a_clone_nobody_wrote_into`] over one add's own steps,
///  keeping the unmount's lines with the add's others.
/// Why:
///  The retry settle and the fallback ask the same question.
///
/// # Errors
/// The same refusals.
pub(crate) fn unmount_the_added_clone_if_nobody_wrote_into_it(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<AsItWasMade, StepRefusal> {
    let place: TheProofPlace<'_> = TheProofPlace {
        common_dir: steps.route.common_dir.as_path(),
        home: steps.home_path,
        slot: steps.route.slot.as_str(),
        destination: steps.route.destination.as_path(),
        device: steps.device,
    };
    let (made, lines): (AsItWasMade, Vec<String>) =
        unmount_a_clone_nobody_wrote_into(place, record)?;
    for line in lines {
        steps.out.borrow_mut().push(line);
    }
    return Ok(made);
}

/// What:
///  Whether the settle of a copy whose worktree is gone needs no proof of its tree:
///  the copy is mounted neither at its slot nor at the private proof slot
///  and still counts what it was made with.
/// Why:
///  Such a copy needs no private slot,
///  mount or comparison.
///  A copy a killed settle left mounted,
///  and a private slot folder it left behind,
///  go to the proof,
///  which puts them away.
///
/// # Errors
/// The mount table cannot be read,
/// or a pending mount request cannot be cancelled.
pub(crate) fn a_gone_clone_needs_no_proof(
    device: &OpenedDevice,
    home: &Path,
    record: &BindingRecord,
    private_slot: &str,
) -> Result<bool, String> {
    let (Some(slot_path), Some(slot)) = (record.slot_path(), record.slot_name()) else {
        return Ok(false);
    };
    let private_at: PathBuf = slot_path.with_file_name(private_slot);
    if std::fs::symlink_metadata(private_at.as_path()).is_ok() {
        return Ok(false);
    }
    let Some(made_with) = written_space_when_made(home, slot.as_str(), record) else {
        return Ok(false);
    };
    for place in [slot_path.as_path(), private_at.as_path()] {
        if the_clone_is_mounted(place, record)? {
            return Ok(false);
        }
    }
    // The request the add made outlives its worktree. There is no folder left to mount at, so it is
    // replaced, and the handler keeps its hands off the copy.
    cancel_a_pending_mount(device, record.clone_dataset.as_str())?;
    return Ok(the_copy_holds_what_it_was_made_with(
        device,
        slot.as_str(),
        record,
        made_with,
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_untouched_clone_tests.rs"]
mod tests;
