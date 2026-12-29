//! What:
//!  Where a removal starts:
//!  a fresh entry when no plan stands,
//!  an adopted kept plan when one does and the clone still stands,
//!  and the head-gone path when the clone is proved gone.
//! Why:
//!  A removal that was killed,
//! refused or cancelled leaves its plan,
//!  and the next removal of that clone reads it,
//!  proves it,
//!  adopts it under its own nonce,
//!  keeps every line and carries the loss forward
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "How long the plan a cancellation keeps stays";
//!  `doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "Which resume path a removal takes").
//!  A plan with no live intent while the head still stands is refused,
//!  because nothing then proves the unmount it claims,
//!  and a plan whose head is gone is never refused for that reason:
//!  the intent was a property of the clone and went with it.
//!  A clone destroyed outside the wrapper while the plan says `present` or `refused` is the settling command's case,
//! and a removal refuses it.
//!  The entry over a plan that stands asks the forced arm at the same two positions the fresh entry does,
//!  and in the same order:
//!  the read of this account's holders and every refusal it makes stand before the preparation answers
//!  a person's lock or rewrites the plan,
//!  so a refusal there leaves the lock and the standing plan where the earlier run left them,
//!  and the endings in place stand after the last refusal this entry can make from a read
//!  and before it asks the handler for the unmount a second time.
//!  A refusal of either position names the state it leaves,
//!  which at this entry says the clone and its snapshots stand as this removal found them,
//!  that this removal has unmounted nothing at the slot and read no mount there,
//!  and that the plan an earlier run left stands and this removal did not rewrite it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const started = startTheRemoval({ entry, reads, unmount, clock, probe });
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheEndingsItMade;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_stops_first_act::a_stop_naming_what_force_did_for;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    the_snapshot_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    EnteredRemoval,
    EnteringTheRemoval,
    RemovalEntry,
    ThePreparedInputs,
    enter_the_removal_with_force,
    prepare_the_removal_over_a_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_facts::refuse_a_plan_of_another_clone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_types::{
    PreparedRemoval,
    WhatTheEntryDoesWithAPlan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_unmount_and_plan::{
    TheUnmountAndThePlan,
    the_plan_a_resumed_removal_writes,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_start::the_forced_start_past_a_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    read_the_recorded_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::the_full_name_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume_live_intent::refuse_the_live_intent;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_refusals_before_the_unmount::{
    TheHoldersABriefReadSees,
    TheHoldersItsReadFound,
    end_the_holders_the_read_passed,
    the_holders_a_read_sees_before_the_locks_answer,
    the_state_the_arm_is_told,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::the_clone_is_mounted_nowhere;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount;
use std::path::PathBuf;

/// What:
///  Where one removal starts,
///  by reading the plan that stands and the clone it names.
/// Why:
///  One read order serves both paths:
///  the binding,
///  the plan,
///  then the clone's own absence,
///  and no other fact decides the path.
///
/// # Throws
/// A binding or plan that cannot be read,
/// a plan of another clone,
/// a pool that cannot prove the clone's absence,
/// or the state a removal refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = startTheRemoval({ entry, reads, unmount, clock, probe });
/// ```
fn the_absence_or_its_stop<T>(
    result: Result<T, RemovalStop>,
    entry: &RemovalEntry<'_>,
    plan_path: &std::path::Path,
    head: HeadWord,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(answer) => Ok(answer),
        Err(stop) => Err(match stop {
            RemovalStop::DoesNotAnswer {
                reason,
                ..
            } => RemovalStop::TheClonesAbsenceCouldNotBeProved {
                slot: String::from(entry.slot),
                path: plan_path.to_path_buf(),
                head: String::from(head.word()),
                reason,
            },
            other => other,
        }),
    };
}

pub fn start_the_removal(
    entry: &RemovalEntry<'_>,
    reads: &dyn RemovalPoolReads,
    unmount: &dyn RemovalUnmount,
    clock: &dyn RemovalClock,
    probe: &dyn DatasetReader,
    staging: &dyn RemovalStagingFolder,
) -> Result<TheStart, RemovalStop> {
    return start_the_removal_with_force(&TheStartingRemoval {
        entry,
        reads,
        unmount,
        clock,
        probe,
        staging,
        force: RemovalForce::none(),
        holders: None,
        forced_arm: None,
        compare_clone_cleanup: &NoCompareCloneCleanup,
        after_a_wait: None,
    });
}

/// What:
///  Where one removal starts,
///  over the force a person's command carried.
/// Why:
///  A force changes where a removal starts:
///  a destruction plan that cannot be read is refused without one and gone past with one,
///  and every other step is the same,
///  so the count travels with the start rather than being read again inside it.
///  The reader of a documented plan is unchanged:
///  the plan's own head word and the clone's own absence still decide the path,
///  and no force decides either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = startTheRemovalWithForce({ entry, reads, unmount, clock, probe, force });
/// ```
pub fn start_the_removal_with_force(
    request: &TheStartingRemoval<'_>
) -> Result<TheStart, RemovalStop> {
    let entry: &RemovalEntry<'_> = request.entry;
    let recorded = read_the_recorded_binding(entry.common_dir, entry.slot)?;
    let plan_path: PathBuf =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(entry.common_dir)
            .join(recorded.clone_guid.file_name());
    let standing: Option<DestructionPlan> =
        match read_an_existing_plan(entry.common_dir, recorded.clone_guid) {
            Ok(standing) => standing,
            Err(refusal) => {
                if !request.force.is_given() {
                    return Err(RemovalStop::PlanUnreadable {
                        slot: String::from(entry.slot),
                        path: plan_path,
                        refusal,
                        what_the_plan_could_not_do: WhatThePlanCouldNotDo::BeRead,
                        // What: a plan file stands, and this run unmounted nothing, because the file is what this
                        //  read refused.
                        // Why:  the sentence of this kind sends a person to the settling command, and this fact names
                        //  the state the two kinds of a plan this run could not write read.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // whatThisRunDidToTheClone: 'nothing-was-unmounted-and-its-plan-stands'
                        // ```
                        what_this_run_did_to_the_clone:
                            WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
                    });
                }
                return the_forced_start_past_a_plan(request, &recorded, plan_path.as_path());
            }
        };
    let Some(plan) = standing else {
        return Ok(TheStart::Present {
            entered: enter_the_removal_with_force(&EnteringTheRemoval {
                entry,
                reads: request.reads,
                unmount: request.unmount,
                clock: request.clock,
                staging: request.staging,
                force: request.force,
                forced_before: ForcedActs::nothing(),
                holders: request.holders,
                forced_arm: request.forced_arm,
                compare_clone_cleanup: request.compare_clone_cleanup,
                after_a_wait: request.after_a_wait,
            })?,
        });
    };
    refuse_a_plan_of_another_clone(&plan, &recorded)?;
    let head: HeadWord = plan.head;
    let absence: CloneAbsence = the_absence_or_its_stop(
        the_clone_absence(
            request.probe,
            recorded.clone_dataset.as_str(),
            recorded.clone_guid,
        ),
        entry,
        plan_path.as_path(),
        head,
    )?;
    return match absence {
        CloneAbsence::There {
            ..
        } => Ok(TheStart::Present {
            entered: adopt_the_removal(request)?,
        }),
        CloneAbsence::Reused {
            guid,
        } => Err(RemovalStop::TheCloneNameWasReused {
            name: recorded.clone_dataset,
            recorded_guid: recorded.clone_guid.file_name(),
            live_guid: guid.file_name(),
        }),
        CloneAbsence::Gone => match head {
            HeadWord::Requested | HeadWord::Unknown | HeadWord::Gone => {
                let lost: NamesToBeLost = NamesToBeLost {
                    slot: String::from(entry.slot),
                    dataset: recorded.clone_dataset.clone(),
                    snapshots: plan
                        .named_snapshots()
                        .iter()
                        .map(the_snapshot_name)
                        .collect(),
                    bookmarks: match request
                        .reads
                        .bookmarks_of(recorded.clone_dataset.as_str(), recorded.clone_guid)
                    {
                        Ok(objects) => objects.iter().map(the_full_name_of).collect(),
                        Err(_) => Vec::new(),
                    },
                };
                Ok(TheStart::Gone {
                    plan,
                    plan_path,
                    lost,
                    pool: recorded.pool,
                })
            }
            HeadWord::Present | HeadWord::Refused | HeadWord::Owed => {
                Err(RemovalStop::TheCloneIsTheSettlingCommands {
                    slot: String::from(entry.slot),
                    path: plan_path,
                    head: String::from(head.word()),
                })
            }
        },
    };
}

/// What:
///  The entry's own order over a plan that already stands:
///  prove,
///  request the unmount again,
///  verify it,
///  and rewrite the plan under this run's nonce with every earlier line kept.
/// Why:
///  A retry after a cancel presents the kept plan,
///  adopts it under its own nonce and proceeds to the first deferred check,
///  so the unmount is requested again and the plan's `unmountNonce` names the new receipt.
///  The design's rule that an `unknown` name is settled by the head-present arm runs here,
///  before the rewrite,
///  so the plan never holds a name whose state the live inventory contradicts.
///
/// # Throws
/// A plan with no live intent,
/// a check that refused,
/// or a plan write that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = adoptTheRemoval(request);
/// ```
pub fn adopt_the_removal(request: &TheStartingRemoval<'_>) -> Result<EnteredRemoval, RemovalStop> {
    let entry: &RemovalEntry<'_> = request.entry;
    // What: the first of this entry's two positions: the read of this account's holders and every refusal it makes, which
    //       stands before the preparation rewrites anything, a person's lock included.
    // Why:  a refusal here is the state a person can walk away from: this removal has unmounted nothing at the slot and
    //  read no mount there, the person's lock stands where they wrote it, the plan an earlier run left is not rewritten
    //  and no process is ended.
    //  The clone's own record is read for it because the scan is made for the clone that record names, and the
    //  preparation
    //  below reads the same record again with the proofs it makes over it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedForTheRead = readTheRecordedBinding(commonDir, slot);
    // const found = theHoldersAReadSeesBeforeTheLocksAnswer({ slot, clone: recordedForTheRead, holders, forcedArm, force, changed: theStateTheArmIsTold(true, ForcedActs.nothing()) });
    // ```
    let recorded_for_the_read: RecordedBinding =
        read_the_recorded_binding(entry.common_dir, entry.slot)?;
    let found: Option<TheHoldersItsReadFound> =
        the_holders_a_read_sees_before_the_locks_answer(&TheHoldersABriefReadSees {
            slot: entry.slot,
            clone: &recorded_for_the_read,
            holders: request.holders,
            forced_arm: request.forced_arm,
            force: request.force,
            changed: the_state_the_arm_is_told(true, &ForcedActs::nothing()),
        })?;
    let (mut prepared, standing): (PreparedRemoval, Option<DestructionPlan>) =
        prepare_the_removal_over_a_plan(
            &ThePreparedInputs {
                entry,
                reads: request.reads,
                force: request.force,
                forced_before: ForcedActs::nothing(),
            },
            WhatTheEntryDoesWithAPlan::AdoptsOneThatStands,
        )?;
    let Some(plan) = standing else {
        return Err(RemovalStop::APlanStands {
            slot: String::from(entry.slot),
            path: PathBuf::new(),
        });
    };
    refuse_the_live_intent(request.probe, plan.facts.clone_dataset.as_str())?;
    // What: clear the comparison clone after the read-only proof and before this removal unmounts or destroys anything.
    // Why:  the comparison clone hangs on the same origin snapshot this removal destroys, so a removal that cannot
    //  clear it stops with every record still standing, and a resumed removal leaves no comparison clone behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleared = request.compareCloneCleanup.cleanUp(entry.commonDir, entry.slot);
    // if (cleared.err) throw theStopNamingWhatForceDid(stop('comparison clone not cleared', cleared.err), prepared.forced);
    // ```
    let cleared: Result<(), RemovalStop> = match request
        .compare_clone_cleanup
        .clean_up(entry.common_dir, entry.slot)
    {
        Ok(()) => Ok(()),
        Err(reason) => Err(RemovalStop::CompareCloneNotCleared {
            slot: String::from(entry.slot),
            reason,
        }),
    };
    a_stop_naming_what_force_did_for(cleared, &prepared.forced)?;
    // What: the second of this entry's two positions: the endings in place of the holders that read passed, after the last
    //       refusal this entry can make from a read and before it asks the handler for its second unmount.
    // Why:  the rows are the first position's own scan and every holder is weighed again from its own record, so nothing
    //  this removal may not end is ended and a holder that changed in between meets the state it is in now. The state the
    //  refusal names is what the preparation changed before it, because a person's lock may already be gone at this point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = endTheHoldersTheReadPassed(found, forcedArm, theStateTheArmIsTold(true, prepared.forced));
    // prepared.forced.lines.push(...made.lines);
    // ```
    let made: TheEndingsItMade = a_stop_naming_what_force_did_for(
        end_the_holders_the_read_passed(
            found.as_ref(),
            request.forced_arm,
            the_state_the_arm_is_told(true, &prepared.forced),
        ),
        &prepared.forced,
    )?;
    prepared.forced.lines.extend(made.lines);
    // What: the plan this run rewrites and the file it publishes it at, which every step after the endings makes.
    // Why:  those steps stand after the endings this entry made, so their stop carries the line of a person's lock this
    //  command deleted and the lines of the processes it ended; that sentence is built beside those steps
    //  (`removal_entry_unmount_and_plan.rs`), and this body names the one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [rewrittenPlan, planPath] = thePlanAResumedRemovalWrites({ commonDir, slot, staging, unmount, clock, prepared }, plan);
    // ```
    let clone_mounted_nowhere: bool = the_clone_is_mounted_nowhere(
        plan.facts.clone_dataset.as_str(),
        plan.facts.target.as_path(),
    );
    let (rewritten_plan, plan_path): (DestructionPlan, PathBuf) =
        the_plan_a_resumed_removal_writes(
            &TheUnmountAndThePlan {
                common_dir: entry.common_dir,
                slot: entry.slot,
                staging: request.staging,
                unmount: request.unmount,
                clock: request.clock,
                prepared: &prepared,
                force: request.force,
                values: request.forced_arm,
                after_a_wait: request.after_a_wait,
            },
            plan,
            clone_mounted_nowhere,
        )?;
    let lost: NamesToBeLost = NamesToBeLost {
        slot: String::from(entry.slot),
        dataset: prepared.recorded.clone_dataset.clone(),
        snapshots: rewritten_plan
            .named_snapshots()
            .iter()
            .map(the_snapshot_name)
            .collect(),
        bookmarks: prepared.lost.bookmarks.clone(),
    };
    return Ok(EnteredRemoval {
        pool: prepared.recorded.pool,
        plan: rewritten_plan,
        plan_path,
        lost,
        forced: prepared.forced,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_resume_tests.rs"]
mod tests;
