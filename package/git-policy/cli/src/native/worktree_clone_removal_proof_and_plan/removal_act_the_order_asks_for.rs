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
//!  (`foundation/the_holders_a_forced_removal_hands_over.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theActTheRemovalAsksFor(input, plan, acts, rest);   // throws the stop the order takes
//! ```

use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::incomplete_reads::IncompleteRead;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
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
use crate::worktree_clone_removal_proof_and_plan::the_holder_refusals_before_the_unmount::the_holders_the_scan_named;
use std::path::Path;

/// What:
///  One scan in the two shapes the arm's question is made of.
/// Why:
///  The rows are the holders the arm weighs,
///  and the blind lines are the namespaces it refuses on,
///  so a caller that holds both can ask the same question at either point of
///  the order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheScanAsTheArmAsksFor = { rows; blind };
/// ```
pub(crate) struct TheScanAsTheArmAsksFor {
    /// One entry per holder namespace the scan found.
    pub(crate) rows: Vec<AHolderTheScanNamed>,
    /// One sentence per read that left a namespace's mounts unknown.
    pub(crate) blind: Vec<String>,
}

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
    let asked: TheScanAsTheArmAsksFor = the_holders_the_scan_named(&scan);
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
        holders: asked.rows.as_slice(),
        blind: asked.blind.as_slice(),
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
///  One scan as the forced arm is asked about it:
///  every holder namespace it named,
///  and the reads it could not make that leave a namespace's mounts unknown.
/// Why:
///  The order asks the arm both before the unmount, where a refusal leaves the
///  clone at its slot,
///  and after the plan,
///  and the arm's question is the same one,
///  so one function builds it once and the two call sites cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = theHoldersTheScanNamed(scan);   // { rows, blind }
/// ```
pub(crate) fn the_holders_the_scan_named(scan: &HolderScan) -> TheScanAsTheArmAsksFor {
    let mut rows: Vec<AHolderTheScanNamed> = Vec::with_capacity(scan.holders.len());
    for holder in &scan.holders {
        // What: every mount of the clone this namespace holds, as the namespace spells it.
        // Why:  the act names where a holder keeps the copy, and the reads it makes of the namespace's tasks are
        //  compared with those paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mounts = holder.mounts.map((m) => ({ mountId: m.mountId, mountPoint: m.mountPoint }));
        // ```
        let mut mounts: Vec<AHeldMount> = Vec::with_capacity(holder.mounts.len());
        for mount in &holder.mounts {
            mounts.push(AHeldMount {
                mount_id: mount.mount_id,
                mount_point: mount.mount_point.clone(),
            });
        }
        rows.push(AHolderTheScanNamed {
            at: the_scan_line(holder),
            namespace: String::from(holder.namespace()),
            mounts,
            task: holder.task.clone(),
        });
    }
    // What: the reads the scan could not make that say it did not read every namespace it meant to.
    // Why:  a namespace whose mounts are unknown is a state force has nothing to pass, so the act refuses it before any
    //  signal; a namespace link this account may not read at all is the destroy-anyway residual the project accepted,
    //  and a task that ended between the listing and the read is churn, so neither is one of these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blind = scan.incomplete.filter(meansTheScanFellShort).map(describe);
    // ```
    let mut blind: Vec<String> = Vec::new();
    for read in &scan.incomplete {
        if !the_scan_fell_short(read) {
            continue;
        }
        blind.push(the_blind_line(read));
    }
    return TheScanAsTheArmAsksFor {
        rows,
        blind,
    };
}

/// What:
///  Whether one incomplete read says the scan did not read a namespace it
///  meant to read.
/// Why:
///  The act refuses on such a read,
///  and two kinds must not be among them:
///  a thread whose mount-namespace link this account may not read,
///  which on this machine is most of the process table (719 of 1045 entries
///  read on 2026-11-30),
///  so refusing there would refuse every ordinary removal,
///  and a task that ended between the listing and its read,
///  which is churn the namespace's other tasks answer.
///  A namespace whose table could not be opened,
///  one no live task was left to read through,
///  and the scan's own listing and namespace bounds are the reads that leave
///  the act not knowing what stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fellShort = ['listing','table-unreadable','no-live-member','namespaces-past-the-bound'].includes(read.kind());
/// ```
fn the_scan_fell_short(read: &IncompleteRead) -> bool {
    return matches!(
        read,
        IncompleteRead::Listing { .. }
            | IncompleteRead::TableUnreadable { .. }
            | IncompleteRead::NoLiveMember { .. }
            | IncompleteRead::NamespacesPastTheBound { .. }
    );
}

/// What:
///  One incomplete read in the words the act's refusal quotes.
/// Why:
///  The refusal names what the scan could not read,
///  and each cause names its own namespace or folder,
///  so a person can look at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `${read.kind()} ${read.namespace() ?? read.procRoot}`;
/// ```
fn the_blind_line(read: &IncompleteRead) -> String {
    let word: &str = read.kind();
    return match read {
        IncompleteRead::Listing {
            proc_root,
            reason,
        } => format!("{word} of {}: {reason}", proc_root.display()),
        IncompleteRead::TableUnreadable {
            namespace,
            task,
            reason,
        } => format!("{word} in {namespace} through {}: {reason}", task.display()),
        IncompleteRead::NoLiveMember {
            namespace,
            tasks_tried,
            reason,
        } => format!("{word} in {namespace} after {tasks_tried} tasks: {reason}"),
        IncompleteRead::NamespacesPastTheBound {
            bound,
        } => format!("{word} at {bound} namespaces"),
        other => format!("{word} in {}", other.namespace().unwrap_or("this machine")),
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
