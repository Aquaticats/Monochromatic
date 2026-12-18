//! What:
//!  The act's own caller,
//!  asked once by the removal's order:
//!  the fresh scan that sees the holders,
//!  the plan the order wrote,
//!  and the answer the act gives.
//!  It holds the row builder the read before the unmount also hands the arm.
//! Why:
//!  Round 4 built the request that ends a holder through a pin,
//!  round 3 built the requester's unit,
//!  and round 7 built the detached child;
//!  this file is where the removal's order asks them,
//!  once,
//!  after the entry unmounted the clone and wrote the plan,
//!  and before this removal's first destroy.
//!  The refusals a read can make are made before the unmount instead
//!  (`the_holder_refusals_before_the_unmount.rs`),
//!  and this call reads the holders again because one can appear in between.
//!  The order may not name the forced folder,
//!  so the ask and its answer travel by the seam in `foundation`
//!  (`the_parts_that_run_as_root_and_the_scans_they_make/the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam/the_holders_a_forced_removal_hands_over.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theActTheRemovalAsksFor(input, plan, acts, rest);   // throws the stop the order takes
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHolderTheScanNamed,
    TheActToMake,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    WhereTheActWasMade,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_lines_a_scan_prints::the_holder_lines;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::RemovalClaim;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::{
    the_record_path,
    write_the_handed_on_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_scan_as_the_arm_asks_about_it::the_holders_the_scan_named;
use std::path::Path;

/// What:
///  Ask the forced act for its own caller,
///  once,
///  before this removal makes its first act.
/// Why:
///  Two forces end what holds the clone,
///  and a holder that is the command's own session leader or one of its ancestors
///  can be ended by no process this command started in place,
///  so the act is a step of the order rather than a pass after it.
///  It is asked after the entry's own unmount and plan,
///  which is what makes the clone the act meets one already unmounted from its slot:
///  a holder that refuses that unmount stops the removal before this call,
///  and the holder the act meets is one that did not refuse it.
///  The refusals this act makes from reads alone were made once already,
///  before the unmount (`the_holder_refusals_before_the_unmount.rs`),
///  and they are made again here because a holder can appear in between.
///  A scan that saw no holder asks nothing and the removal goes on as it does without one,
///  and a smaller count never reaches the act.
///
/// # Throws
/// The holders a fresh scan saw under a smaller count,
/// the act's own refusal,
/// or the state a detached child is the one that answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theActTheRemovalAsksFor(input, plan, acts);
/// ```
fn the_reread_for_the_order(place: &ThePlanToReread<'_>) -> Result<(), String> {
    let guid: DatasetGuid = match DatasetGuid::parse(place.dataset_guid.to_string().as_str()) {
        Ok(guid) => guid,
        Err(refusal) => return Err(refusal.message()),
    };
    return match read_an_existing_plan(place.common_dir, guid) {
        Ok(Some(_plan)) => Ok(()),
        Ok(None) => Err(String::from(
            "no destruction plan stands at the file the order wrote, so the child has nothing to act for",
        )),
        Err(refusal) => Err(refusal.message(place.common_dir)),
    };
}

pub(crate) fn the_act_the_removal_asks_for(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    acts: &mut ForcedActs,
    rest: &dyn crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheRestOfTheRemoval,
    claim: &RemovalClaim,
) -> Result<(), RemovalStop> {
    let scan: HolderScan = input
        .holders
        .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)?;
    let lines: Vec<String> = the_holder_lines(&scan);
    if lines.is_empty() {
        return Ok(());
    }
    if !input.force.is_twice() {
        return Err(RemovalStop::HoldersSeeTheClone {
            slot: String::from(input.entry.slot),
            holders: lines,
            incomplete: scan.incomplete_reads(),
        });
    }
    // What: where this clone's forced act files its answer and its own lines,
    //       which is the account's own record home and not the handler's `/run` folder.
    // Why:  an account without privilege cannot write the handler's folder,
    //  so the answer the next command prints must live where the account already writes
    //  (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trace = ForcedActTraces.home(input.entry.commonDir);
    // ```
    let trace: ForcedActTraces = ForcedActTraces::home(input.entry.common_dir);
    // What: every place this fresh scan saw the clone held, in the shape the act weighs.
    // Why:  the act is asked only when a scan named a holder,
    //  and a read the scan could not finish is no part of the answer:
    //  no unfinished read of the scan stops a two-force removal, and the report prints how many there were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = theHoldersTheScanNamed(scan);
    // ```
    let rows: Vec<AHolderTheScanNamed> = the_holders_the_scan_named(&scan);
    // What: the plan's own reader, which only this folder knows, is what the detached child rereads through.
    // Why:  the child must prove the plan it acts for is the one this order wrote, and the grammar is here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reread = (place) => readAnExistingPlan(place.commonDir, guid(place.datasetGuid))?.ok ?? throw ...;
    // ```
    let made: WhereTheActWasMade = input.forced_arm.before_the_removal_acts(&TheActToMake {
        slot: input.entry.slot,
        dataset: plan.facts.clone_dataset.as_str(),
        common_dir: input.entry.common_dir,
        dataset_guid: plan.facts.clone_guid.value(),
        plan_path: Path::new(input.entry.common_dir).to_path_buf(),
        holders: rows.as_slice(),
        reread: &the_reread_for_the_order,
        rest,
        records_root: Path::new("/proc"),
        claim: TheClaimTheChildTakesOver {
            file: claim.path().to_path_buf(),
            prefix: claim.prefix(),
        },
        trace: TheForcedActsTrace {
            receipt: trace.receipt_path(plan.facts.clone_guid).as_path(),
            lines: trace.lines_path(plan.facts.clone_guid).as_path(),
            nonce: plan.facts.unmount_nonce.as_str(),
        },
    });
    return match made {
        WhereTheActWasMade::InThisCommand {
            lines: ended,
        } => {
            acts.lines.extend(ended);
            Ok(())
        }
        // What: a child that said which session it started and one that did not are the same stop.
        // Why:  both leave the slot's claim to the child, and `complete_the_removal` hands it over for this stop alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'in-a-child-of-its-own-session': case 'the-child-may-be-running': throw new TheActWentToAChildOfItsOwnSession(said);
        // ```
        WhereTheActWasMade::InAChildOfItsOwnSession {
            said,
            ..
        }
        | WhereTheActWasMade::TheChildMayBeRunning {
            said,
        } => {
            // What: the small record the owner's answer asks the command to write when it hands the removal on.
            // Why: the child removes the binding and the plan the receipt reader starts from,
            // so the report it keeps reaches nobody unless a record keyed by the slot's name
            // says work is left
            // (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
            // "Whether a later command says that a removal handed on to a new program finished").
            // The child adds what the report came to when it finishes;
            // this write stands for a child that never does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wrote = writeTheHandedOnRecord(commonDir, slot, plan.facts.cloneGuid);
            // throw new TheActWentToAChildOfItsOwnSession(wrote.ok ? said : `${said}${theUnwrittenRecord(wrote.error)}`);
            // ```
            let note: String = match write_the_handed_on_record(
                input.entry.common_dir,
                input.entry.slot,
                plan.facts.clone_guid,
            ) {
                Ok(()) => String::new(),
                Err(refusal) => format!(
                    "the record of this hand-over could not be written at {} ({refusal}), so no later command of this slot says what the new program's report names.\n",
                    the_record_path(input.entry.common_dir, input.entry.slot).display()
                ),
            };
            return Err(RemovalStop::TheActWentToAChildOfItsOwnSession {
                said: format!("{said}{note}"),
            });
        }
        WhereTheActWasMade::Refused {
            said,
        } => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said,
        }),
    };
}
