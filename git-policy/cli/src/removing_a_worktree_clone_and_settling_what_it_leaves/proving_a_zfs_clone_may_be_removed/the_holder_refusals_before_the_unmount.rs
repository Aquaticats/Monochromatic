//! What:
//!  The two positions a two-force removal asks the forced arm at before the clone leaves its slot:
//!  the read of this account's holders and every refusal it makes,
//!  which stands before a person's lock is answered,
//!  and the endings in place of the holders that read passed,
//!  which stand after the last refusal the removal can make from a read and before the unmount.
//! Why:
//!  The project's answers of 2026-11-30 put the refusals first and the endings before the plan,
//!  and the session's two placements of them put the read before the deletion of a lock a person put on the worktree,
//!  so a refusal at the read leaves that lock where it is,
//!  and the endings after the last refusal
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)",
//!  and "Points of the unmount question's draft taken by the session,
//!  with the owner's veto open").
//!  So a stop at the read leaves the clone mounted at its slot,
//!  the snapshots,
//!  bookmarks and registration as they were,
//!  the person's lock standing,
//!  and no destruction plan on disk.
//!  One scan of this account's mount namespaces answers both positions:
//!  the read weighs the rows it named and makes every refusal,
//!  and the position that ends weighs the same rows again from their own records,
//!  so it never ends a holder the read refused by name,
//!  a holder that went in between is no holder now,
//!  and each task's own record is read again at the moment of its signal.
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
//! const found = theHoldersAReadSeesBeforeTheLocksAnswer({ slot, clone, holders, forcedArm, force });   // throws RemovalStop
//! const made = endTheHoldersTheReadPassed(found);                                                     // throws RemovalStop
//! made.lines;   // one line per ending, and one per read that could not be made
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhatTheRemovalChangedBeforeTheRefusal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_lines_a_scan_prints::the_holder_lines;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_scan_as_the_arm_asks_about_it::{
    the_holders_the_scan_named,
    the_mounts_the_scan_named,
};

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
/// type TheHoldersABriefReadSees = { slot; clone; holders; forcedArm; force; changed };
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
    /// What this removal had already changed when this position asked,
    /// which decides what a refusal's sentence may say was changed.
    pub(crate) changed: WhatTheRemovalChangedBeforeTheRefusal,
}

/// What:
///  The rows one scan of this account's mount namespaces named for the clone,
///  kept for the position that ends the holders.
/// Why:
///  One scan answers both positions,
///  so the clone's place in this command's own namespace and the namespaces that hold it
///  are read once and weighed twice,
///  and the second weighing reads each holder's own record again rather than trusting the first's.
///  The slot and the dataset travel with them,
///  because every sentence of both positions names the slot and the clone one scan was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersItsReadFound = { slot; dataset; ownNamespace?; ownMounts; holders };
/// ```
pub(crate) struct TheHoldersItsReadFound {
    /// The slot the removal is about.
    slot: String,
    /// The clone's dataset name,
    /// as the add's record holds it.
    dataset: String,
    /// The mount namespace this command runs in,
    /// as the scan read it,
    /// or nothing when that read could not be made.
    own_namespace: Option<String>,
    /// Every mount of the clone in that namespace.
    own_mounts: Vec<AHeldMount>,
    /// One entry per holder namespace the scan found.
    holders: Vec<AHolderTheScanNamed>,
}

/// What:
///  Read this account's holders of the clone and make every refusal the read proves,
///  before the removal answers a person's lock,
///  and answer the rows the position that ends them weighs.
/// Why:
///  A refusal here is the state a person can walk away from:
///  this removal has unmounted nothing at the slot and read no mount there,
///  the person's lock stands where they wrote it,
///  no plan is written and nothing was ended.
///  The refusals are the arm's own words,
///  because the arm is the folder that keeps the table of endings and the sentence each refusal prints.
///  This call ends nothing:
///  the rows it answers travel to the position the order puts after the last refusal,
///  which weighs them again.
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
/// const found = theHoldersAReadSeesBeforeTheLocksAnswer({ slot, clone, holders, forcedArm, force, changed });
/// ```
pub(crate) fn the_holders_a_read_sees_before_the_locks_answer(
    the: &TheHoldersABriefReadSees<'_>
) -> Result<Option<TheHoldersItsReadFound>, RemovalStop> {
    let Some(scan) = the_rows_the_scan_named(the)? else {
        return Ok(None);
    };
    let rows: Vec<AHolderTheScanNamed> = the_holders_the_scan_named(&scan);
    let own_mounts: Vec<AHeldMount> = the_mounts_the_scan_named(scan.own_mounts.as_slice());
    let found: TheHoldersItsReadFound = TheHoldersItsReadFound {
        slot: String::from(the.slot),
        dataset: the.clone.clone_dataset.clone(),
        own_namespace: scan.own_namespace.clone(),
        own_mounts,
        holders: rows,
    };
    the_refusals_the_read_makes(&found, the.forced_arm, the.changed)?;
    return Ok(Some(found));
}

/// What:
///  End in place the holders a read passed,
///  after the last refusal the removal can make from a read and before it asks for the unmount,
///  and answer the lines the report prints for them.
/// Why:
///  The position this call fills is the order's second one,
///  and the rows are the first position's own scan,
///  weighed again from each holder's record,
///  so a holder the first position refused by name is refused here too and never ended,
///  and a holder that went or changed in between meets the state it is in now.
///  A refusal here carries the acts of force the preparation already made,
///  because a person's lock may already be gone by this point.
///
/// # Throws
/// The arm's sentence for a holder this removal may not finish with,
/// carried as the stop the command prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endTheHoldersTheReadPassed(found);
/// made.lines;   // one line per ending, and one per read that could not be made
/// ```
pub(crate) fn end_the_holders_the_read_passed(
    found: Option<&TheHoldersItsReadFound>,
    forced_arm: Option<&dyn TheHoldersAForceEnds>,
    changed: WhatTheRemovalChangedBeforeTheRefusal,
) -> Result<TheEndingsItMade, RemovalStop> {
    let (Some(the_found), Some(the_arm)) = (found, forced_arm) else {
        return Ok(TheEndingsItMade::default());
    };
    let answer: Result<TheEndingsItMade, AHolderItCannotEnd> =
        the_arm.end_the_holders_the_read_passed(&the_question(the_found, changed));
    return match answer {
        Ok(made) => Ok(made),
        Err(refusal) => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said: refusal.said,
        }),
    };
}

/// What:
///  One fresh all-namespace scan of the clone the add recorded,
///  and nothing for a way in that reads no holder here.
/// Why:
///  Only two forces with a scan and an arm read anything here,
///  and the rows both positions weigh come from this one scan.
///
/// # Throws
/// The scan's own refusal,
/// which is a nonce that could not be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = holders.holdersOf(clone.cloneDataset, clone.cloneGuid);   // throws RemovalStop
/// ```
fn the_rows_the_scan_named(
    the: &TheHoldersABriefReadSees<'_>
) -> Result<Option<crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan>, RemovalStop>{
    // What: the two seams a two-force way in hands over, and nothing for a way in that makes no such read.
    // Why:  only two forces ask the arm, and a way in that hands none keeps every refusal where it was, after the plan.
    let (Some(holders), Some(_forced_arm)) = (the.holders, the.forced_arm) else {
        return Ok(None);
    };
    // What: whether this command carried the count that ends a holder, which is two and no other.
    // Why:  one force and none end nothing, so their holders are met after the plan as they always were.
    if !the.force.is_twice() {
        return Ok(None);
    }
    // What: one fresh all-namespace scan of the clone the add recorded, or the scan's own refusal.
    // Why:  the rows the arm weighs are this removal's own read, and the `?` hands a scan that could not run to the
    //  caller.
    let scan: crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan =
        holders.holders_of(the.clone.clone_dataset.as_str(), the.clone.clone_guid)?;
    // What: nothing at all when the scan saw the clone held nowhere.
    // Why:  a scan that named no holder asks the arm nothing and the removal goes on to its unmount.
    if the_holder_lines(&scan).is_empty() {
        return Ok(None);
    }
    return Ok(Some(scan));
}

/// What:
///  The question the arm is asked at either position over the rows one scan named.
/// Why:
///  Both positions are asked about one clone and one namespace,
///  so one builder keeps a sentence from naming another clone's scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const question = { slot, dataset, holders, ownNamespace, ownMounts, changed };
/// ```
fn the_question(
    found: &TheHoldersItsReadFound,
    changed: WhatTheRemovalChangedBeforeTheRefusal,
) -> TheHoldersAForceAsksAbout<'_> {
    return TheHoldersAForceAsksAbout {
        slot: found.slot.as_str(),
        dataset: found.dataset.as_str(),
        holders: found.holders.as_slice(),
        own_namespace: found.own_namespace.as_deref(),
        own_mounts: found.own_mounts.as_slice(),
        changed,
    };
}

/// What:
///  What the removal had already changed when it asked the arm at one of its two positions,
///  read from the one fact the entry knows and the acts of force it has made.
/// Why:
///  The two positions ask the same question at two moments of one removal,
///  and the answer differs by what happened between them:
///  a person's lock two forces delete stands behind the first position and not behind the second,
///  so a sentence that said nothing was changed after it would be false.
///  A plan an earlier run left is the fact no read of this removal answers,
///  so the entry states it and this builder turns it and the acts into the one state both positions use.
///  Neither position reads whether the clone is mounted:
///  a plan an earlier run left stands both for a removal that stopped after its own unmount and for a
///  cancellation that mounted the clone again,
///  so the state says only what this removal did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = theStateTheArmIsTold(anEarlierRunsPlanStands, acts);
/// ```
pub(crate) fn the_state_the_arm_is_told(
    an_earlier_runs_plan_stands: bool,
    acts: &ForcedActs,
) -> WhatTheRemovalChangedBeforeTheRefusal {
    if !an_earlier_runs_plan_stands && acts.lines.is_empty() {
        return WhatTheRemovalChangedBeforeTheRefusal::NothingYet;
    }
    return WhatTheRemovalChangedBeforeTheRefusal::TheCloneStandsAtItsSlot {
        an_earlier_runs_plan_stands,
    };
}

/// What:
///  Ask the arm for every refusal the read proves,
///  and answer the arm's sentence as the stop the command prints.
/// Why:
///  Both positions make the same refusals over the same rows,
///  and a caller that made them in two shapes could stop a removal with one sentence and end a holder under another.
///
/// # Throws
/// The arm's sentence for a holder this removal may not finish with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forcedArm.theReadAndItsRefusals({ ...question });   // throws
/// ```
fn the_refusals_the_read_makes(
    found: &TheHoldersItsReadFound,
    forced_arm: Option<&dyn TheHoldersAForceEnds>,
    changed: WhatTheRemovalChangedBeforeTheRefusal,
) -> Result<(), RemovalStop> {
    let Some(the_arm) = forced_arm else {
        return Ok(());
    };
    return match the_arm
        .the_read_and_its_refusals_before_the_locks_answer(&the_question(found, changed))
    {
        Ok(()) => Ok(()),
        Err(refusal) => Err(RemovalStop::TheForcedArmMadeNoEnding {
            said: refusal.said,
        }),
    };
}
