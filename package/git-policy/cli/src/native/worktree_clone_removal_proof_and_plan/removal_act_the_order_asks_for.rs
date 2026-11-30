//! What:
//!  The act's own caller,
//!  asked once by the removal's order:
//!  the fresh scan that sees the holders,
//!  the plan the order wrote,
//!  and the answer the act gives.
//! Why:
//!  Round 4 built the request that ends a holder through a pin,
//!  round 3 built the requester's unit,
//!  and round 7 built the detached child;
//!  this file is where the removal's order asks them,
//!  once,
//!  after the entry unmounted the clone and wrote the plan,
//!  and before this removal's first destroy.
//!  The order may not name the forced folder,
//!  so the ask and its answer travel by the seam in `foundation`
//!  (`foundation/the_holders_a_forced_removal_hands_over.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theActTheRemovalAsksFor(input, plan, acts, rest);   // throws the stop the order takes
//! ```

use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderTheScanNamed,
    TheActToMake,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    WhereTheActWasMade,
};
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::forced_act_traces::ForcedActTraces;
use crate::worktree_clone_removal_proof_and_plan::fresh_holder_scan::the_holder_lines;
use crate::worktree_clone_removal_proof_and_plan::plan_reading::read_an_existing_plan;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_inputs::RemovalCompletion;
use crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::ForcedActs;
use crate::worktree_clone_removal_proof_and_plan::removal_slot_claim::RemovalClaim;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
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
pub(crate) fn the_act_the_removal_asks_for(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    acts: &mut ForcedActs,
    rest: &dyn crate::foundation::the_holders_a_forced_removal_hands_over::TheRestOfTheRemoval,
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
    let mut rows: Vec<AHolderTheScanNamed> = Vec::with_capacity(scan.holders.len());
    for holder in &scan.holders {
        rows.push(AHolderTheScanNamed {
            at: the_scan_line(holder),
            task: holder.task.clone(),
        });
    }
    // What: the plan's own reader, which only this folder knows, is what the detached child rereads through.
    // Why:  the child must prove the plan it acts for is the one this order wrote, and the grammar is here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reread = (place) => readAnExistingPlan(place.commonDir, guid(place.datasetGuid))?.ok ?? throw ...;
    // ```
    let reread = |place: &ThePlanToReread<'_>| {
        let guid: DatasetGuid = DatasetGuid::parse(place.dataset_guid.to_string().as_str())
            .map_err(|refusal| return refusal.message())?;
        return match read_an_existing_plan(place.common_dir, guid) {
            Ok(Some(_plan)) => Ok(()),
            Ok(None) => Err(String::from(
                "no destruction plan stands at the file the order wrote, so the child has nothing to act for",
            )),
            Err(refusal) => Err(refusal.message(place.common_dir)),
        };
    };
    let made: WhereTheActWasMade = input.forced_arm.before_the_removal_acts(&TheActToMake {
        slot: input.entry.slot,
        dataset: plan.facts.clone_dataset.as_str(),
        common_dir: input.entry.common_dir,
        dataset_guid: plan.facts.clone_guid.value(),
        plan_path: Path::new(input.entry.common_dir).to_path_buf(),
        holders: rows.as_slice(),
        reread: &reread,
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
        WhereTheActWasMade::InAChildOfItsOwnSession {
            said,
            ..
        } => Err(RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        }),
        WhereTheActWasMade::Refused {
            said,
        } => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said,
        }),
    };
}

/// What:
///  One holder namespace as the scan wrote it,
///  in the one line a sentence lists it by.
/// Why:
///  A holder is a namespace and the mounts of this clone it keeps,
///  and a person reads where the copy is rather than a namespace's number alone,
///  so the line names both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `namespace ${holder.namespace} holds it at ${holder.mounts.map((m) => m.mountPoint).join(', ')}`;
/// ```
fn the_scan_line(holder: &NamespaceHolder) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return format!(
        "namespace {} holds it at {}",
        holder.namespace,
        points.join(", ")
    );
}
