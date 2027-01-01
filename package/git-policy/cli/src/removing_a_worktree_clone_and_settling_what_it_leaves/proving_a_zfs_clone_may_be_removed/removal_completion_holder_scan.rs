//! What:
//!  The one fresh all-namespace scan this removal takes before every destroy it sends:
//!  the holders it named,
//!  the reads it could not finish,
//!  and what two forces do with the holders a smaller count stops on.
//! Why:
//!  A holder the scan sees blocks destruction even when the slot is clear,
//!  and an incomplete read is the residual the destroy-anyway decision accepts,
//!  so the two answers travel apart and this call answers both.
//!  Two forces are the count that ends a holder,
//!  and this is the one point every refusal the record keeps past two forces has already passed at:
//!  the lineage proof,
//!  the plan's own refusals and the lock are the entry's,
//!  and the deferred-origin check runs before the request this scan guards.
//!  What the arm answers is folded in here rather than decided here:
//!  an arm that made endings adds its lines to the report,
//!  and one that made none is the stop this removal takes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unfinished = refuseTheHolders(input, plan, forced);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_lines_a_scan_prints::{
    holders_for_the_record,
    the_holder_lines,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    AHolderOfAHeldWorktree,
    record_held_worktree,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_self_cancelling_step::{
    TheStopTheRemovalTakes,
    cancelled_at,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;

/// What:
///  What the fresh scan after the unmount says about the holders it saw:
///  clear,
///  a holder whose task uses the clone,
///  or a holder that has only the mount.
/// Why:
///  A holder that uses the clone still cancels a removal without a force,
///  while a holder that has only a copy of the mount leaves the clone unmounted and its destruction owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HoldersAfterTheUnmount =
///   | { kind: 'clear'; scan }
///   | { kind: 'mount-only'; lines; incomplete };
/// ```
pub(super) enum HoldersAfterTheUnmount {
    /// No holder remains,
    /// with the scan the first destroy after it reuses.
    Clear {
        /// The one fresh scan after the unmount.
        scan: HolderScan,
    },
    /// Holders remain,
    /// and none is shown to use the clone.
    MountOnly {
        /// The scan's holder lines.
        lines: Vec<String>,
        /// How many reads the scan could not complete.
        incomplete: usize,
    },
}

/// What:
///  Read the root unmount scan and the fresh scan after the unmount,
///  and tell a holder that uses the clone from one that has only the mount.
/// Why:
///  A missing or mismatched root scan still stops the removal;
///  an incomplete read of a task is not proof of use and stops no removal;
///  only a removal without a force reaches here and takes the owed path,
///  and its one scan is then the scan the first destroy uses.
///
/// # Throws
/// The root scan refusal,
/// or a fresh scan that could not be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = holdersAfterTheUnmount(input, plan);
/// ```
pub(super) fn holders_after_the_unmount(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<HoldersAfterTheUnmount, RemovalStop> {
    // What: scan until no user of the clone stands or the removal's short while ends; the loop's value is the
    //       scan that still shows one.
    // Why:  a process that is leaving must not cancel the removal (issue 7256).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { const scan = holdersOf(clone); ...; if (!(await wait?.anotherTry(slot, lines))) break; }
    // ```
    let (scan, lines, incomplete) = loop {
        let scan = input
            .holders
            .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)?;
        if let Err(report) = input.holders.check_the_unmount_scan(
            plan.facts.clone_guid,
            &plan.facts.unmount_nonce,
            plan.facts.clone_dataset.as_str(),
        ) {
            let holders: Vec<AHolderOfAHeldWorktree> = holders_for_the_record(&scan);
            remember_held_holders(input, plan, holders.as_slice());
            let the = TheStopTheRemovalTakes {
                cancelling: input.cancelling,
                common_dir: input.entry.common_dir,
                slot: input.entry.slot,
                plan: Some(plan),
                holders: &[],
                stop: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheStopPoint::AtTheRootScan,
            };
            return Err(RemovalStop::TheRootScanStoppedADelete {
                report,
                cancellation: cancelled_at(&the).map(Box::new),
            });
        }
        let incomplete: usize = scan.incomplete_reads();
        let lines: Vec<String> = the_holder_lines(&scan);
        if lines.is_empty() {
            return Ok(HoldersAfterTheUnmount::Clear {
                scan,
            });
        }
        let using: Vec<String> = input.holders.holders_that_use_the_clone(&scan)?;
        if scan.own_mounts.is_empty() && using.is_empty() {
            return Ok(HoldersAfterTheUnmount::MountOnly {
                lines,
                incomplete,
            });
        }
        if let Some(wait) = input.unmount.the_wait_under(input.force)
            && wait.another_try(input.entry.slot, lines.join("\n").as_str())
        {
            continue;
        }
        break (scan, lines, incomplete);
    };
    let holders: Vec<AHolderOfAHeldWorktree> = holders_for_the_record(&scan);
    remember_held_holders(input, plan, holders.as_slice());
    let the = TheStopTheRemovalTakes {
        cancelling: input.cancelling,
        common_dir: input.entry.common_dir,
        slot: input.entry.slot,
        plan: Some(plan),
        holders: lines.as_slice(),
        stop: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheStopPoint::ByAScanBeforeADelete,
    };
    if let Some(stopped) = cancelled_at(&the) {
        return Err(stopped);
    }
    return Err(RemovalStop::HoldersSeeTheClone {
        slot: String::from(input.entry.slot),
        holders: lines,
        incomplete,
    });
}

/// What:
///  One holder check before a snapshot destroy,
///  which refuses the holders it sees and reports the reads it could not finish,
///  and which uses the scan after the unmount when the first chunk follows it.
/// Why:
///  A holder the scan sees blocks destruction even when the slot is clear,
///  and an incomplete read is the residual the destroy-anyway decision accepts,
///  so the two answers travel apart.
///  A later chunk after one destroy runs a fresh scan before it,
///  because OpenZFS deletes a clone's snapshot while another namespace still mounts the clone.
///
/// # Throws
/// Holders the scan named,
/// or the forced arm's own refusal of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unfinished = refuseTheHoldersBeforeASnapshot(input, plan, firstScan);
/// ```
pub(super) fn refuse_the_holders_before_a_snapshot(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    first_scan: &mut Option<HolderScan>,
) -> Result<usize, RemovalStop> {
    return refuse_the_holders_with_record(input, plan, first_scan);
}

/// What:
///  The root scan check before the head destroy.
/// Why:
///  `ZFS_IOC_DESTROY` itself answers `EBUSY` while anything holds the dataset,
///  and the removal already waits on that answer and searches for who keeps it busy,
///  so the head needs no second full all-namespace scan.
///
/// # Throws
/// The root scan refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseTheHoldersBeforeTheHead(input, plan);
/// ```
pub(super) fn refuse_the_holders_before_the_head(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<(), RemovalStop> {
    return verify_the_root_scan(input, plan);
}

/// Write the held-worktree record for the holders a scan named,
/// so a later automatic removal skips while those processes still run.
pub(super) fn remember_held_holders(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    holders: &[AHolderOfAHeldWorktree],
) {
    if holders.is_empty() {
        return;
    }
    if let Err(reason) = record_held_worktree(
        input.entry.common_dir,
        input.entry.slot,
        plan.facts.target.as_path(),
        holders,
    ) {
        warn(
            "worktreeHeldRemoval",
            format!(
                "the held record of {} could not be written: {reason}",
                plan.facts.target.display()
            )
            .as_str(),
        );
    }
}

/// Check the root unmount scan before a delete,
/// recording only holders a fresh scan sees now when it refuses.
fn verify_the_root_scan(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<(), RemovalStop> {
    // A successful receipt from an older service can coexist with a private mount.
    // Preserve its evidence even when this account cannot see that namespace.
    if let Err(report) = input.holders.check_the_unmount_scan(
        plan.facts.clone_guid,
        &plan.facts.unmount_nonce,
        plan.facts.clone_dataset.as_str(),
    ) {
        // Record only holders a fresh scan sees now, not every mount a stale pre-unmount scan
        // named: a copy that follows the host's unmount is gone after the unmount and is no
        // holder that should keep this worktree's automatic removal away.
        if let Ok(scan) = input
            .holders
            .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)
        {
            let holders: Vec<AHolderOfAHeldWorktree> = holders_for_the_record(&scan);
            remember_held_holders(input, plan, holders.as_slice());
        }
        let the = TheStopTheRemovalTakes {
            cancelling: input.cancelling,
            common_dir: input.entry.common_dir,
            slot: input.entry.slot,
            plan: Some(plan),
            holders: &[],
            stop: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheStopPoint::AtTheRootScan,
        };
        return Err(RemovalStop::TheRootScanStoppedADelete {
            report,
            cancellation: cancelled_at(&the).map(Box::new),
        });
    }
    return Ok(());
}

/// The holders refusal,
/// with the scan written into the held-worktree record.
fn refuse_the_holders_with_record(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    first_scan: &mut Option<HolderScan>,
) -> Result<usize, RemovalStop> {
    verify_the_root_scan(input, plan)?;
    let (scan, lines) = loop {
        let scan = match first_scan.take() {
            Some(scan) => scan,
            None => input
                .holders
                .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)?,
        };
        let lines: Vec<String> = the_holder_lines(&scan);
        // A holder that is leaving is asked about again while the removal's short while lasts.
        if !lines.is_empty()
            && let Some(wait) = input.unmount.the_wait_under(input.force)
            && wait.another_try(input.entry.slot, lines.join("\n").as_str())
        {
            continue;
        }
        break (scan, lines);
    };
    if !lines.is_empty() {
        let holders: Vec<AHolderOfAHeldWorktree> = holders_for_the_record(&scan);
        remember_held_holders(input, plan, holders.as_slice());
        // The scan before a delete is the design's own stop point: a holder the scan sees stops the destruction and a
        //  removal without a forced arm puts the clone back rather than going on.
        let the: TheStopTheRemovalTakes<'_> = TheStopTheRemovalTakes {
            cancelling: input.cancelling,
            common_dir: input.entry.common_dir,
            slot: input.entry.slot,
            plan: Some(plan),
            holders: lines.as_slice(),
            stop: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheStopPoint::ByAScanBeforeADelete,
        };
        if let Some(stopped) = cancelled_at(&the) {
            return Err(stopped);
        }
        // What: two forces end what holds the clone, and one force or none stops here.
        // Why:  the record keeps two forces as the count that ends every endable holder, so the act is
        //  asked at that count alone and a smaller one never reaches it. The act itself is asked once by
        //  the order before this scan (`removal_act_the_order_asks_for::the_act_the_removal_asks_for`), so this
        //  scan only says whether a holder is still here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!input.force.isTwice()) throw holdersSeeTheClone;
        // throw holdersSeeTheClone;   // the act before the order's first act is where two forces end one
        // ```
        if !input.force.is_twice() {
            return Err(RemovalStop::HoldersSeeTheClone {
                slot: String::from(input.entry.slot),
                holders: lines,
                incomplete: scan.incomplete_reads(),
            });
        }
        return Err(RemovalStop::TheForcedActEndedTheHoldersFirst {
            slot: String::from(input.entry.slot),
            holders: lines,
            incomplete: scan.incomplete_reads(),
        });
    }
    return Ok(scan.incomplete_reads());
}
