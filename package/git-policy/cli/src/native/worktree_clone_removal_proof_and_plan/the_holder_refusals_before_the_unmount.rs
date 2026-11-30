//! What:
//!  The refusals a two-force removal makes from the account's own reads
//!  before it asks the root handler to unmount the clone,
//!  and the rows it hands the forced arm for them.
//! Why:
//!  The project's answer of 2026-11-30 puts the refusals first:
//!  "Before the removal asks for the unmount it makes the refusals it can make from reads,
//!  and stops with the worktree still mounted,
//!  no plan and no process ended"
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)").
//!  So a stop here leaves the clone mounted at its slot,
//!  the snapshots, bookmarks and registration as they were,
//!  and no destruction plan on disk.
//!  The endings stay where the fifth answer of 2026-11-28 put them,
//!  after the plan and in the child,
//!  and the act weighs the holders again for one that appeared in between.
//!  Only two forces ask the arm, as they do after the plan:
//!  one force and none refuse at the holder scan after the plan,
//!  with the sentence that says the clone stays unmounted,
//!  and a scan that saw no holder asks nothing and the removal goes on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseTheHoldersAReadSeesBeforeTheUnmount({ slot, clone, holders, forcedArm, force });   // throws RemovalStop
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderTheScanNamed,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
};
use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::worktree_clone_removal_proof_and_plan::fresh_holder_scan::{
    FreshHolderScan,
    the_holder_lines,
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_identities::RecordedBinding;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;

/// What:
///  Everything the read before the unmount asks about:
///  the slot its sentences name,
///  the clone the scan is made for,
///  the scan,
///  the arm that makes the refusals,
///  and how many forces the command carried.
/// Why:
///  The rows the arm weighs come from this removal's own scan,
///  and the arm that refuses them is the one the order is handed,
///  so one value carries the whole question and no caller can pair a slot with another clone's scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersABriefReadSees = { slot; clone; holders; forcedArm; force };
/// ```
pub(crate) struct TheHoldersABriefReadSees<'a> {
    /// The slot the removal is about,
    /// which every refusal's sentence names.
    pub(crate) slot: &'a str,
    /// The clone the add recorded,
    /// whose dataset and GUID the scan is made for.
    pub(crate) clone: &'a RecordedBinding,
    /// The removal's own fresh all-namespace scan,
    /// and nothing for a way in that makes no holder read before the unmount,
    /// which is every way in of one force or none.
    pub(crate) holders: Option<&'a dyn FreshHolderScan>,
    /// The arm a two-force removal hands its holders to,
    /// and nothing for a way in that makes no holder read before the unmount.
    pub(crate) forced_arm: Option<&'a dyn TheHoldersAForceEnds>,
    /// How many forces the command carried.
    pub(crate) force: RemovalForce,
}

/// What:
///  The rows the forced arm reads one scan's holders by:
///  the scan's own line about each namespace,
///  and the live task it read that namespace through.
/// Why:
///  The arm names a holder in a sentence by the namespace and the place the copy stands,
///  and it reads the holder's record through the task,
///  so the two facts travel together and neither side re-reads the other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = theHoldersTheScanNamed(scan);
/// ```
pub(crate) fn the_holders_the_scan_named(scan: &HolderScan) -> Vec<AHolderTheScanNamed> {
    // What: the rows built so far, one per namespace the scan saw holding this clone.
    // Why:  the caller wants them all as one list, in the scan's own order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: AHoldersAnswer[] = [];
    // ```
    let mut rows: Vec<AHolderTheScanNamed> = Vec::with_capacity(scan.holders.len());
    for holder in &scan.holders {
        // What: one row, which is the scan's line about the namespace and the task it read it through.
        // Why:  the arm names a holder by the line and reads its record through the task.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push({ at: theScanLine(holder), task: holder.task });
        // ```
        rows.push(AHolderTheScanNamed {
            at: the_scan_line(holder),
            task: holder.task.clone(),
        });
    }
    // What: the whole list, which is what the arm is handed.
    // Why:  a value the caller borrows as one slice, so the arm and the sentence see the same rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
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
    // What: the mount points this namespace holds the clone at, as text.
    // Why:  a person reads where the copy is, and one namespace can hold it at more than one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points: string[] = [];
    // ```
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        // What: one mount's place as text, which the `.display()` call makes of a path.
        // Why:  a path is bytes, and a sentence is text, so the lossy conversion is deliberate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // points.push(mount.mountPoint);
        // ```
        points.push(mount.mount_point.display().to_string());
    }
    return format!(
        "namespace {} holds it at {}",
        holder.namespace,
        points.join(", ")
    );
}

/// What:
///  Refuse the removal where a read proves it cannot finish,
///  before the clone leaves its slot.
/// Why:
///  A refusal here is the state a person can walk away from:
///  the worktree stands mounted at its slot, no plan is written and nothing was ended.
///  The refusals are the arm's own words,
///  because the arm is the folder that keeps the table of endings and the sentence each refusal prints.
///  A command with fewer than two forces ends no holder,
///  so it makes none of these refusals here and meets its holders after the plan instead.
///
/// # Throws
/// The scan's own refusal,
/// or the arm's sentence for a holder this removal may not finish with,
/// carried as the stop the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseTheHoldersAReadSeesBeforeTheUnmount({ slot, clone, holders, forcedArm, force });
/// ```
pub(crate) fn refuse_the_holders_a_read_sees_before_the_unmount(
    the: &TheHoldersABriefReadSees<'_>
) -> Result<(), RemovalStop> {
    // What: the two seams a two-force way in hands over, and nothing for a way in that makes no such read.
    // Why:  only two forces ask the arm, and a way in that hands none keeps every refusal where it was, after the plan.
    let (Some(holders), Some(forced_arm)) = (the.holders, the.forced_arm) else {
        return Ok(());
    };
    // What: whether this command carried the count that ends a holder, which is two and no other.
    // Why:  one force and none end nothing, so their holders are met after the plan as they always were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!the.force.isTwice()) return;
    // ```
    if !the.force.is_twice() {
        return Ok(());
    }
    // What: one fresh all-namespace scan of the clone the add recorded, or the scan's own refusal.
    // Why:  the rows the arm weighs are this removal's own read, and the `?` hands a scan that could not run to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scan = holders.holdersOf(clone.cloneDataset, clone.cloneGuid);   // throws RemovalStop
    // ```
    let scan: HolderScan = holders.holders_of(
        the.clone.clone_dataset.as_str(),
        the.clone.clone_guid,
    )?;
    // What: every place the scan saw this clone held, before anything weighs them.
    // Why:  the act is reached only when a scan named a holder, so a scan that named none asks the arm nothing here either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theHolderLines(scan).length === 0) return;
    // ```
    if the_holder_lines(&scan).is_empty() {
        return Ok(());
    }
    let rows: Vec<AHolderTheScanNamed> = the_holders_the_scan_named(&scan);
    // What: the arm's answer for the rows this scan named, which ends nothing and writes nothing.
    // Why:  a refusal here stops the removal with the clone still mounted, and an answer with no refusal lets it ask for the unmount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // forcedArm.beforeTheCloneLeavesItsSlot({ slot, dataset, holders: rows });
    // ```
    return match forced_arm.before_the_clone_leaves_its_slot(&TheHoldersAForceAsksAbout {
        slot: the.slot,
        dataset: the.clone.clone_dataset.as_str(),
        holders: rows.as_slice(),
    }) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said: refusal.said,
        }),
    };
}
