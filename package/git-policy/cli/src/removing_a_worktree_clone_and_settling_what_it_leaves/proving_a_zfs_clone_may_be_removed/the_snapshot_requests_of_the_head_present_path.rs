//! What:
//!  The pass one removal makes over the names its plan has not settled:
//!  the settlement by the live inventory,
//!  the amendment a new own snapshot takes,
//!  one request per chunk with a fresh holder scan and the deferred-origin check before each,
//!  and the plan write each answer leaves.
//! Why:
//!  The checks sit immediately before the requests they guard,
//!  and the plan is published after each answer,
//!  so a kill inside a request leaves the record of every answer that preceded it.
//!  It sits beside the head-present path rather than inside it,
//!  which keeps that file to the order a removal takes and this one to the pass it repeats.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! sendTheRemaining(input, folder, plan, planned, planPath, pool, requests, residual, forced);
//! publishThePlan(folder, plan, slot, whatBecameOfTheClone);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_names_and_states::the_names_not_destroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    the_removal_dies_at,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction::{
    record_the_answer,
    refuse_a_marked_or_replaced_origin,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::{
    amend_the_plan,
    settle_the_recorded_names,
    the_new_own_snapshots,
};
use super::removal_reads::{a_sendable_snapshot_set, an_inventory_or_its_refusal};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_outcome::BatchOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::plan_requests;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::{
    RequestResult,
    send_request,
};

/// What:
///  One pass over one removal's remaining names:
///  settle them by the live inventory,
///  amend the plan with the clone's own history it does not name,
///  and send one request per chunk,
///  with a fresh holder scan and the deferred-origin check before each.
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
pub(super) fn send_the_remaining(
    input: &RemovalCompletion<'_>,
    folder: &PlanFolder,
    plan: &mut DestructionPlan,
    planned: &crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::planned_origin::PlannedOrigin,
    plan_path: &std::path::Path,
    pool: &str,
    requests: &mut Vec<BatchOutcome>,
    residual: &mut usize,
    _forced: &mut ForcedActs,
    first_scan: &mut Option<HolderScan>,
    names_are_settled: bool,
) -> Result<(), RemovalStop> {
    let mut first_scan: Option<HolderScan> = first_scan.take();
    if !names_are_settled {
        let live: Vec<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject> =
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
    }
    let remaining: Vec<String> = the_names_not_destroyed(plan);
    if remaining.is_empty() {
        return Ok(());
    }
    let the_pool: String = String::from(pool);
    let requested = a_sendable_snapshot_set(
        plan_requests(the_pool.as_str(), remaining.as_slice(), input.budget),
        requests.len(),
    )?;
    for chunk in requested.chunks() {
        *residual = (*residual).max(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_holder_scan::refuse_the_holders_before_a_snapshot(
                input,
                plan,
                &mut first_scan,
            )?,
        );
        refuse_a_marked_or_replaced_origin(input.check, planned, plan)?;
        let answer: RequestResult = a_sendable_snapshot_set(
            send_request(input.snapshots, the_pool.as_str(), chunk.as_slice()),
            requests.len(),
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
        the_removal_dies_at("after-first-snapshot");
        requests.push(outcome);
    }
    return Ok(());
}

/// Every live snapshot of the clone,
/// which is the inventory the absence rule and the amendment read.
pub(super) fn the_live_snapshots(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<
    Vec<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject>,
    RemovalStop,
>{
    return an_inventory_or_its_refusal(
        input
            .reads
            .snapshots_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid),
        plan.facts.clone_dataset.as_str(),
    );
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
pub(crate) fn publish_the_plan(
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
