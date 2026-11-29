//! What:
//!  One removal's whole order:
//!  the slot's per-slot claim at the order's first step,
//!  the two paths a removal starts from,
//!  and the claim released as the order's last step.
//! Why:
//!  This is the whole order,
//!  and the removal a person's `git worktree remove` runs is this function
//!  over the live seams `removal_command_path.rs` chooses
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  The order is the origin cleanup design's fourteen steps,
//!  and its first and last are the claim:
//!  taken before anything reads a record,
//!  and released after the plan is proved gone,
//!  so an add or a second removal of the same slot meets it rather than interleaving
//!  with this one's writes
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals").
//!  Every refusal before a destroy leaves the clone unmounted with its records kept
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals").
//!  What the order drives is `removal_completion_inputs.rs`,
//!  the names it asks about are `plan_names_and_states.rs`,
//!  and the two paths are `removal_completion_head_present.rs`
//!  and `removal_completion_head_gone.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = completeTheRemoval({ entry, reads, unmount, clock, check, probe, ... });
//! console.log(done.lines().join('\n'));
//! ```

use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_binding_record::registration_home::plans_folder;
use crate::worktree_clone_removal_proof_and_plan::loss_names::NamesToBeLost;
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_head_gone::the_head_gone_path;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_head_present::the_head_present_path;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_inputs::RemovalCompletion;
use crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::ForcedActs;
use crate::worktree_clone_removal_proof_and_plan::removal_report::TheRemovalDone;
use crate::worktree_clone_removal_proof_and_plan::removal_resume::start_the_removal_with_force;
use crate::worktree_clone_removal_proof_and_plan::removal_self_cancelling_step::at_the_unmount;
use crate::worktree_clone_removal_proof_and_plan::removal_slot_claim::{
    RemovalClaim,
    release_at_the_last_step,
    take_the_removals_claim,
};
use crate::worktree_clone_removal_proof_and_plan::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
};

/// What:
///  One whole removal,
///  from the slot's claim to the report and the claim's release.
/// Why:
///  The report is the removal's only trace beyond its records,
///  and the value keeps what was destroyed beside what remains,
///  so no caller can print one without the other.
///
/// # Throws
/// A refusal at any step,
/// each naming what it left and the way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(input);
/// ```
pub fn complete_the_removal(input: &RemovalCompletion<'_>) -> Result<TheRemovalDone, RemovalStop> {
    // Step 1: the claim before any read, so an add or a second removal of this slot meets it here rather than
    // interleaving with this run's records.
    let mut claim: RemovalClaim =
        take_the_removals_claim(input.entry.common_dir, input.entry.slot)?;
    // The lock two forces are about to delete is read before the entry deletes it, because the report that says so is
    //  written only by a removal that finishes: a stop after the unlink names the lock it left gone.
    let lock: Option<std::path::PathBuf> =
        crate::worktree_clone_removal_proof_and_plan::the_lock_a_removal_refuses::the_lock_two_forces_delete(
            input.entry.common_dir,
            input.entry.slot,
            input.force,
        )?;
    let mut done: TheRemovalDone = the_ordered_removal(input)
        .map_err(|stop| return the_stop_naming_the_lock_it_deleted(stop, lock))?;
    // Step 14: the release is last, after the plan is proved gone, so no command sees a free slot whose removal's
    // last witness still stands. Every way out before this line gives the claim back through its own drop.
    done.claim = release_at_the_last_step(&mut claim);
    return Ok(done);
}

/// What:
///  The stops of one removal,
///  which names the plan folder,
///  takes the path its plan proves the clone gone or still there,
///  and leaves the claim to its caller.
/// Why:
///  The claim is the order's first and last step and the lock two forces delete
///  is named around the steps in between,
///  so the whole path in the middle is one function a caller can wrap.
///
/// # Throws
/// A refusal at any step,
/// each naming what it left and the way forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = theOrderedRemoval(input);
/// ```
fn the_ordered_removal(input: &RemovalCompletion<'_>) -> Result<TheRemovalDone, RemovalStop> {
    let started: TheStart = start_the_removal_with_force(&TheStartingRemoval {
        entry: input.entry,
        reads: input.reads,
        unmount: input.unmount,
        clock: input.clock,
        staging: input.staging,
        probe: input.probe,
        force: input.force,
    })
    .map_err(|stop| return at_the_unmount(input, stop))?;
    let folder: PlanFolder =
        PlanFolder::open_or_create(input.entry.common_dir).map_err(|refusal| {
            return RemovalStop::PlanUnreadable {
                slot: String::from(input.entry.slot),
                path: plans_folder(input.entry.common_dir),
                refusal,
                what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
            };
        })?;
    return match started {
        TheStart::Gone {
            plan,
            plan_path,
            lost,
            pool,
        } => the_head_gone_path(input, folder, plan, plan_path, lost, pool),
        TheStart::Present {
            entered,
        } => {
            let lost: NamesToBeLost = entered.lost.clone();
            // What: what force did travels out of a stop too, because the report that prints it is written only by a removal that finishes.
            // Why: a run that destroyed a clone the pool answered with another GUID has that line as its only trace of the object that went,
            //  and a stop after the destroy would otherwise leave the person with no record of it (issue 6672).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const acts = entered.forced;
            // const done = theHeadPresentPath(...).catch(stop => theStopNamingWhatForceDid(stop, acts));
            // ```
            let acts_a_force_made: ForcedActs = entered.forced.clone();
            return the_head_present_path(input, folder, entered, lost)
                .map_err(|stop| return the_stop_naming_what_force_did(stop, &acts_a_force_made));
        }
    };
}

/// What:
///  One stop of a removal that made an act of force before it,
///  with every line the report would have printed carried inside it.
/// Why:
///  The report is written only by a removal that finishes,
///  so a run that destroyed a clone without a proof and then stopped would lose
///  the line that names the dataset and both GUIDs,
///  which the project's answer calls the only trace of that destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theStopNamingWhatForceDid(stop, acts);
/// ```
fn the_stop_naming_what_force_did(
    stop: RemovalStop,
    acts_a_force_made: &ForcedActs,
) -> RemovalStop {
    if acts_a_force_made.lines.is_empty() {
        return stop;
    }
    return RemovalStop::TheActsOfForceBeforeTheStop {
        lines: acts_a_force_made.lines.clone(),
        then: Box::new(stop),
    };
}

/// What:
///  One stop of a removal that carried two forces,
///  with the lock those forces deleted named ahead of it when one stood.
/// Why:
///  Two forces delete a person's lock at the entry's first steps,
///  and every sentence after that would otherwise describe a removal that lost
///  nothing of the person's
///  (the alpha.54 read's M1 and the alpha.55 read's L3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theStopNamingTheLockItDeleted(stop, theLock);
/// ```
fn the_stop_naming_the_lock_it_deleted(
    stop: RemovalStop,
    a_lock_two_forces_delete: Option<std::path::PathBuf>,
) -> RemovalStop {
    let Some(lock) = a_lock_two_forces_delete else {
        return stop;
    };
    return RemovalStop::TheLockWentFirst {
        lock,
        then: Box::new(stop),
    };
}

/// One live object's kind used by the report,
/// so a bookmark and a snapshot never read alike.
pub const BOOKMARK_KIND: EntryKind = EntryKind::Bookmark;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_completion_tests.rs"]
mod tests;
