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
//!  where the account may ask that.
//!  Where it may not,
//!  every entry is walked only where no person waits for the answer:
//!  a walk of a large checkout takes many minutes (issue 7310).
//!  A settle that finds none destroys the copy with no second copy to compare.
//!  Any other answer leaves the copy to the frozen proof's own look:
//!  an add that was refused sets the copy aside for the commit service,
//!  and the add's timing record says why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordTheWrittenSpaceOfANewClone(pool, home, slot, record);
//! const answer = unmountACloneNobodyWroteInto(place, record); // 'untouched' | 'prove-it' | 'held'
//! ```

/// Import the two ways of showing a mounted copy untouched.
/// What:
///  `show_the_mounted_copy_untouched` asks the pool or walks the copy,
///  `why_it_changed_since_it_was_shown` asks once more after the unmount,
///  `Shown` is what the first leaves for the second,
///  and `EveryEntry` says whether the walk is allowed.
/// Why:
///  A copy that counts more written space than when it was made needs one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showTheMountedCopyUntouched, whyItChangedSinceItWasShown, type Shown } from './add_proof_shown_untouched';
/// ```
use super::add_proof_shown_untouched::{
    EveryEntry,
    Shown,
    show_the_mounted_copy_untouched,
    why_it_changed_since_it_was_shown,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::{
    ReadsWrittenSpace,
    say,
    written_space_when_made,
};
use super::add_proof_shared_by_the_settle_and_the_comparison::{
    COMPARE_REASON_NOTE,
    sync_the_folder,
};
use super::add_proof_objects::TheProofPlace;
use super::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};
use super::add_proof_mount_request_back::{
    a_mount_is_asked_for,
    cancel_a_pending_mount,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_own_destroy::TheWaitAnAddLends;
use super::add_proof_unmounted_clone::{
    mount_the_clone_at_its_slot,
    refuse_a_slot_that_holds_other_entries,
    the_clone_is_mounted,
    the_clone_stands,
    the_record_names_an_unmounted_clone,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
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

/// What:
///  What asking about an untouched copy came to.
/// Why:
///  A settle destroys at once,
///  proves the tree first,
///  or takes the way for a copy another mount namespace holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AsItWasMade = 'untouched' | 'prove-it' | 'held';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AsItWasMade {
    /// The copy is unmounted and nobody wrote into it,
    /// so it may be destroyed.
    Untouched {
        /// The written space read before the last proof,
        /// and nothing where it could not be read.
        /// A destroy asked again after a wait compares with it.
        written_before_the_last_proof: Option<u64>,
    },
    /// Nothing proves the copy untouched,
    /// so the frozen proof decides.
    ProveIt,
    /// Something keeps the copy mounted:
    /// another mount namespace,
    /// or,
    /// for an add that waited,
    /// a process that keeps it busy.
    Held,
}

impl AsItWasMade {
    /// What:
    ///  The written space an untouched answer carries,
    ///  and nothing for another answer.
    ///  `Option<u64>` is `number | undefined`.
    /// Why:
    ///  The destroy that follows is asked again only over that value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const written = made.kind === 'untouched' ? made.writtenBeforeTheLastProof : undefined;
    /// ```
    pub(crate) fn written_before_the_last_proof(self) -> Option<u64> {
        // What: `if let` runs the block only for the variant it names, and binds what it carries.
        // Why:  only an untouched copy carries a value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.kind === 'untouched') return self.writtenBeforeTheLastProof;
        // ```
        if let AsItWasMade::Untouched {
            written_before_the_last_proof,
        } = self
        {
            return written_before_the_last_proof;
        }
        return None;
    }
}

/// Wait at one step when a guest control names it.
fn hold_at(step: &str) -> Result<(), StepRefusal> {
    let stops: Stops = Stops::from_environment().map_err(StepRefusal::refused)?;
    return stops.hold(step).map_err(StepRefusal::refused);
}

/// Why a copy is not thrown away at once,
/// said to the person and written in the add's timing record.
fn compare_after_all(
    slot: &str,
    reason: &str,
    every_entry: EveryEntry,
) -> AsItWasMade {
    note(COMPARE_REASON_NOTE, reason);
    // What happens to the copy next depends on whether somebody is waiting.
    let next: &str = match every_entry {
        EveryEntry::MayBeRead => {
            "It is compared with what the add recorded before anything is thrown away, which reads every file's facts and takes longer the larger the checkout is"
        }
        EveryEntry::IsNotReadWhileSomebodyWaits => {
            "It is set aside, and the commit service looks through it later"
        }
    };
    say(
        format!("the first copy for `{slot}` is not thrown away at once: {reason}. {next}")
            .as_str(),
    );
    return AsItWasMade::ProveIt;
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
    every_entry: EveryEntry,
    waiting: Option<TheWaitAnAddLends<'_>>,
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
    // What a copy that counts more written space was shown untouched by.
    let mut shown: Option<Shown> = None;
    if mounted {
        // Pages written through `mmap` move their file's times and take their space only once written out.
        if let Err(reason) = sync_the_folder(place.destination) {
            return Ok((
                compare_after_all(place.slot, reason.as_str(), every_entry),
                lines,
            ));
        }
        // A read while mounted only spares a touched copy an unmount and a mount. It proves nothing by itself:
        // a writer may stand.
        let counted: u64 = match written_now(place, record) {
            Ok(now) => now,
            Err(reason) => {
                return Ok((
                    compare_after_all(place.slot, reason.as_str(), every_entry),
                    lines,
                ));
            }
        };
        if counted != made_with {
            match show_the_mounted_copy_untouched(place, record, every_entry) {
                Ok(found) => shown = Some(found),
                Err(reason) => {
                    return Ok((
                        compare_after_all(place.slot, reason.as_str(), every_entry),
                        lines,
                    ));
                }
            }
        }
        hold_at(HOLD_BEFORE_THE_UNMOUNT_STEP)?;
        let (answer, unmount_lines) = unmount_a_recorded_clone(
            place.common_dir,
            place.destination,
            record,
            place.device,
            waiting,
        )?;
        lines = unmount_lines;
        if answer == AddedCloneUnmount::Held {
            return Ok((AsItWasMade::Held, lines));
        }
    }
    if record.phase == Phase::Mounted {
        // A command that asked may take the claim at the next stop, and the add resumes from the phase
        // the record names, so the record says `cloned` once the clone no longer stands at its slot.
        let mut unmounted_record: BindingRecord = record.clone();
        the_record_names_an_unmounted_clone(
            place.common_dir,
            place.home,
            place.slot,
            &mut unmounted_record,
        )
        .map_err(StepRefusal::refused)?;
    }
    hold_at(HOLD_AFTER_THE_UNMOUNT_STEP)?;
    // The written space a later ask for the destroy compares with is read before the last proof that follows: a
    // write after this read changes it, and a write before it is one that proof sees. Where the written space was
    // enough, that proof is that the value recorded when the copy was made still stands.
    let written_before_the_last_proof: Option<u64> = if shown.is_some() {
        written_now(place, record).ok()
    } else {
        Some(made_with)
    };
    // No writer is left after the unmount, so each way asks once more about what happened before it.
    match shown {
        Some(found) => {
            let changed: Option<String> =
                why_it_changed_since_it_was_shown(found, record).map_err(StepRefusal::refused)?;
            if let Some(reason) = changed {
                return Ok((
                    compare_after_all(place.slot, reason.as_str(), every_entry),
                    lines,
                ));
            }
        }
        None => {
            if !the_copy_holds_what_it_was_made_with(place.device, place.slot, record, made_with) {
                note(
                    COMPARE_REASON_NOTE,
                    "something was written into the copy while it was being thrown away",
                );
                return Ok((AsItWasMade::ProveIt, lines));
            }
        }
    }
    return Ok((
        AsItWasMade::Untouched {
            written_before_the_last_proof,
        },
        lines,
    ));
}

/// What:
///  Unmount the copy and say whether nobody wrote into it since it was made.
/// Why:
///  After a real unmount no writer is left and every page is on disk,
///  so the same written space proves the copy untouched,
///  however many files it holds.
///  A copy that ZFS itself wrote into counts more,
///  and the pool's list of rewritten objects or,
///  where `every_entry` allows it,
///  every change time then answers.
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
    every_entry: EveryEntry,
    waiting: Option<TheWaitAnAddLends<'_>>,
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
        return Ok((
            compare_after_all(place.slot, reason.as_str(), every_entry),
            Vec::new(),
        ));
    };
    let entered: bool = begin_step("zfsProofUntouched");
    let asked: Result<(AsItWasMade, Vec<String>), StepRefusal> =
        ask_and_unmount(place, record, made_with, every_entry, waiting);
    end_step(entered);
    return asked;
}

/// What:
///  [`unmount_a_clone_nobody_wrote_into`] over one add's own steps,
///  keeping the unmount's lines with the add's others.
/// Why:
///  The retry settle and the fallback ask the same question,
///  and a person waits for both,
///  so neither reads every entry.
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
    let (made, lines): (AsItWasMade, Vec<String>) = unmount_a_clone_nobody_wrote_into(
        place,
        record,
        EveryEntry::IsNotReadWhileSomebodyWaits,
        Some(steps.waiting()),
    )?;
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
    slot: &str,
    record: &BindingRecord,
    private_slot: &str,
) -> Result<bool, String> {
    let Some(slot_path) = record.slot_path() else {
        return Ok(false);
    };
    let private_at: PathBuf = slot_path.with_file_name(private_slot);
    if std::fs::symlink_metadata(private_at.as_path()).is_ok() {
        return Ok(false);
    }
    // `slot` is the name the copy's records are filed under, which for a copy an add gave up is not the
    // worktree's.
    let Some(made_with) = written_space_when_made(home, slot, record) else {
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
        device, slot, record, made_with,
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_untouched_clone_tests.rs"]
mod tests;
