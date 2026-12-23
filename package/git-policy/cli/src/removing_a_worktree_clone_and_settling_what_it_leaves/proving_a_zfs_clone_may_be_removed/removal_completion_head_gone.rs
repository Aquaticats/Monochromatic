//! What:
//!  The path where the plan's head word is already `gone`:
//!  the clone's absence proved again,
//!  every name the proof settles,
//!  the origin attempt,
//!  the Git settle and the removal's own records.
//! Why:
//!  Once the head is gone no live inventory exists,
//!  so a name is settled by the absence proof and by nothing else,
//!  and a name that now holds another object is a reused clone name rather than this removal's work.
//!  Nothing of the clone itself is destroyed on this path:
//!  the destroy of its head and its snapshots already happened in the run that wrote the plan.
//!  The origin snapshot is another matter:
//!  a cleanup record an earlier run left lets this path send the one destroy that finishes it,
//!  so the plan's own lines are written and the origin is destroyed here,
//!  and the person's lock is read before either.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = theHeadGonePath(input, folder, plan, planPath, lost, pool);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_stops_first_act::{
    a_stop_after_the_unmount_for,
    a_stop_naming_what_force_did_for,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_names_and_states::the_names_destroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_origin_step::attempt_the_origin_cleanup;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::{
    RecordsGone,
    WhichCloneThisRunDestroyed,
    remove_the_removal_records,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::SettleAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle_step::settle_the_registration;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::ClaimEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::push_a_line;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::CloneAbsence;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_snapshot_requests_of_the_head_present_path::publish_the_plan;
use std::path::PathBuf;
/// The head-gone path:
/// the absent clone proved again,
/// every name settled by that proof,
/// the origin attempt,
/// the settle,
/// and the records.
pub(super) fn the_head_gone_path(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    standing: DestructionPlan,
    plan_path: PathBuf,
    lost: NamesToBeLost,
    _pool: String,
) -> Result<TheRemovalDone, RemovalStop> {
    // What: The lock is read here, before this path writes a line of the plan and before its origin cleanup can send
    //       the destroy of the origin snapshot.
    // Why:  A person's lock must refuse the removal before it unmounts or destroys anything, and the settle that reads
    //       `locked` comes after both writes (`SPEC.md`, "Removal of a ZFS worktree clone"; the alpha.53 read's M1:
    //       this path answered `TheStart::Gone` without reading the lock at all).
    let mut forced: ForcedActs = ForcedActs::nothing();
    if let Some(line) = super::the_lock_a_removal_refuses::the_locks_answer(
        input.entry.common_dir,
        input.entry.slot,
        input.force,
    )? {
        forced.lines.push(line);
    }
    // What: every stop this path takes after the lock's answer carries what force did before it.
    // Why:  the report that prints those lines is written only by a removal that finishes, so a stop after the unlink
    //       would otherwise leave the person with no word about the protection they lost (the alpha.54 read's M1, the
    //       alpha.55 read's L3, and the alpha.56 read's L2, which keeps the words off every stop before the unlink).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theRestOfTheHeadGonePath(input, folder, standing, planPath, lost, forced).catch(theStopNamingWhatForceDid);
    // ```
    let acts_a_force_made: ForcedActs = forced.clone();
    // What: every stop of this path, with the clause that says the clone has left the slot and the way back.
    // Why:  the clone this plan names is gone from the pool, so the slot is an empty folder; the settlement's own
    //  refusals and the plan's writes say what refused without saying that, and the clause stands inside the wrapping
    //  that names what force did so a person reads the acts first (finding L3 of the second-pass read of
    //  0.6.1-alpha.67, of 2026-12-07).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theRestOfTheHeadGonePath(...).catch((stop) => stop.afterTheUnmount(input.entry.slot)).catch((stop) => theStopNamingWhatForceDid(stop, acts));
    // ```
    return a_stop_naming_what_force_did_for(
        a_stop_after_the_unmount_for(
            the_rest_of_the_head_gone_path(input, folder, standing, plan_path, lost, forced),
            input.entry.slot,
        ),
        &acts_a_force_made,
    );
}

/// What:
///  Every step of the head-gone path after the person's lock was answered,
///  so one caller wraps them all in what force did.
/// Why:
///  The settle,
///  the origin cleanup and the write of the plan's own lines can each stop,
///  and a stop of any of them leaves the removal with the acts it already made.
///
/// # Throws
/// The step that stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = theRestOfTheHeadGonePath(input, folder, standing, planPath, lost, forced);
/// ```
fn the_rest_of_the_head_gone_path(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    standing: DestructionPlan,
    plan_path: PathBuf,
    lost: NamesToBeLost,
    forced: ForcedActs,
) -> Result<TheRemovalDone, RemovalStop> {
    let mut plan: DestructionPlan = standing;
    match crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::the_clone_absence(
        input.probe,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
    )? {
        CloneAbsence::Gone => {}
        CloneAbsence::There {
            name,
            guid,
        } => {
            return Err(RemovalStop::TheCloneNameWasReused {
                name,
                recorded_guid: plan.facts.clone_guid.file_name(),
                live_guid: guid.file_name(),
            });
        }
        CloneAbsence::Reused {
            guid,
        } => {
            return Err(RemovalStop::TheCloneNameWasReused {
                name: plan.facts.clone_dataset.clone(),
                recorded_guid: plan.facts.clone_guid.file_name(),
                live_guid: guid.file_name(),
            });
        }
    }
    // What: clear the comparison clone before this removal writes plan lines or destroys the origin snapshot.
    // Why:  the comparison clone hangs on the same origin snapshot this removal destroys, so a removal that cannot
    //  clear it stops with every record still standing, and a finished removal leaves no comparison clone behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleared = input.compareCloneCleanup.cleanUp(input.entry.commonDir, input.entry.slot);
    // if (cleared.err) throw stop('comparison clone not cleared', cleared.err);
    // ```
    match input
        .compare_clone_cleanup
        .clean_up(input.entry.common_dir, input.entry.slot)
    {
        Ok(()) => {}
        Err(reason) => {
            return Err(RemovalStop::CompareCloneNotCleared {
                slot: String::from(input.entry.slot),
                reason,
            });
        }
    }
    for snapshot in plan.named_snapshots() {
        let destroyed: bool = match plan.current_state(snapshot.name.as_str()) {
            Some(held) => held.outcome == SnapshotOutcome::Destroyed,
            None => false,
        };
        if destroyed {
            continue;
        }
        push_a_line(
            &mut plan,
            &snapshot,
            SnapshotOutcome::Destroyed,
            None,
            WhatBecameOfTheClone::Destroyed,
        )?;
    }
    plan.head = HeadWord::Gone;
    publish_the_plan(
        &folder,
        &plan,
        input.entry.slot,
        WhatBecameOfTheClone::Destroyed,
    )?;
    let origin: OriginCleanupDone = attempt_the_origin_cleanup(input, &plan)?;
    let settle: SettleAnswer =
        settle_the_registration(input, &plan, WhichCloneThisRunDestroyed::TheRecordsOwn)?;
    let records: RecordsGone = remove_the_removal_records(
        input.entry.common_dir,
        input.entry.slot,
        &plan,
        None,
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )?;
    return Ok(TheRemovalDone {
        slot: String::from(input.entry.slot),
        dataset: plan.facts.clone_dataset.clone(),
        destroyed: the_names_destroyed(&plan),
        bookmarks: lost.bookmarks.clone(),
        remaining: Vec::new(),
        head: HeadWord::Gone,
        holder_reads_unfinished: 0,
        origin,
        settle,
        records,
        claim: ClaimEnd::Held,
        // No act of force stands behind a resume whose plan read, unless two forces deleted a person's lock above.
        forced,
        plan_path,
        requests: Vec::new(),
    });
}
