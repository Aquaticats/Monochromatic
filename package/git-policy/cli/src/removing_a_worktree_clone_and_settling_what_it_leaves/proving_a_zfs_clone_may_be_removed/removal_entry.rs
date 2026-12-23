//! What:
//!  One removal's entry,
//!  in the one order its proof,
//!  intent,
//!  unmount and plan take:
//!  read the add's record,
//!  read what stands on the registration's lock,
//!  prove the lineage,
//!  apply the bookmark rule,
//!  make the refusals the account's own reads can make,
//!  record the `unmount` intent,
//!  verify the answer,
//!  and write the destruction plan before printing the names to be lost.
//! Why:
//!  The design orders these steps and gives each of them its moment:
//!  the first write sits after the unmount and the proof,
//!  because a plan written earlier would name an unmount that never happened,
//!  and the refusal before the first delete is what keeps every snapshot and bookmark when anything is unproved
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  section 3's list and "The removal intent";
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//! "Removal and recovery",
//! step 2).
//!  Nothing here deletes:
//!  the snapshot batch and the head destroy are step 16's,
//!  and this entry stops at the plan and the list of names.
//!  A removal that finds a plan already standing for its clone stops and names it,
//!  because adopting a kept plan,
//!  re-proving it and carrying its loss forward is `removal_resume::adopt_the_removal`'s own path.
//!  A two-force removal ask its forced arm at two positions here,
//!  and the order of the two is the round's own subject:
//!  the read of this account's holders and every refusal it makes come first,
//!  before the lock below is answered,
//!  so a refusal at that read leaves a person's lock where they wrote it,
//!  and the endings in place come after every refusal the steps below can make
//!  and before the unmount,
//!  because a shell standing in the clone keeps that unmount refused
//!  (`the_holder_refusals_before_the_unmount.rs`,
//!  and the project's answers of 2026-11-30 and the session's placements of them in
//!  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)",
//!  and "Points of the unmount question's draft taken by the session,
//!  with the owner's veto open").
//!  The act after the plan ends the holders a holder that appeared in between leaves.
//!  A lock on the registration whose words are not this add's refuses here too,
//!  before the unmount and the plan this entry writes:
//!  the Git settle reads `locked` after the unmount,
//!  the plan and every destroy,
//!  so a person's lock met only there would be met too late
//!  (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`,
//!  "How doctor and removal tell the states apart").
//!  Force changes three of those steps and nothing else:
//!  two forces delete a person's lock file and then run the removal,
//!  two forces replace a proof that cannot prove the clone with the live identities,
//!  and the bookmark rule refuses at a bookmark nothing explains until two forces pass it,
//!  so the destroy is what the owner answered on 2026-11-28 it is
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
//!  The first write,
//!  the intent and the unmount are what the removal a person's `git worktree remove` runs:
//!  `removal_command_path::complete_the_bound_clones_removal` hands this entry the live reads,
//!  the live unmount request,
//!  the live clock and the force count.
//!  The three process facts the plan records are `removal_clock.rs`,
//!  and the steps that change something outside this process,
//!  the unmount and the plan's write,
//!  are `removal_entry_unmount_and_plan.rs`,
//!  which this entry asks once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entered = enterTheRemoval({ entry, reads, unmount, clock, force, forcedBefore });
//! console.log(entered.lost.text());
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use super::a_stops_first_act::a_stop_naming_what_force_did_for;
use super::plan_publication::a_standing_plan_or_its_read_stop;
use super::plan_record::the_snapshot_name;
use super::removal_inventory::the_full_name_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::bookmark_rule::{
    explanations_of,
    refuse_the_unexplained_bookmarks,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::lineage_proof::{
    ProvenRemoval,
    prove_the_lineage,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::loss_names::NamesToBeLost;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::{
    CompareCloneCleanup,
    NoCompareCloneCleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_facts::{
    TheProofsForce,
    history_of,
    refuse_a_plan_of_another_clone,
    the_proof_with_force,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_types::{
    PreparedRemoval,
    WhatTheEntryDoesWithAPlan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_unmount_and_plan::{
    TheUnmountAndThePlan,
    unmount_and_write_the_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    prove_the_adds_registration,
    read_the_origin_inventory,
    read_the_recorded_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_refusals_before_the_unmount::{
    TheHoldersABriefReadSees,
    end_the_holders_the_read_passed,
    the_holders_a_read_sees_before_the_locks_answer,
    the_state_the_arm_is_told,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::removal_history::RemovalHistory;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The removal's own context:
///  the repository's common Git directory and the slot it removes.
/// Why:
///  Every record the entry reads is found from the common directory,
///  and the slot's name is the key of the add's binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { commonDir: string; slot: string };
/// ```
pub struct RemovalEntry<'a> {
    /// The common Git directory of the repository whose clone this is.
    pub common_dir: &'a Path,
    /// The slot the removal is about.
    pub slot: &'a str,
}

/// What:
///  Everything one entry of a removal reads and drives.
/// Why:
///  The order's first two steps ask six things of their caller:
///  the slot,
///  the pool,
///  the unmount request,
///  the clock,
///  the force count,
///  and the acts the resume already made because of a force.
///  A control answers everyone of them,
///  so no control opens this machine's device or unmounts anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnteringTheRemoval = { entry, reads, unmount, clock, force, forcedBefore };
/// ```
pub struct EnteringTheRemoval<'a> {
    /// The repository and slot this removal is about.
    pub entry: &'a RemovalEntry<'a>,
    /// The pool reads the proof makes.
    pub reads: &'a dyn RemovalPoolReads,
    /// The request that takes the clone down.
    pub unmount: &'a dyn RemovalUnmount,
    /// The folder that request's handler binds,
    /// which the wrapper makes before it asks.
    pub staging: &'a dyn RemovalStagingFolder,
    /// The process facts the plan's header carries.
    pub clock: &'a dyn RemovalClock,
    /// How many forces this command carried.
    pub force: RemovalForce,
    /// What the resume did because of a force before this entry ran,
    /// which is the plan file a forced run went past.
    pub forced_before: ForcedActs,
    /// The removal's own fresh all-namespace scan,
    /// and nothing for a way in of one force or none,
    /// whose holders are met after the plan instead.
    pub(crate) holders: Option<&'a dyn FreshHolderScan>,
    /// The arm a removal meets the holders of a force through,
    /// and the one that names the caller property and the force property its intent travels with,
    /// and nothing for a way in that hands none.
    pub(crate) forced_arm: Option<&'a dyn TheHoldersAForceEnds>,
    /// The cleanup of the comparison clone an interrupted proof left behind,
    /// called after the read-only proof and before the first unmount or destroy.
    pub(crate) compare_clone_cleanup: &'a dyn CompareCloneCleanup,
}

/// What:
///  What one entered removal holds:
///  the plan it wrote,
///  the file it published at,
///  the names it printed as lost,
///  and the pool its requests name.
/// Why:
///  The step after this one reads the plan's tuples and submits them,
///  and the person reads the list,
///  so both leave this call with their own value.
///  The pool comes with them because the plan records dataset names and no pool,
///  and a snapshot request names one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entered = { pool; plan; planPath; lost; forced };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnteredRemoval {
    /// The pool the plan's datasets stand in,
    /// as the add's record named it.
    pub pool: String,
    /// The plan this removal wrote.
    pub plan: DestructionPlan,
    /// The file the plan was published at.
    pub plan_path: PathBuf,
    /// The names this removal printed as lost.
    pub lost: NamesToBeLost,
    /// What this run did only because of a force.
    pub forced: ForcedActs,
}

/// What:
///  Enter one removal:
///  prove,
///  refuse or go on,
///  request the unmount,
///  verify it,
///  write the plan,
///  and print the loss.
/// Why:
///  Every refusal returns before the plan is written and before anything is deleted,
///  and the order is the design's own.
///  The folder the handler binds is made before the request that needs it,
///  because the handler opens it first and answers `cancelled` when it is absent
///  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
///  "Decision").
///  A plan that already stands is named and left,
///  because the removal that wrote it continues from it.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = enterTheRemoval(entry, reads, unmount, clock, staging);
/// ```
fn the_prepared_of(pair: (PreparedRemoval, Option<DestructionPlan>)) -> PreparedRemoval {
    return pair.0;
}

pub fn enter_the_removal(
    entry: &RemovalEntry<'_>,
    reads: &dyn RemovalPoolReads,
    unmount: &dyn RemovalUnmount,
    clock: &dyn RemovalClock,
    staging: &dyn RemovalStagingFolder,
) -> Result<EnteredRemoval, RemovalStop> {
    return enter_the_removal_with_force(&EnteringTheRemoval {
        entry,
        reads,
        unmount,
        clock,
        staging,
        force: RemovalForce::none(),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: None,
        compare_clone_cleanup: &NoCompareCloneCleanup,
    });
}

/// What:
///  The same entry over the force a person's command carried,
///  and the acts its resume already made because of one.
/// Why:
///  Two forces delete a person's lock and pass a clone the wrapper cannot prove,
///  so the entry has to know the count and the acts before it began,
///  and a control hands both in.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = enterTheRemovalWithForce({ entry, reads, unmount, clock, force, forcedBefore });
/// ```
pub fn enter_the_removal_with_force(
    request: &EnteringTheRemoval<'_>
) -> Result<EnteredRemoval, RemovalStop> {
    return enter_the_removal_over(request, WhatTheEntryDoesWithAPlan::RefusesOneThatStands);
}

/// What:
///  The entry a forced start takes when the destruction plan it was sent past cannot be read.
/// Why:
///  The owner answered on 2026-11-28 that one force goes past such a plan:
///  "it proves the clone by the record's GUID against the pool,
///  destroys the clone and its snapshots from the pool's own list,
///  deletes the unreadable plan file"
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
///  So this way in neither reads the file nor refuses one that stands:
///  the plan this run writes takes the unreadable file's name,
///  and the acts the start carried name it for the records' end.
///
/// # Throws
/// Every check the other way in makes,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = enterTheRemovalPastAPlan({ entry, reads, unmount, clock, force, forcedBefore });
/// ```
pub(crate) fn enter_the_removal_past_a_plan(
    request: &EnteringTheRemoval<'_>
) -> Result<EnteredRemoval, RemovalStop> {
    return enter_the_removal_over(request, WhatTheEntryDoesWithAPlan::ReadsNoPlan);
}

/// What:
///  One entry over what it may do with a plan that stands:
///  the reads,
///  the unmount,
///  the verified answer,
///  and the plan this run writes.
/// Why:
///  The three ways into the order share every step but the plan's own read,
///  so one body keeps the refusals in one order and the ways in name only the step they differ in.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = enterTheRemovalOver(request, whatTheEntryDoesWithAPlan);
/// ```
fn enter_the_removal_over(
    request: &EnteringTheRemoval<'_>,
    what_the_plan_does: WhatTheEntryDoesWithAPlan,
) -> Result<EnteredRemoval, RemovalStop> {
    // What: the first of the order's two positions: the read of this account's holders and every refusal it makes, which
    //       stands before the removal answers a person's lock.
    // Why:  a refusal here is the state a person can walk away from: this removal has unmounted nothing at the slot and
    //  read no mount there, the person's lock stands where they wrote it, no plan is written and no process is ended.
    //  The clone's own record is read for it
    //  because the scan is made for the clone that record names, and the preparation below reads the same record again
    //  with the proofs it makes over it. A plan file that stands and this way in could not read is the one fact the state
    //  says, because such an entry rewrites that file later and this removal did not write the one that stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordedForTheRead = readTheRecordedBinding(commonDir, slot);
    // const found = theHoldersAReadSeesBeforeTheLocksAnswer({ slot, clone: recordedForTheRead, holders, forcedArm, force, changed: theStateTheArmIsTold(readsNoPlan, forcedBefore) });
    // ```
    let an_earlier_runs_plan_stands: bool =
        what_the_plan_does == WhatTheEntryDoesWithAPlan::ReadsNoPlan;
    let recorded: RecordedBinding =
        read_the_recorded_binding(request.entry.common_dir, request.entry.slot)?;
    let found = a_stop_naming_what_force_did_for(
        the_holders_a_read_sees_before_the_locks_answer(&TheHoldersABriefReadSees {
            slot: request.entry.slot,
            clone: &recorded,
            holders: request.holders,
            forced_arm: request.forced_arm,
            force: request.force,
            changed: the_state_the_arm_is_told(an_earlier_runs_plan_stands, &request.forced_before),
        }),
        &request.forced_before,
    )?;
    let mut prepared = prepare_the_removal_over_a_plan(
        &ThePreparedInputs {
            entry: request.entry,
            reads: request.reads,
            force: request.force,
            forced_before: request.forced_before.clone(),
        },
        what_the_plan_does,
    )
    .map(the_prepared_of)?;
    // What: clear the comparison clone after the read-only proof and before the first unmount or destroy,
    //       while every record still stands.
    // Why:  the comparison clone hangs on the same origin snapshot this removal destroys, so a removal that
    //  cannot clear it stops with nothing changed and with the records that find it still present,
    //  and a completed removal leaves no comparison clone behind for a later command to find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cleared = request.compareCloneCleanup.cleanUp(entry.commonDir, entry.slot);
    // if (cleared.err) throw theStopNamingWhatForceDid(stop('comparison clone not cleared', cleared.err), prepared.forced);
    // ```
    let cleared: Result<(), RemovalStop> = request
        .compare_clone_cleanup
        .clean_up(request.entry.common_dir, request.entry.slot)
        .map_err(|reason| RemovalStop::CompareCloneNotCleared {
            slot: String::from(request.entry.slot),
            reason,
        });
    if let Err(stop) = a_stop_naming_what_force_did_for(cleared, &prepared.forced) {
        return Err(stop);
    }
    // What: the second of the order's two positions: the endings in place of the holders that read passed, after every
    //       refusal this removal can make from a read and before the unmount.
    // Why:  the rows are the first position's own scan and every holder is weighed again from its own record, so nothing
    //  this removal may not end is ended; a refusal here carries the acts of force the preparation already made, because
    //  a person's lock may already be gone by this point, and the state says so rather than claiming nothing was changed.
    //  The lines of the endings join the acts of force, which are what the removal's report prints, so a person reads one
    //  line for each process this command ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = endTheHoldersTheReadPassed(found, forcedArm, theStateTheArmIsTold(readsNoPlan, prepared.forced));
    // prepared.forced.lines.push(...made.lines);
    // ```
    let made = a_stop_naming_what_force_did_for(
        end_the_holders_the_read_passed(
            found.as_ref(),
            request.forced_arm,
            the_state_the_arm_is_told(an_earlier_runs_plan_stands, &prepared.forced),
        ),
        &prepared.forced,
    )?;
    prepared.forced.lines.extend(made.lines);
    // What: the plan this removal writes and the file it was published at, which the steps after the proof make.
    // Why: the unmount and the plan's write change things outside this process and every step above decides without
    //  writing, so one file holds each half of the order and this body names both.
    //  Every step in that file stands after the endings, so the step itself wraps its stop with what force did before
    //  it: the line of a person's lock this command deleted and the lines of the processes it ended are the parts no
    //  later command restores, and the sentence of an unfinished unmount would otherwise send a person to find what
    //  holds the clone, which may be a process this same command ended (the alpha.62 read's L1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [plan, planPath] = unmountAndWriteThePlan({ commonDir, slot, staging, unmount, clock, prepared })
    //   .catch((stop) => theStopNamingWhatForceDid(stop, prepared.forced));
    // ```
    let (plan, plan_path): (DestructionPlan, PathBuf) =
        unmount_and_write_the_plan(&TheUnmountAndThePlan {
            common_dir: request.entry.common_dir,
            slot: request.entry.slot,
            staging: request.staging,
            unmount: request.unmount,
            clock: request.clock,
            prepared: &prepared,
            force: request.force,
            values: request.forced_arm,
        })?;
    return Ok(EnteredRemoval {
        pool: prepared.recorded.pool,
        plan,
        plan_path,
        lost: prepared.lost,
        forced: prepared.forced,
    });
}

/// What:
///  Every step of one removal's order that changes nothing:
///  the add's record,
///  the lock standing on its registration,
///  the registration's own identity,
///  the origin-side inventory,
///  a plan that already stands,
///  the lineage proof,
///  the bookmark rule,
///  and the names a removal would lose.
/// Why:
///  The read-only reading and the writing entry take these steps in one order,
///  so a refusal cannot name one check here and another there,
///  and everything a removal decides before the plan it writes is decided in one place.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = prepareTheRemoval(entry, reads);
/// ```
pub(super) fn prepare_the_removal(
    entry: &RemovalEntry<'_>,
    reads: &dyn RemovalPoolReads,
) -> Result<PreparedRemoval, RemovalStop> {
    let (prepared, _standing): (PreparedRemoval, Option<DestructionPlan>) =
        prepare_the_removal_over_a_plan(
            &ThePreparedInputs {
                entry,
                reads,
                force: RemovalForce::none(),
                forced_before: ForcedActs::nothing(),
            },
            WhatTheEntryDoesWithAPlan::RefusesOneThatStands,
        )?;
    return Ok(prepared);
}

/// What:
///  What the steps before a removal's first write are made over.
/// Why:
///  The add's record,
///  the pool,
///  the force count and the acts a force already made are read by every one of them,
///  and one value keeps a caller from pairing a scripted pool with a live force.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePreparedInputs = { entry, reads, force, forcedBefore };
/// ```
pub(super) struct ThePreparedInputs<'a> {
    /// The repository and slot this removal is about.
    pub(super) entry: &'a RemovalEntry<'a>,
    /// The pool reads the proof makes.
    pub(super) reads: &'a dyn RemovalPoolReads,
    /// How many forces this command carried.
    pub(super) force: RemovalForce,
    /// What the resume did because of a force before this entry ran.
    pub(super) forced_before: ForcedActs,
}

/// What:
///  Every step of one removal's order that changes nothing,
///  with the plan that already stands for this clone,
///  which a resumed removal adopts and a fresh entry refuses.
/// Why:
///  The fresh entry refuses a standing plan and a resumed removal adopts one,
///  and both take the same reads in the same order,
///  so the refusal cannot name one check here and another there.
///  A forced start past a plan it could not read reads none at all,
///  and such a run refuses nothing on a file it never read.
///  Force joins these steps in two places:
///  a lock two forces delete,
///  whose line the report prints,
///  and a proof that cannot prove the clone,
///  which two forces replace with the pool's own answer and one force or none refuses.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [prepared, standing] = prepareTheRemovalOverAPlan(request, whatTheEntryDoesWithAPlan);
/// ```
pub(super) fn prepare_the_removal_over_a_plan(
    request: &ThePreparedInputs<'_>,
    what_the_plan_does: WhatTheEntryDoesWithAPlan,
) -> Result<(PreparedRemoval, Option<DestructionPlan>), RemovalStop> {
    let entry: &RemovalEntry<'_> = request.entry;
    let recorded: RecordedBinding = read_the_recorded_binding(entry.common_dir, entry.slot)?;
    let mut forced: ForcedActs = request.forced_before.clone();
    // What: the person's lock is read here, and a lock two forces pass is deleted here, before the unmount and before
    //       any plan is written or destroyed.
    // Why:  the acts of force travel out of the stop this preparation takes, so a stop after the unlink names the lock
    //       the person lost and a stop before it names nothing (the alpha.56 read's L2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLocksAnswer(commonDir, slot, force); if (line) forced.lines.push(line);
    // return thePreparationAfterTheLocksAnswer(request, whatThePlanDoes, recorded, forced).catch(theStopNamingWhatForceDid);
    // ```
    if let Some(line) = super::the_lock_a_removal_refuses::the_locks_answer(
        entry.common_dir,
        entry.slot,
        request.force,
    )? {
        forced.lines.push(line);
    }
    return a_stop_naming_what_force_did_for(
        the_preparation_after_the_locks_answer(request, what_the_plan_does, &recorded, &mut forced),
        &forced,
    );
}

/// What:
///  Every step of one removal's order that changes nothing but its acts of force,
///  after the person's lock was answered.
/// Why:
///  A stop of any of these leaves the removal with the acts it already made,
///  and the caller is the one place that says so,
///  so no step here builds the sentence about what force did.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [prepared, standing] = thePreparationAfterTheLocksAnswer(request, whatThePlanDoes, recorded, forced);
/// ```
fn the_preparation_after_the_locks_answer(
    request: &ThePreparedInputs<'_>,
    what_the_plan_does: WhatTheEntryDoesWithAPlan,
    recorded: &RecordedBinding,
    forced: &mut ForcedActs,
) -> Result<(PreparedRemoval, Option<DestructionPlan>), RemovalStop> {
    let entry: &RemovalEntry<'_> = request.entry;
    let registration: ObjectId = prove_the_adds_registration(entry.common_dir, recorded)?;
    let origin_inventory = read_the_origin_inventory(entry.common_dir, recorded)?;
    // What: the plan that stands, and nothing when this way in reads no plan.
    // Why: a forced start was sent past a file its own reader refuses, so reading it again here is the stop that
    //  promise says it does not make (issue 6671).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = whatThePlanDoes === 'reads-no-plan' ? undefined : readAnExistingPlan(commonDir, cloneGuid);
    // ```
    let standing: Option<DestructionPlan> = match what_the_plan_does {
        WhatTheEntryDoesWithAPlan::ReadsNoPlan => None,
        WhatTheEntryDoesWithAPlan::RefusesOneThatStands
        | WhatTheEntryDoesWithAPlan::AdoptsOneThatStands => a_standing_plan_or_its_read_stop(
            read_an_existing_plan(entry.common_dir, recorded.clone_guid),
            entry.slot,
            entry.common_dir,
            recorded.clone_guid,
        )?,
    };
    let history: RemovalHistory = history_of(standing.as_ref());
    if let Some(plan) = &standing {
        // The plan's own identities must be this clone's before its tuples explain a bookmark.
        refuse_a_plan_of_another_clone(plan, recorded)?;
        if what_the_plan_does == WhatTheEntryDoesWithAPlan::RefusesOneThatStands {
            let path: PathBuf =
                plans_folder(entry.common_dir).join(recorded.clone_guid.file_name());
            return Err(RemovalStop::APlanStands {
                slot: String::from(entry.slot),
                path,
            });
        }
    }
    let proven: ProvenRemoval =
        match prove_the_lineage(request.reads, recorded, &origin_inventory, &history) {
            Ok(proven) => proven,
            Err(stop) => the_proof_with_force(
                &TheProofsForce {
                    slot: entry.slot,
                    reads: request.reads,
                    force: request.force,
                    origin_inventory: &origin_inventory,
                    recorded,
                    stop,
                },
                forced,
            )?,
        };
    let explanations = explanations_of(&proven.inventory, standing.as_ref());
    let refused = refuse_the_unexplained_bookmarks(
        &explanations,
        proven.inventory.bookmarks().as_slice(),
        &origin_inventory,
    );
    // Two forces pass what another person put there, and a bookmark nothing explains is that person's: one force
    //  refuses at it and the sentence names the two that pass. A removal that goes on names every bookmark that went
    //  with the head in its report (`loss_names`, `removal_report`).
    if !refused.is_empty() && !request.force.passes_a_bookmark_nothing_explains() {
        return Err(RemovalStop::BookmarksRefused {
            clone: recorded.clone_dataset.clone(),
            refused,
        });
    }
    let lost: NamesToBeLost = NamesToBeLost {
        slot: String::from(entry.slot),
        dataset: recorded.clone_dataset.clone(),
        snapshots: proven.own_snapshots.iter().map(the_snapshot_name).collect(),
        bookmarks: proven
            .inventory
            .bookmarks()
            .iter()
            .map(the_full_name_of)
            .collect(),
    };
    return Ok((
        PreparedRemoval {
            recorded: recorded.clone(),
            registration,
            proven,
            lost,
            forced: forced.clone(),
        },
        standing,
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_entry_tests.rs"]
mod tests;
