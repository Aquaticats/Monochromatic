//! What:
//!  The steps a removal takes after its proof and before its plan stands:
//!  the staging folder the unmount handler binds,
//!  the `unmount` intent and the request that carries it,
//!  the verified answer,
//!  the registration proved again,
//!  the plan this run writes and publishes,
//!  and the same steps over a plan an earlier run left,
//!  which a resumed removal rewrites under its own nonce.
//! Why:
//!  Every step here changes something outside this process,
//!  and every step `removal_entry.rs` keeps decides without writing,
//!  so one file holds each half of the order and the entry's own body names both.
//!  The order is the design's:
//!  the folder is made before the request that needs it,
//!  because the handler opens it first and answers `cancelled` when it is absent
//!  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision"),
//!  the unmount comes before the plan,
//!  and the plan is the last thing this half writes.
//! Gotcha:
//!  A refusal here has already unmounted the clone or already made the staging folder,
//!  so a caller that reports one says what was changed and not only what stopped;
//!  both entries wrap theirs with the acts of force they already made,
//!  and that wrapping stands here rather than at either caller
//!  so a step's stop names a person's deleted lock and the processes the act ended
//!  (the alpha.62 read's L1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [plan, planPath] = unmountAndWriteThePlan({ commonDir, slot, staging, unmount, clock, prepared });
//! const [keptPlan, keptPath] = thePlanAResumedRemovalWrites({ commonDir, slot, staging, unmount, clock, prepared }, keptPlan);
//! ```

/// Import the seam that answers the values the intent travels with,
/// and the two places a release reads this process's identity from.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::is_the_handlers_rollback;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
/// Import the identity of the clone the handler is asked to take down.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the stop that names what force did before it,
/// so no step here drops a person's lock or an ending.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_stops_first_act::{
    a_stop_after_the_unmount_for,
    a_stop_naming_what_force_did_for,
};
/// Import the folder a plan is published in.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::{
    PlanFolder,
    a_plan_folder_or_its_stop,
};
/// Import the plan's own fields and the plan a first write makes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanFacts,
};
/// Import the process facts the plan's header carries.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
/// Import the derivation of the plan's fields from the proof and the add's record.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_facts::facts_of;
/// Import the proof and loss the steps before the first write left.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_types::PreparedRemoval;
/// Import the count a person's words gave,
/// which decides which values the intent is written with.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
/// Import the registration check this half makes a second time,
/// after the unmount.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::prove_the_adds_registration;
/// Import the write that settles the names a kept plan records against what the pool answers now.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::settle_the_recorded_names;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_resumed_unmount_proof::{
    TheCheckedUnmount,
    TheResumedUnmount,
    TheValuesTheUnmountCarries,
    a_published_plan_or_its_stop,
    the_resumed_unmount_proof,
};
/// Import the folder the unmount handler binds,
/// which the wrapper makes before it asks.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::staged_unmount::AStagedUnmount;
/// Import every way the removal stops,
/// and which step of the plan's write could not be done.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
    WhatThisRunDidToTheClone,
};
/// Import the unmount intent,
/// the seam that takes the clone down,
/// and the answer's check.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountProof,
};
/// Import the borrowed path and the owned path buffer a published plan's file is named by.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What the steps after a removal's proof are asked over:
///  the repository's common Git directory,
///  the slot it removes,
///  the folder handler's binding,
///  the unmount request,
///  the clock,
///  and the proof and loss the reads left.
/// Why:
///  The staging folder,
///  the unmount request and the clock's facts are the three things this half drives.
///  The proof beside them is the only value it writes a plan from,
///  so one value keeps a caller from pairing a proof with another clone's request.
///  The entry builds it from the request it was given,
///  which keeps the entry's own shape out of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheUnmountAndThePlan = { commonDir: string; slot: string; staging; unmount; clock; prepared };
/// ```
pub(super) struct TheUnmountAndThePlan<'a> {
    /// The common Git directory of the repository whose clone this is.
    pub(super) common_dir: &'a Path,
    /// The slot this removal's plan is filed under,
    /// which every refusal of the plan's write names.
    pub(super) slot: &'a str,
    /// The folder the handler binds,
    /// which the wrapper makes before it asks.
    pub(super) staging: &'a dyn RemovalStagingFolder,
    /// The request that takes the clone down.
    pub(super) unmount: &'a dyn RemovalUnmount,
    /// The process facts the plan's header carries.
    pub(super) clock: &'a dyn RemovalClock,
    /// The proof,
    /// the loss and the acts of force the steps before this one left.
    pub(super) prepared: &'a PreparedRemoval,
    /// How many forces this command carried,
    /// which decides which values its intent is written with.
    pub(super) force: RemovalForce,
    /// The arm that names those values,
    /// and nothing for a way in that hands none.
    pub(super) values: Option<&'a dyn TheHoldersAForceEnds>,
    /// The check made after a wait for the claim or for a holder at the unmount,
    /// and nothing for a removal that makes no check.
    pub(super) after_a_wait: Option<&'a dyn Fn() -> Result<(), String>>,
}

/// What:
///  One proved unmount,
///  asked again while a holder blocks it and the removal's short while lasts.
///  Each request is filed under a nonce of its own and checked like the first.
/// Why:
///  A passing holder must not cancel the removal (issue 7256).
///  Only the handler's rollback of a busy unmount and its `holder-held` refusal are a holder:
///  every other step that refused answers the same way again.
///  Both entries,
///  the fresh one and the resumed one,
///  ask through this,
///  before the stop reaches the cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) try { return await unmountOnce(); }
/// catch (stop) { if (!isHolder(stop) || !(await wait?.anotherTry(slot, stop.said))) throw stop; }
/// ```
fn the_unmount_proof(
    request: &TheUnmountAndThePlan<'_>,
    clone_guid: DatasetGuid,
) -> Result<UnmountProof, RemovalStop> {
    loop {
        let answered: Result<UnmountProof, RemovalStop> = AStagedUnmount {
            common_dir: request.common_dir,
            clone_guid,
            staging: request.staging,
            unmount: request.unmount,
        }
        .request_with_named_seams(
            TheValuesTheUnmountCarries {
                force: request.force,
                values: request.values,
            },
            TheCheckedUnmount {
                prepared: request.prepared,
                clone_guid,
            },
        );
        if let Err(RemovalStop::UnmountFailed {
            step,
            said,
        }) = &answered
            && (is_the_handlers_rollback(step.as_str()) || step == RefusalWord::HolderHeld.word())
            && let Some(wait) = request.unmount.the_wait_under(request.force)
            && wait.another_try(request.slot, said.as_str())
        {
            if let Some(check) = request.after_a_wait
                && let Err(reason) = check()
            {
                return Err(RemovalStop::WorktreeKept(reason));
            }
            continue;
        }
        return answered;
    }
}

/// What:
///  Take the clone down and write the plan that records what this removal destroys:
///  make the staging folder,
///  ask for the unmount,
///  verify the answer,
///  prove the registration again,
///  make the plan's fields,
///  and publish the plan.
/// Why:
///  A refusal returns before the plan is written,
///  and the plan is written only once the unmount is proved,
///  so a plan never names an unmount that did not happen.
///  The registration is proved a second time here,
///  because the design verifies the clone GUID,
///  the underlay identity and the Git registration again after the unmount,
///  so a registration swapped during the request stops the plan rather than the destroy.
///
/// # Throws
/// The check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [plan, planPath] = unmountAndWriteThePlan(request);
/// ```
pub(super) fn unmount_and_write_the_plan(
    request: &TheUnmountAndThePlan<'_>
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    // What: the steps themselves, so one place names what force did before any of them stopped.
    // Why:  every step here stands after the endings of a two-force removal,
    //  so a stop must carry the line of a person's lock this command deleted and the lines of the processes it ended,
    //  which no later command restores (the alpha.62 read's L1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [plan, planPath] = theStepsOfTheUnmount(request).catch((stop) => theStopNamingWhatForceDid(stop, request.prepared.forced));
    // ```
    return a_stop_naming_what_force_did_for(
        the_steps_of_the_unmount(request),
        &request.prepared.forced,
    );
}

/// What:
///  The steps of one fresh entry's unmount and plan,
///  which stop before anything is written.
/// Why:
///  The wrapping above is the one place that says what force did,
///  so no step here builds that sentence and a control reads one wording.
///
/// # Throws
/// The check that refused,
/// with the object it named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [plan, planPath] = theStepsOfTheUnmount(request);   // throws RemovalStop
/// ```
fn the_steps_of_the_unmount(
    request: &TheUnmountAndThePlan<'_>
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    let prepared: &PreparedRemoval = request.prepared;
    // What: the clone the handler will name, which the pool answered for the name the add's record holds.
    // Why: the handler opens the staging folder and files its receipt from the dataset it verified in the pool, so a
    //  removal that named the record's GUID makes a folder nothing opens over a reused name and waits for an answer
    //  filed under another (issue 6672).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloneGuid = prepared.proven.identities.clone.guid;
    // ```
    let clone_guid: DatasetGuid = prepared.proven.identities.clone.guid;
    let proof: UnmountProof = the_unmount_proof(request, clone_guid)?;
    // The design verifies the clone GUID, the underlay identity and the Git registration again after the unmount, so a
    // registration swapped during the request stops the plan rather than the destroy. The proof is the same identity
    // comparison the entry made before the request, so a registration whose inode and birth time changed refuses here.
    // What: the stops these two checks make, with the clause that says the clone has already left its slot.
    // Why:  the registration proof and the two clock facts stand after the unmount was answered, so a person reads
    //  here that the slot is an empty folder and which command puts the clone back; a stop of the same two kinds
    //  raised before the unmount keeps the words it had, which is why the clause is added at this call and not in
    //  their own sentences (finding L3 of the second-pass read of 0.6.1-alpha.67, of 2026-12-07).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // proveTheAddsRegistration(commonDir, recorded).catch((stop) => stop.afterTheUnmount(slot));
    // ```
    a_stop_after_the_unmount_for(
        prove_the_adds_registration(request.common_dir, &prepared.recorded),
        request.slot,
    )?;
    let facts: PlanFacts = a_stop_after_the_unmount_for(
        facts_of(
            &prepared.recorded,
            &prepared.proven,
            &proof,
            prepared.registration,
            request.clock,
        ),
        request.slot,
    )?;
    let plan: DestructionPlan =
        DestructionPlan::first_write(facts, prepared.proven.own_snapshots.as_slice());
    let folder: PlanFolder = a_plan_folder_or_its_stop(
        PlanFolder::open_or_create(request.common_dir),
        request.slot,
        request.common_dir,
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands,
    )?;
    let plan_path: PathBuf = a_published_plan_or_its_stop(
        folder.publish(&plan),
        request.slot,
        folder.path().join(clone_guid.file_name()),
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands,
    )?;
    return Ok((plan, plan_path));
}

/// What:
///  The plan a resumed removal rewrites and the file it publishes it at:
///  the plan's folder,
///  the staging folder,
///  the second unmount request,
///  its verified answer,
///  the registration proved again,
///  the plan's fields under this run's nonce,
///  the names it records settled against the pool's own answer,
///  and the plan's write.
/// Why:
///  A retry after a cancel presents the plan an earlier run left and rewrites it under its own nonce,
///  and every step of that rewrite stands after the endings the resumed entry made,
///  so a stop at any of them carries the line of a person's lock this command deleted and the lines of the
///  processes it ended (the alpha.62 read's L1).
///  The plan comes in and goes out by value,
///  so a run that stopped before the write leaves no half-written plan for a later run to read.
///
/// # Throws
/// A check that refused,
/// with the object it named and the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [plan, planPath] = thePlanAResumedRemovalWrites({ commonDir, slot, staging, unmount, clock, prepared }, plan, cloneMountedNowhere);
/// ```
pub(super) fn the_plan_a_resumed_removal_writes(
    request: &TheUnmountAndThePlan<'_>,
    plan: DestructionPlan,
    clone_mounted_nowhere: bool,
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    return a_stop_naming_what_force_did_for(
        the_steps_of_a_resumed_plan(request, plan, clone_mounted_nowhere),
        &request.prepared.forced,
    );
}

/// What:
///  The steps of one resumed entry's second unmount and rewrite,
///  which stop before the plan is published.
/// Why:
///  The wrapping above is the one place that says what force did,
///  so no step here builds that sentence and one wording serves both entries.
///
/// # Throws
/// The check that refused,
/// with the object it named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [plan, planPath] = theStepsOfAResumedPlan(request, plan, cloneMountedNowhere);   // throws RemovalStop
/// ```
fn the_steps_of_a_resumed_plan(
    request: &TheUnmountAndThePlan<'_>,
    mut plan: DestructionPlan,
    clone_mounted_nowhere: bool,
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    let prepared: &PreparedRemoval = request.prepared;
    let clone_guid: DatasetGuid = prepared.proven.identities.clone.guid;
    let folder: PlanFolder = a_plan_folder_or_its_stop(
        PlanFolder::open_or_create(request.common_dir),
        request.slot,
        request.common_dir,
        WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
    )?;
    let proof: UnmountProof = the_resumed_unmount_proof(
        &TheResumedUnmount {
            common_dir: request.common_dir,
            slot: request.slot,
            staging: request.staging,
            unmount: request.unmount,
            clock: request.clock,
            force: request.force,
            values: request.values,
            prepared: request.prepared,
            clone_guid,
            folder: &folder,
            clone_mounted_nowhere,
            after_a_wait: request.after_a_wait,
        },
        &mut plan,
    )?;
    a_stop_after_the_unmount_for(
        prove_the_adds_registration(request.common_dir, &prepared.recorded),
        request.slot,
    )?;
    plan.facts = a_stop_after_the_unmount_for(
        facts_of(
            &prepared.recorded,
            &prepared.proven,
            &proof,
            prepared.registration,
            request.clock,
        ),
        request.slot,
    )?;
    a_stop_after_the_unmount_for(
        settle_the_recorded_names(
            &mut plan,
            prepared.proven.inventory.objects.as_slice(),
            WhatBecameOfTheClone::Standing,
        ),
        request.slot,
    )?;
    let plan_path: PathBuf = a_published_plan_or_its_stop(
        folder.publish(&plan),
        request.slot,
        folder.path().join(prepared.recorded.clone_guid.file_name()),
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands,
    )?;
    return Ok((plan, plan_path));
}
