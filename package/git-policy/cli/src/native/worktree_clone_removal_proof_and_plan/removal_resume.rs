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
//!  A clone destroyed outside the wrapper while the plan says `present` or `refused` is the
//!  settling command's case,
//! and a removal refuses it.
//!  The entry over a plan that stands asks the forced arm at the same two positions the fresh entry does,
//!  and in the same order:
//!  the read of this account's holders and every refusal it makes stand before the preparation answers
//!  a person's lock or rewrites the plan,
//!  so a refusal there leaves the lock and the standing plan where the earlier run left them,
//!  and the endings in place stand after the last refusal this entry can make from a read
//!  and before it asks the handler for the unmount a second time.
//!  A refusal of either position names the state it leaves,
//!  which at this entry says the clone stands mounted at its slot with the plan an earlier run left
//!  standing and not rewritten.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const started = startTheRemoval({ entry, reads, unmount, clock, probe });
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::TheEndingsItMade;
use crate::worktree_clone_mount_handler::sweep_dataset_reader::DatasetReader;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::a_stops_first_act::the_stop_naming_what_force_did;
use crate::worktree_clone_removal_proof_and_plan::loss_names::NamesToBeLost;
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
use crate::worktree_clone_removal_proof_and_plan::plan_reading::read_an_existing_plan;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_words::HeadWord;
use crate::worktree_clone_removal_proof_and_plan::removal_clock::RemovalClock;
use crate::worktree_clone_removal_proof_and_plan::removal_entry::{
    EnteredRemoval,
    EnteringTheRemoval,
    RemovalEntry,
    ThePreparedInputs,
    enter_the_removal_with_force,
    prepare_the_removal_over_a_plan,
};
use crate::worktree_clone_removal_proof_and_plan::removal_entry_facts::{
    facts_of,
    refuse_a_plan_of_another_clone,
};
use crate::worktree_clone_removal_proof_and_plan::removal_entry_types::{
    PreparedRemoval,
    WhatTheEntryDoesWithAPlan,
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::ForcedActs;
use crate::worktree_clone_removal_proof_and_plan::removal_forced_start::the_forced_start_past_a_plan;
use crate::worktree_clone_removal_proof_and_plan::removal_head_destroy::{
    CloneAbsence,
    the_clone_absence,
};
use crate::worktree_clone_removal_proof_and_plan::removal_identities::{
    RecordedBinding,
    prove_the_adds_registration,
    read_the_recorded_binding,
};
use crate::worktree_clone_removal_proof_and_plan::removal_reads::RemovalPoolReads;
use crate::worktree_clone_removal_proof_and_plan::removal_resume_live_intent::refuse_the_live_intent;
use crate::worktree_clone_removal_proof_and_plan::removal_snapshot_settlement::settle_the_recorded_names;
use crate::worktree_clone_removal_proof_and_plan::removal_staging_folder::RemovalStagingFolder;
use crate::worktree_clone_removal_proof_and_plan::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
};
use crate::worktree_clone_removal_proof_and_plan::the_holder_refusals_before_the_unmount::{
    TheHoldersABriefReadSees,
    TheHoldersItsReadFound,
    end_the_holders_the_read_passed,
    the_holders_a_read_sees_before_the_locks_answer,
    the_state_the_arm_is_told,
};
use crate::worktree_clone_removal_proof_and_plan::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    UnmountProof,
    verify_the_answer,
};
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
    });
}

/// What:
///  Where one removal starts,
///  over the force a person's command carried.
/// Why:
///  A force changes where a removal starts:
///  a destruction plan that cannot be read is refused without one and gone past
///  with one,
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
        crate::worktree_clone_binding_record::registration_home::plans_folder(entry.common_dir)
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
            })?,
        });
    };
    refuse_a_plan_of_another_clone(&plan, &recorded)?;
    let head: HeadWord = plan.head;
    let absence: CloneAbsence = the_clone_absence(
        request.probe,
        recorded.clone_dataset.as_str(),
        recorded.clone_guid,
    )
    .map_err(|stop| {
        // The design asks this refusal to name the plan and the failed read, and the settling command
        //  for every head word but `gone` (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
        //  "Which resume path a removal takes").
        return match stop {
            RemovalStop::DoesNotAnswer {
                reason,
                ..
            } => RemovalStop::TheClonesAbsenceCouldNotBeProved {
                slot: String::from(entry.slot),
                path: plan_path.clone(),
                head: String::from(head.word()),
                reason,
            },
            other => other,
        };
    })?;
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
                        .map(|snapshot| return snapshot.name.clone())
                        .collect(),
                    bookmarks: request
                        .reads
                        .bookmarks_of(recorded.clone_dataset.as_str(), recorded.clone_guid)
                        .map(|objects| {
                            return objects
                                .iter()
                                .map(|object| return object.full_name())
                                .collect();
                        })
                        .unwrap_or_default(),
                };
                Ok(TheStart::Gone {
                    plan,
                    plan_path,
                    lost,
                    pool: recorded.pool,
                })
            }
            HeadWord::Present | HeadWord::Refused => {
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
    // Why:  a refusal here is the state a person can walk away from: the worktree stands mounted at its slot, the person's
    //  lock stands where they wrote it, the plan an earlier run left is not rewritten and no process is ended. The
    //  clone's own record is read for it because the scan is made for the clone that record names, and the preparation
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
    let Some(mut plan) = standing else {
        return Err(RemovalStop::APlanStands {
            slot: String::from(entry.slot),
            path: PathBuf::new(),
        });
    };
    refuse_the_live_intent(request.probe, plan.facts.clone_dataset.as_str())?;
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
    let made: TheEndingsItMade = end_the_holders_the_read_passed(
        found.as_ref(),
        request.forced_arm,
        the_state_the_arm_is_told(true, &prepared.forced),
    )
    .map_err(|stop| return the_stop_naming_what_force_did(stop, &prepared.forced))?;
    prepared.forced.lines.extend(made.lines);
    // What: the clone the handler will name, which the pool answered for the name the add's record holds.
    // Why: the handler opens the staging folder and files its receipt from the dataset it verified in the pool, so a
    //  removal that named the record's GUID makes a folder nothing opens over a reused name and waits for an answer
    //  filed under another (issue 6672).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloneGuid = prepared.proven.identities.clone.guid;
    // ```
    let clone_guid: DatasetGuid = prepared.proven.identities.clone.guid;
    // What: one mapping for every stop this entry makes from the staging folder to the plan's publish.
    // Why:  every one of those steps stands after the endings, so a stop at any of them carries what force did before it:
    //  the line of a person's lock this command deleted and the lines of the processes it ended are the parts no later
    //  command restores, and the sentence of an unfinished unmount sends a person to find a holder this same command
    //  may have ended (the alpha.62 read's L1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const afterTheEndings = (stop: RemovalStop) => theStopNamingWhatForceDid(stop, prepared.forced);
    // ```
    let after_the_endings =
        |stop: RemovalStop| return the_stop_naming_what_force_did(stop, &prepared.forced);
    // The handler's unmount turn opens this folder before anything else, so the wrapper makes it before it asks.
    request
        .staging
        .make_the_folder(clone_guid)
        .map_err(after_the_endings)?;
    let intent: RemovalIntent = RemovalIntent::fresh().map_err(after_the_endings)?;
    let answer = request
        .unmount
        .request_the_unmount(&intent.mount_intent(), clone_guid)
        .map_err(after_the_endings)?;
    let proof: UnmountProof = verify_the_answer(
        &answer,
        &ExpectedUnmount {
            clone_guid,
            nonce: intent.nonce.clone(),
        },
    )
    .map_err(after_the_endings)?;
    prove_the_adds_registration(entry.common_dir, &prepared.recorded).map_err(after_the_endings)?;
    plan.facts = facts_of(
        &prepared.recorded,
        &prepared.proven,
        &proof,
        prepared.registration,
        request.clock,
    )
    .map_err(after_the_endings)?;
    settle_the_recorded_names(&mut plan, prepared.proven.inventory.objects.as_slice())
        .map_err(after_the_endings)?;
    let folder: PlanFolder = PlanFolder::open_or_create(entry.common_dir)
        .map_err(|refusal| {
            return RemovalStop::PlanUnreadable {
                slot: String::from(entry.slot),
                path: crate::worktree_clone_binding_record::registration_home::plans_folder(
                    entry.common_dir,
                ),
                refusal,
                what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
            };
        })
        .map_err(after_the_endings)?;
    let plan_path: PathBuf = folder
        .publish(&plan)
        .map_err(|refusal| {
            return RemovalStop::ThePlanCouldNotHoldTheAnswer {
                path: folder.path().join(prepared.recorded.clone_guid.file_name()),
                said: refusal.message(folder.path()),
            };
        })
        .map_err(after_the_endings)?;
    let lost: NamesToBeLost = NamesToBeLost {
        slot: String::from(entry.slot),
        dataset: prepared.recorded.clone_dataset.clone(),
        snapshots: plan
            .named_snapshots()
            .iter()
            .map(|snapshot| return snapshot.name.clone())
            .collect(),
        bookmarks: prepared.lost.bookmarks.clone(),
    };
    return Ok(EnteredRemoval {
        pool: prepared.recorded.pool,
        plan,
        plan_path,
        lost,
        forced: prepared.forced,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_resume_tests.rs"]
mod tests;
