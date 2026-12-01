//! What:
//!  The refusals a two-force removal makes from the account's own reads
//!  before it asks the root handler to unmount the clone:
//!  a command the service manager started whose control-group line names no unit,
//!  a holder's record this account may not read,
//!  and a holder of a kind the table does not end by ending its blockers.
//! Why:
//!  The project's answer of 2026-11-30 puts the refusals first:
//!  "Before the removal asks for the unmount it makes the refusals it can make from reads,
//!  and stops with the worktree still mounted,
//!  no plan and no process ended"
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)").
//!  So a stop here leaves the clone mounted at its slot,
//!  the snapshots,
//!  bookmarks and registration as they were,
//!  and no destruction plan on disk.
//!  The endings stay where the fifth answer of 2026-11-28 put them,
//!  after the plan and in the child,
//!  and the act asks every read here again for a holder that appeared in between.
//!  Only two forces ask the arm,
//!  as they do after the plan:
//!  one force and none refuse at the holder scan after the plan,
//!  with the sentence that says the clone stays unmounted,
//!  and a scan that saw no holder asks nothing and the removal goes on.
//!  A read the holder scan could not finish is no refusal here:
//!  by the owner's answer of 2026-12-01,
//!  no unfinished read of the scan stops a two-force removal,
//!  so this read weighs the holders the scan named and goes on,
//!  and the report prints how many reads were unfinished
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseTheHoldersAReadSeesBeforeTheUnmount({ slot, clone, holders, forcedArm, force });   // throws RemovalStop
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
};
use crate::worktree_clone_removal_proof_and_plan::fresh_holder_scan::{
    FreshHolderScan,
    the_holder_lines,
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_identities::RecordedBinding;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use crate::worktree_clone_removal_proof_and_plan::the_scan_as_the_arm_asks_about_it::the_holders_the_scan_named;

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
///  Refuse the removal where a read proves it cannot finish,
///  before the clone leaves its slot.
/// Why:
///  A refusal here is the state a person can walk away from:
///  the worktree stands mounted at its slot,
///  no plan is written and nothing was ended.
///  The refusals are the arm's own words,
///  because the arm is the folder that keeps the table of endings and the sentence each refusal prints.
///  A read the scan could not finish refuses nothing here,
///  because the answer of 2026-12-01 gives the act the holders the scan saw and the
///  report the count of reads it could not complete,
///  and a command with fewer than two forces ends no holder,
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
    let scan: crate::clone_holder_scan::holder_scan::HolderScan =
        holders.holders_of(the.clone.clone_dataset.as_str(), the.clone.clone_guid)?;
    // What: every place the scan saw this clone held, before anything weighs them.
    // Why:  the act is reached only when a scan named a holder, and a scan that named none but could not read a
    //  namespace holds its refusal to the act's own read, so this early read keeps the act's reach exactly.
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
    let answer: Result<(), AHolderItCannotEnd> =
        forced_arm.before_the_clone_leaves_its_slot(&TheHoldersAForceAsksAbout {
            slot: the.slot,
            dataset: the.clone.clone_dataset.as_str(),
            holders: rows.as_slice(),
        });
    return match answer {
        Ok(()) => Ok(()),
        Err(refusal) => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said: refusal.said,
        }),
    };
}
