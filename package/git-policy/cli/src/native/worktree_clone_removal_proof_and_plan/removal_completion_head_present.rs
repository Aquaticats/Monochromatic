//! What:
//!  The path where the clone still stands:
//!  the origin cleanup record published before the first destroy,
//!  the snapshot requests with a fresh holder scan and the deferred-origin check before each,
//!  the plan amended with the clone's own history,
//!  the head destroy,
//!  the origin attempt,
//!  the Git settle and the removal's own records.
//! Why:
//!  The checks sit immediately before the requests they guard,
//!  each chunk of a split included,
//!  because a mark set between two checks is the accepted residual
//!  and a check that ran earlier proves nothing about the request it does not guard.
//!  A name the answer leaves is the next run's:
//!  the design retries only after identifying the new own snapshot and reproving the plan,
//!  never on an unexplained refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! publishTheOriginRecord(input, plan);
//! sendTheRemaining(input, folder, plan, planned, planPath, pool, requests, residual);
//! const head = destroyTheHead({ plan, folder, probe, device });
//! ```

use crate::worktree_clone_removal_proof_and_plan::loss_names::NamesToBeLost;
use crate::worktree_clone_removal_proof_and_plan::plan_names_and_states::{
    the_names_destroyed,
    the_names_not_destroyed,
    the_states_of,
};
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_words::HeadWord;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_inputs::RemovalCompletion;
use crate::worktree_clone_removal_proof_and_plan::removal_destruction::{
    planned_origin_of,
    record_the_answer,
    refuse_a_marked_or_replaced_origin,
};
use crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::ForcedActs;
use crate::worktree_clone_removal_proof_and_plan::removal_head_destroy::HeadDestroyed;
use crate::worktree_clone_removal_proof_and_plan::removal_head_destroy_the_act_asks_again::{
    TheHeadDestroyTheRemovalReaches,
    the_head_destroy_the_act_asks_again,
};
use crate::worktree_clone_removal_proof_and_plan::removal_origin_of_an_unproved_clone::{
    the_origin_of_a_clone_the_pool_did_not_prove,
    the_stop_carrying_the_origins_line,
};
use crate::worktree_clone_removal_proof_and_plan::removal_origin_step::{
    attempt_the_origin_cleanup,
    publish_the_origin_record,
};
use crate::worktree_clone_removal_proof_and_plan::removal_records_end::{
    RecordsGone,
    WhichCloneThisRunDestroyed,
    remove_the_removal_records,
};
use crate::worktree_clone_removal_proof_and_plan::removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};
use crate::worktree_clone_removal_proof_and_plan::removal_self_cancelling_step::{
    TheStopTheRemovalTakes,
    cancelled_at,
};
use crate::worktree_clone_removal_proof_and_plan::removal_settle::SettleAnswer;
use crate::worktree_clone_removal_proof_and_plan::removal_settle_step::settle_the_registration;
use crate::worktree_clone_removal_proof_and_plan::removal_slot_claim::ClaimEnd;
use crate::worktree_clone_removal_proof_and_plan::removal_snapshot_settlement::{
    amend_the_plan,
    settle_the_recorded_names,
    the_new_own_snapshots,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use crate::worktree_clone_snapshot_batch::snapshot_batch_outcome::BatchOutcome;
use crate::worktree_clone_snapshot_batch::snapshot_batch_plan::plan_requests;
use crate::worktree_clone_snapshot_batch::snapshot_batch_send::{
    RequestResult,
    send_request,
};
use std::path::PathBuf;
/// The path where the clone stands:
/// the origin record,
/// the snapshot requests,
/// the head destroy,
/// the origin attempt,
/// the settle and the records.
pub(super) fn the_head_present_path(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    entered: crate::worktree_clone_removal_proof_and_plan::removal_entry::EnteredRemoval,
    lost: NamesToBeLost,
) -> Result<TheRemovalDone, RemovalStop> {
    // What: every stop this path takes after the entry's unmount, with the clause that says the clone left its slot
    //       and the command that puts it back.
    // Why:  the proof of the add's registration, the plan's facts, the settlement and the two clocks stand after the
    //  unmount, and their own sentences say what refused without saying that the slot is an empty folder, so a person
    //  reads here where the clone is (finding L3 of the second-pass read of 0.6.1-alpha.67, of 2026-12-07).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return thePathWhileTheCloneStands(input, folder, entered, lost).catch((stop) => stop.afterTheUnmount(input.entry.slot));
    // ```
    return the_path_while_the_clone_stands(input, folder, entered, lost)
        .map_err(|stop| return stop.after_the_unmount(input.entry.slot));
}

/// What:
///  The steps of the head-present path themselves,
///  so one caller says that the clone left its slot before any of them stopped.
/// Why:
///  The path is one region after the entry's unmount,
///  and a clause written at each stop would be written four times and drift.
///
/// # Throws
/// The step that stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = thePathWhileTheCloneStands(input, folder, entered, lost);
/// ```
fn the_path_while_the_clone_stands(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    entered: crate::worktree_clone_removal_proof_and_plan::removal_entry::EnteredRemoval,
    lost: NamesToBeLost,
) -> Result<TheRemovalDone, RemovalStop> {
    let planned = planned_origin_of(input.entry.slot, &entered);
    if entered.plan.head == HeadWord::Gone {
        return Err(RemovalStop::ThePlanContradictsThePool {
            head: String::from(HeadWord::Gone.word()),
            clone: entered.plan.facts.clone_dataset.clone(),
        });
    }
    // What force did is read before the plan moves out of the value, because the report prints it and the records' end
    //  removes the plan file a forced run went past.
    let mut forced: ForcedActs = entered.forced.clone();
    let mut plan: DestructionPlan = entered.plan;
    let plan_path: PathBuf = entered.plan_path;
    let pool: String = entered.pool;
    // The record is published before the first destroy, and the attempt after the head reads it again.
    //
    // What: a run that destroyed a clone it could not prove publishes no origin cleanup record, and destroys the one
    //  snapshot that clone's own origin property named after the clone's head goes.
    // Why: that record is the add's own word about a snapshot it made, and a clone the pool answered with another GUID
    //  is not the one that word is about, so nothing here carries a cleanup past the clone
    //  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
    //  "Two forces destroy the origin snapshot of a clone the wrapper could not prove").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (forced.answeredGuid === undefined) publishTheOriginRecord(input, plan);
    // ```
    let the_clone_was_proved: bool = forced.answered_guid.is_none();
    if the_clone_was_proved {
        publish_the_origin_record(input, &plan)?;
    }
    let mut requests: Vec<BatchOutcome> = Vec::new();
    let mut residual: usize = 0;
    // One pass settles what the pool holds, amends the plan with own history it does not name, and
    // sends what remains in one request per chunk. A name the answer leaves is the next run's:
    // the design retries only after identifying the new own snapshot and reproving the plan,
    // never on an unexplained refusal.
    send_the_remaining(
        input,
        &folder,
        &mut plan,
        &planned,
        plan_path.as_path(),
        pool.as_str(),
        &mut requests,
        &mut residual,
        &mut forced,
    )?;
    let after_the_batch: Vec<
        crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject,
    > = the_live_snapshots(input, &plan)?;
    settle_the_recorded_names(
        &mut plan,
        after_the_batch.as_slice(),
        WhatBecameOfTheClone::Standing,
    )?;
    let added = the_new_own_snapshots(&plan, after_the_batch.as_slice())?;
    let amended: bool = !added.is_empty();
    if amended {
        amend_the_plan(&mut plan, added.as_slice(), WhatBecameOfTheClone::Standing)?;
        plan.facts.run = input.clock.run()?;
    }
    publish_the_plan(
        &folder,
        &plan,
        input.entry.slot,
        WhatBecameOfTheClone::Standing,
    )?;
    if amended {
        // The own snapshot appeared after this run's first enumeration, so every check runs again and
        // the amendment is submitted once. Every name the first request left keeps its line.
        send_the_remaining(
            input,
            &folder,
            &mut plan,
            &planned,
            plan_path.as_path(),
            pool.as_str(),
            &mut requests,
            &mut residual,
            &mut forced,
        )?;
        let after_the_amendment: Vec<
            crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject,
        > = the_live_snapshots(input, &plan)?;
        settle_the_recorded_names(
            &mut plan,
            after_the_amendment.as_slice(),
            WhatBecameOfTheClone::Standing,
        )?;
        publish_the_plan(
            &folder,
            &plan,
            input.entry.slot,
            WhatBecameOfTheClone::Standing,
        )?;
    }
    let remaining: Vec<String> = the_names_not_destroyed(&plan);
    if !remaining.is_empty() {
        return Err(RemovalStop::TheSnapshotsRemain {
            names: the_states_of(&plan, remaining.as_slice()),
        });
    }
    residual = residual.max(
        crate::worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders(
            input, &plan,
        )?,
    );
    refuse_a_marked_or_replaced_origin(input.check, &planned, &plan)?;
    // What: the destroy is asked under the two numbers the forced act answers, and that step is the destruction step's.
    // Why:  the removal may not name the folder that sets the bound, so the arm the crate root threads down answers it,
    //  and a build whose bound is unset stops here rather than reading one refusal as final.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = theHeadDestroyTheActAsksAgain({ plan, folder, probe: input.probe, device: input.head, forcedArm: input.forcedArm });
    // ```
    let head: HeadDestroyed =
        the_head_destroy_the_act_asks_again(TheHeadDestroyTheRemovalReaches {
            plan: &mut plan,
            folder: &folder,
            slot: input.entry.slot,
            probe: input.probe,
            device: input.head,
            forced_arm: input.forced_arm,
        })?;
    // The last stop point the design names: a holder outlasts the head destroy. The kernel answers `EBUSY` with every
    //  one of the clone's own snapshots already gone, which is a holder and not a name this run left.
    if head.head == HeadWord::Refused {
        // What: the plan write the head's own step could not make stand, said beside the stop this arm takes.
        // Why:  the pool refused the destroy or answered a holder, and that fault is what a person acts on first;
        //  a plan that could not record the word is added to it as a second sentence and never takes its place
        //  (finding L1 of the second-pass read of 0.6.1-alpha.67, of 2026-12-07).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const andTheWrite = (stop) => head.theWriteThatFailed === undefined ? stop : { kind: 'the-stop-and-the-plan-write-that-failed', stop, planWrite };
        // ```
        let and_the_write = |stop: RemovalStop| -> RemovalStop {
            let Some(failed) = head.the_write_that_failed.as_ref() else {
                return stop;
            };
            return RemovalStop::TheStopAndThePlanWriteThatFailed {
                stop: Box::new(stop),
                plan_write: Box::new(
                    crate::worktree_clone_removal_proof_and_plan::removal_head_destroy::the_plan_write_the_head_could_not_record(
                        input.entry.slot,
                        failed,
                    ),
                ),
            };
        };
        let left: Vec<String> = the_names_not_destroyed(&plan);
        if left.is_empty() && head.errno == u32::try_from(libc::EBUSY).ok() {
            let the: TheStopTheRemovalTakes<'_> = TheStopTheRemovalTakes {
                cancelling: input.cancelling,
                common_dir: input.entry.common_dir,
                slot: input.entry.slot,
                plan: Some(&plan),
                holders: &[],
                stop: crate::worktree_clone_removal_proof_and_plan::the_self_cancelling_seam::TheStopPoint::AtTheHeadDestroy,
            };
            if let Some(stopped) = cancelled_at(&the) {
                return Err(and_the_write(stopped));
            }
            // What: the destroy answered a holder through every ask the act's own bound allowed, so the stop names that
            //  word and the pool's answer rather than only an errno.
            // Why:  a mount's last reference can be released a moment after the task that held it goes, and a person
            //  reads here that the act already kept asking and what the pool said instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return stop('holder-still-holds', plan.facts.cloneDataset, head.said, head.asks, head.waited);
            // ```
            return Err(and_the_write(RemovalStop::TheDestroyStillMetAHolder {
                clone: plan.facts.clone_dataset.clone(),
                said: head.said.clone(),
                asks: head.asks,
                waited_milliseconds: head.waited.as_millis(),
            }));
        }
        return Err(and_the_write(RemovalStop::TheHeadDestroyWasRefused {
            errno: head.errno,
            names: the_states_of(&plan, left.as_slice()),
        }));
    }
    let origin: OriginCleanupDone = if the_clone_was_proved {
        attempt_the_origin_cleanup(input, &plan)?
    } else {
        the_origin_of_a_clone_the_pool_did_not_prove(input, &plan)
    };
    let destroyed: WhichCloneThisRunDestroyed = if the_clone_was_proved {
        WhichCloneThisRunDestroyed::TheRecordsOwn
    } else {
        WhichCloneThisRunDestroyed::ThePoolsAnswerUnderTheRecordsName
    };
    let settle: SettleAnswer = settle_the_registration(input, &plan, destroyed)
        .map_err(|stop| return the_stop_carrying_the_origins_line(stop, &origin))?;
    let records: RecordsGone = remove_the_removal_records(
        input.entry.common_dir,
        input.entry.slot,
        &plan,
        forced.the_unreadable_plan.as_deref(),
        destroyed,
    )
    .map_err(|stop| return the_stop_carrying_the_origins_line(stop, &origin))?;
    return Ok(TheRemovalDone {
        slot: String::from(input.entry.slot),
        dataset: plan.facts.clone_dataset.clone(),
        destroyed: the_names_destroyed(&plan),
        bookmarks: lost.bookmarks.clone(),
        remaining: Vec::new(),
        head: head.head,
        holder_reads_unfinished: residual,
        origin,
        settle,
        records,
        claim: ClaimEnd::Held,
        forced,
        plan_path,
        requests,
    });
}

/// What:
///  One pass over one removal's remaining names:
///  settle them by the live inventory,
///  amend the plan with the clone's own history it does not name,
///  and send one request per chunk with a fresh holder scan and the deferred-origin check before
///  each.
/// Why:
///  The checks sit immediately before the requests they guard,
///  and the plan is published after each answer,
///  so a kill inside a request leaves the record of every answer that preceded it.
///
/// # Throws
/// A settlement,
/// a scan or a check that refused,
/// or a plan write that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sendTheRemaining(input, folder, plan, planned, planPath, requests, residual, forced);
/// ```
fn send_the_remaining(
    input: &RemovalCompletion<'_>,
    folder: &PlanFolder,
    plan: &mut DestructionPlan,
    planned: &crate::worktree_removal_deferred_origin_check::planned_origin::PlannedOrigin,
    plan_path: &std::path::Path,
    pool: &str,
    requests: &mut Vec<BatchOutcome>,
    residual: &mut usize,
    _forced: &mut ForcedActs,
) -> Result<(), RemovalStop> {
    let live: Vec<crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject> =
        the_live_snapshots(input, plan)?;
    settle_the_recorded_names(plan, live.as_slice(), WhatBecameOfTheClone::Standing)?;
    let added = the_new_own_snapshots(plan, live.as_slice())?;
    if !added.is_empty() {
        amend_the_plan(plan, added.as_slice(), WhatBecameOfTheClone::Standing)?;
        plan.facts.run = input.clock.run()?;
    }
    publish_the_plan(
        folder,
        plan,
        input.entry.slot,
        WhatBecameOfTheClone::Standing,
    )?;
    let remaining: Vec<String> = the_names_not_destroyed(plan);
    if remaining.is_empty() {
        return Ok(());
    }
    let the_pool: String = String::from(pool);
    let requested = plan_requests(the_pool.as_str(), remaining.as_slice(), input.budget).map_err(
        |refusal| {
            return RemovalStop::TheSnapshotSetIsNotSendable {
                said: refusal.to_string(),
                sent: requests.len(),
            };
        },
    )?;
    for chunk in requested.chunks() {
        *residual = (*residual).max(
            crate::worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders(
                input, plan,
            )?,
        );
        refuse_a_marked_or_replaced_origin(input.check, planned, plan)?;
        let answer: RequestResult =
            send_request(input.snapshots, the_pool.as_str(), chunk.as_slice()).map_err(
                |refusal| {
                    return RemovalStop::TheSnapshotSetIsNotSendable {
                        said: refusal.to_string(),
                        sent: requests.len(),
                    };
                },
            )?;
        let RequestResult::Answered(outcome) = answer else {
            continue;
        };
        record_the_answer(
            plan,
            plan_path,
            &outcome,
            input.entry.slot,
            WhatBecameOfTheClone::Standing,
        )?;
        publish_the_plan(
            folder,
            plan,
            input.entry.slot,
            WhatBecameOfTheClone::Standing,
        )?;
        requests.push(outcome);
    }
    return Ok(());
}

/// Every live snapshot of the clone,
/// which is the inventory the absence rule and the amendment read.
fn the_live_snapshots(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<
    Vec<crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject>,
    RemovalStop,
> {
    return input
        .reads
        .snapshots_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)
        .map_err(|reason| {
            return RemovalStop::InventoryUnreadable {
                clone: plan.facts.clone_dataset.clone(),
                reason,
            };
        });
}

/// What:
///  One plan write into the folder that publishes it whole,
///  with the state the removal has reached when the write refuses.
/// Why:
///  Every write of this path stands after the entry's unmount,
///  and a clone the pool proved gone is a different state from one whose batch of snapshots was recorded,
///  so each caller names its own and no sentence claims a state its site does not stand in.
///
/// # Throws
/// A plan write the filesystem refused,
/// with the intent and the plan kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// publishThePlan(folder, plan, slot, whatBecameOfTheClone);
/// ```
pub(super) fn publish_the_plan(
    folder: &PlanFolder,
    plan: &DestructionPlan,
    slot: &str,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<(), RemovalStop> {
    return match folder.publish(plan) {
        Ok(_path) => Ok(()),
        Err(refusal) => Err(RemovalStop::ThePlanCouldNotHoldTheAnswer {
            slot: Some(String::from(slot)),
            path: folder.path().join(plan.facts.clone_guid.file_name()),
            said: refusal.message(folder.path()),
            what_became_of_the_clone,
        }),
    };
}
