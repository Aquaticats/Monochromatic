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

use super::loss_names::NamesToBeLost;
use super::plan_names_and_states::{the_names_destroyed, the_names_not_destroyed, the_states_of};
use super::a_stops_first_act::a_stop_after_the_unmount_for;
use super::plan_publication::PlanFolder;
use super::plan_record::DestructionPlan;
use super::plan_words::HeadWord;
use super::removal_completion_holder_scan::{
    HoldersAfterTheUnmount,
    holders_after_the_unmount,
    remember_held_holders,
};
/// The search for who keeps a refused dataset busy,
/// and the lines a person reads about it.
use super::the_words_about_who_keeps_a_dataset_busy::the_lines_about;
use super::who_keeps_a_refused_destroy_busy::{
    WhoKeepsItBusy,
    the_holders_to_record,
};
use super::removal_completion_owe::owe_the_destruction;
use super::removal_completion_inputs::RemovalCompletion;
use super::removal_destruction::{planned_origin_of, refuse_a_marked_or_replaced_origin};
use super::removal_forced_acts::ForcedActs;
use super::removal_head_destroy::HeadDestroyed;
use super::removal_head_destroy_the_act_asks_again::{
    TheHeadDestroyTheRemovalReaches,
    the_head_destroy_the_act_asks_again,
};
use super::removal_origin_of_an_unproved_clone::{
    a_stop_carrying_the_origins_line_for,
    the_origin_of_a_clone_the_pool_did_not_prove,
};
use super::removal_origin_step::{attempt_the_origin_cleanup, publish_the_origin_record};
use super::removal_records_end::{
    RecordsGone,
    WhichCloneThisRunDestroyed,
    remove_the_removal_records,
};
use super::removal_report::{OriginCleanupDone, TheRemovalDone};
use super::removal_self_cancelling_step::{TheStopTheRemovalTakes, cancelled_at};
use super::removal_settle::SettleAnswer;
use super::removal_settle_step::settle_the_registration;
use super::removal_slot_claim::ClaimEnd;
use super::removal_snapshot_settlement::{
    amend_the_plan,
    settle_the_recorded_names,
    the_new_own_snapshots,
};
/// Import the pass that settles the plan's names and sends its remaining snapshots,
///  and the plan write it makes,
///  which sit beside this file so this one keeps to the order a removal takes.
use super::the_plan_writes_of_the_head::the_plan_write_the_head_could_not_record;
use super::the_snapshot_requests_of_the_head_present_path::{
    publish_the_plan,
    send_the_remaining,
    the_live_snapshots,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_outcome::BatchOutcome;
use super::removal_stop::{RemovalStop, WhatBecameOfTheClone};
use std::path::PathBuf;
/// What:
///  Whether the head destroy ended because the pool called the dataset busy,
///  with every one of the clone's own snapshots already gone.
///  `libc::EBUSY` is the kernel's number for "in use".
/// Why:
///  That answer means something uses the dataset,
///  and no name this run left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePoolSaidBusy = (head, plan) => head.word === 'refused' && notDestroyed(plan).length === 0 && head.errno === EBUSY;
/// ```
fn the_pool_said_busy(
    head: &HeadDestroyed,
    plan: &DestructionPlan,
) -> bool {
    // What: `ok()` turns the conversion's `Result` into an `Option`, so two options can be compared.
    // Why:  the kernel's number is signed and the plan's is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return head.errno === EBUSY;
    // ```
    return head.head == HeadWord::Refused
        && the_names_not_destroyed(plan).is_empty()
        && head.errno == u32::try_from(libc::EBUSY).ok();
}

/// The path where the clone stands:
/// the origin record,
/// the snapshot requests,
/// the head destroy,
/// the origin attempt,
/// the settle and the records.
pub(super) fn the_head_present_path(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    entered: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::EnteredRemoval,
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
    return a_stop_after_the_unmount_for(
        the_path_while_the_clone_stands(input, folder, entered, lost),
        input.entry.slot,
    );
}

/// What:
///  The stop of the head-present path,
///  with the plan write the head could not record beside it.
/// Why:
///  A head the pool left standing keeps the write's file and words,
///  and losing them would leave the path's stop saying less than the head does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = head.writeFailed ? { kind: 'the-stop-and-the-plan-write-that-failed', stop, planWrite } : stop;
/// ```
pub(super) fn the_stop_with_the_plan_write(
    stop: RemovalStop,
    head: &HeadDestroyed,
    slot: &str,
) -> RemovalStop {
    let Some(failed) = head.the_write_that_failed.as_ref() else {
        return stop;
    };
    return RemovalStop::TheStopAndThePlanWriteThatFailed {
        stop: Box::new(stop),
        plan_write: Box::new(the_plan_write_the_head_could_not_record(slot, failed)),
    };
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
    entered: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::EnteredRemoval,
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
    let mut residual: usize = 0;
    let mut plan: DestructionPlan = entered.plan;
    let plan_path: PathBuf = entered.plan_path;
    let pool: String = entered.pool;
    let live_objects = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_snapshot_requests_of_the_head_present_path::the_live_snapshots(
        input,
        &plan,
    )?;
    settle_the_recorded_names(
        &mut plan,
        live_objects.as_slice(),
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::WhatBecameOfTheClone::Standing,
    )?;
    let added_before_the_holders =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::the_new_own_snapshots(
            &plan,
            live_objects.as_slice(),
        )?;
    if !added_before_the_holders.is_empty() {
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::amend_the_plan(
            &mut plan,
            added_before_the_holders.as_slice(),
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::WhatBecameOfTheClone::Standing,
        )?;
        plan.facts.run = input.clock.run()?;
    }
    publish_the_plan(
        &folder,
        &plan,
        input.entry.slot,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::WhatBecameOfTheClone::Standing,
    )?;
    if input.force.is_given() {
        // Two forces still meet their holders through the forced arm after the plan.
    } else {
        match holders_after_the_unmount(input, &plan)? {
            HoldersAfterTheUnmount::Clear {
                incomplete: readers_unfinished,
            } => residual = residual.max(readers_unfinished),
            HoldersAfterTheUnmount::MountOnly {
                lines,
                incomplete,
            } => {
                return owe_the_destruction(
                    input, folder, plan, plan_path, forced, lost, lines, incomplete,
                );
            }
        }
    }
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
        true,
    )?;
    let after_the_batch: Vec<
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject,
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
            false,
        )?;
        let after_the_amendment: Vec<
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject,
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
    // What: the wait a typed removal gives a passing block, and nothing for one the commit service carries out.
    // Why:  one deadline covers the whole removal, so this block shares it with the ones before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wait = input.unmount.theWaitUnder(input.force);
    // ```
    let wait = input.unmount.the_wait_under(input.force);
    // What: `loop` is `while (true)`, and `break` with a value answers it.
    // Why:  a pool that says busy is asked again while the wait lasts, with the checks before a destroy made again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { check(); const head = destroy(); if (!busy(head) || !wait?.anotherTry()) return head; }
    // ```
    let head: HeadDestroyed = loop {
        residual = residual.max(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_holder_scan::refuse_the_holders(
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
        let asked: HeadDestroyed =
            the_head_destroy_the_act_asks_again(TheHeadDestroyTheRemovalReaches {
                plan: &mut plan,
                folder: &folder,
                slot: input.entry.slot,
                probe: input.probe,
                device: input.head,
                forced_arm: input.forced_arm,
            })?;
        if the_pool_said_busy(&asked, &plan)
            && let Some(a_wait) = wait
            && a_wait.another_try(
                input.entry.slot,
                format!(
                    "the pool refused to destroy `{}` as busy",
                    plan.facts.clone_dataset
                )
                .as_str(),
            )
        {
            continue;
        }
        break asked;
    };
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
        let left: Vec<String> = the_names_not_destroyed(&plan);
        if the_pool_said_busy(&head, &plan) {
            // What: the search for who keeps the dataset, made once, after the wait and before the clone is put back.
            // Why:  a clone back at its slot is mounted again, and its own users would then be named as keepers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = input.holders.whoKeepsItBusy(plan.cloneDataset, plan.target);
            // ```
            let found: WhoKeepsItBusy = input
                .holders
                .who_keeps_it_busy(plan.facts.clone_dataset.as_str(), plan.facts.target.as_path());
            let keepers: Vec<String> = the_lines_about(&found);
            remember_held_holders(
                input,
                &plan,
                the_holders_to_record(&found, std::slice::from_ref(&plan.facts.target)).as_slice(),
            );
            let the: TheStopTheRemovalTakes<'_> = TheStopTheRemovalTakes {
                cancelling: input.cancelling,
                common_dir: input.entry.common_dir,
                slot: input.entry.slot,
                plan: Some(&plan),
                holders: keepers.as_slice(),
                stop: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheStopPoint::AtTheHeadDestroy,
            };
            if let Some(stopped) = cancelled_at(&the) {
                return Err(the_stop_with_the_plan_write(
                    stopped,
                    &head,
                    input.entry.slot,
                ));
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
            return Err(the_stop_with_the_plan_write(
                RemovalStop::TheDestroyStillMetAHolder {
                    clone: plan.facts.clone_dataset.clone(),
                    said: head.said.clone(),
                    asks: head.asks,
                    waited_milliseconds: head.waited.as_millis(),
                    keepers: keepers.clone(),
                },
                &head,
                input.entry.slot,
            ));
        }
        return Err(the_stop_with_the_plan_write(
            RemovalStop::TheHeadDestroyWasRefused {
                errno: head.errno,
                names: the_states_of(&plan, left.as_slice()),
            },
            &head,
            input.entry.slot,
        ));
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
    let settle: SettleAnswer = a_stop_carrying_the_origins_line_for(
        settle_the_registration(input, &plan, destroyed),
        &origin,
    )?;
    let records: RecordsGone = a_stop_carrying_the_origins_line_for(
        remove_the_removal_records(
            input.entry.common_dir,
            input.entry.slot,
            &plan,
            forced.the_unreadable_plan.as_deref(),
            destroyed,
        ),
        &origin,
    )?;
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
