//! What:
//!  The path of a removal without a force whose fresh scan after the unmount
//!  sees only holders that have the mount and do not use the clone:
//!  publish the plan with head `owed`,
//!  mark the clone's owed property,
//!  settle the Git registration,
//!  remove the binding and inventories while the plan stays,
//!  and report that the space is freed later.
//! Why:
//!  The folder and Git's entry go at once,
//!  the clone stays unmounted,
//!  and the plan keyed by its GUID is the durable record of the destruction owed.
//!  Nothing of the clone's own snapshots is destroyed before the clone itself can go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = oweTheDestruction(input, folder, entered, lost, lines, incomplete);
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::remove_the_binding_and_inventories_keeping_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle_step::settle_the_registration_of_an_owed_clone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::ClaimEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_snapshot_requests_of_the_head_present_path::publish_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::WhatBecameOfTheClone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;

/// What:
///  Owe one clone's destruction and finish removing its folder and Git entry.
/// Why:
///  A removal without a force that finds only mount-only holders must not destroy snapshots or cancel;
///  it leaves the durable plan saying the destruction is owed and returns a report naming what it waits for.
///
/// # Throws
/// A plan write,
/// settle or record removal that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = oweTheDestruction(input, folder, entered, lost, lines, incomplete);
/// ```
pub(super) fn owe_the_destruction(
    input: &RemovalCompletion<'_>,
    folder: PlanFolder,
    mut plan: DestructionPlan,
    plan_path: std::path::PathBuf,
    forced: ForcedActs,
    lost: NamesToBeLost,
    holder_lines: Vec<String>,
    incomplete: usize,
) -> Result<TheRemovalDone, RemovalStop> {
    plan.head = HeadWord::Owed;
    publish_the_plan(
        &folder,
        &plan,
        input.entry.slot,
        WhatBecameOfTheClone::Standing,
    )?;
    if let Err(error) = input
        .head
        .mark_destruction_owed(plan.facts.clone_dataset.as_str(), plan.facts.run.as_str())
    {
        return Err(RemovalStop::TheOwedPropertyCouldNotBeWritten(
            plan.facts.clone_dataset.clone(),
            format!("{error}"),
        ));
    }
    let settle = settle_the_registration_of_an_owed_clone(input, &plan)?;
    let records = remove_the_binding_and_inventories_keeping_the_plan(
        input.entry.common_dir,
        input.entry.slot,
        &plan,
    )?;
    let said = if holder_lines.is_empty() {
        String::from(
            "the space of this clone is freed later, once no process holds a copy of its mount; it waits for no holder the scan reads",
        )
    } else {
        format!(
            "the space of this clone is freed later, once no process holds a copy of its mount; it waits for: {}",
            holder_lines.join("; ")
        )
    };
    return Ok(TheRemovalDone {
        slot: String::from(input.entry.slot),
        dataset: plan.facts.clone_dataset.clone(),
        destroyed: Vec::new(),
        bookmarks: lost.bookmarks,
        remaining: Vec::new(),
        head: HeadWord::Owed,
        holder_reads_unfinished: incomplete,
        origin: OriginCleanupDone::NoRecord {
            said,
        },
        settle,
        records,
        claim: ClaimEnd::Held,
        forced,
        plan_path,
        requests: Vec::new(),
    });
}
