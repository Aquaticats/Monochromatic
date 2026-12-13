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
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
/// Import the identity of the clone the handler is asked to take down.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the request's nonce,
/// which the values a forced removal writes carry.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Import the stop that names what force did before it,
/// so no step here drops a person's lock or an ending.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_stops_first_act::the_stop_naming_what_force_did;
/// Import the folder a plan is published in.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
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
/// Import the folder the unmount handler binds,
/// which the wrapper makes before it asks.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
/// Import every way the removal stops,
/// and which step of the plan's write could not be done.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
/// Import the unmount intent,
/// the seam that takes the clone down,
/// and the answer's check.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    UnmountProof,
    verify_the_clone_unmount,
};
/// Import the property list one request is written as.
/// Why:
///  the values a removal names and the intent share one list,
///  so the list is the shape this file hands the seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NvList } from 'monochromatic-zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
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
}

/// What:
///  The clone-local properties this removal's intent is written with,
///  which are none for a removal of no force.
/// Why:
///  A forced removal's caller property and force property travel in the same property list as the intent,
///  so one call lands all three under one nonce and no call lands the intent alone;
///  and the count a person spelled decides which of the two a handler may read off the clone.
///  The arm builds each value and this function joins them in the design's order,
///  the caller's value first and the force word second,
///  before the intent's own pair the writer appends last.
///
/// # Throws
/// The arm's sentence for an identity or a nonce that could not be read,
/// which stops the removal before it writes anything at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const values = theValuesTheUnmountCarries(request, intent.nonce);   // empty when no force was given
/// ```
fn the_values_the_unmount_carries(
    request: &TheUnmountAndThePlan<'_>,
    nonce: &RequestNonce,
) -> Result<NvList, RemovalStop> {
    // What: nothing at all for a removal of no force, which was forced by nothing.
    // Why:  no handler may read a caller property or a force word off a clone no force touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!request.force.isGiven()) return [];
    // ```
    if !request.force.is_given() {
        return Ok(NvList::new());
    }
    // What: the arm that builds those values, or the stop of a removal this build gave none.
    // Why:  a forced removal whose caller cannot be named is a request no handler could prove,
    //  so it stops before anything is written rather than asking for an unmount it cannot prove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = request.values ?? throw theStopOfNoArm();
    // ```
    let Some(arm) = request.values else {
        return Err(RemovalStop::TheIntentValuesCouldNotBeNamed {
            said: String::from(
                "this removal carried a force and this build gave it no arm to name the process that asked, so no caller property and no force property could be written",
            ),
        });
    };
    // What: the caller's value, which a removal of one force and of two writes alike.
    // Why:  the handler proves that process alive before every signal and every unmount,
    //  which is the whole proof a forced request rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let properties = arm.theCallersProperty(nonce.asStr());
    // ```
    let mut properties: NvList = arm.the_callers_property(nonce.as_str()).map_err(|said| {
        return RemovalStop::TheIntentValuesCouldNotBeNamed {
            said,
        };
    })?;
    // What: the force word, which only two forces write, joined after the caller's value.
    // Why:  the word starts the forced act and nothing else, and the design's order puts the caller's value first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.force.isTwice()) properties = [...properties, ...arm.theForceProperty(nonce.asStr())];
    // ```
    if request.force.is_twice() {
        let word: NvList = arm.the_force_property(nonce.as_str()).map_err(|said| {
            return RemovalStop::TheIntentValuesCouldNotBeNamed {
                said,
            };
        })?;
        properties.pairs.extend(word.pairs);
    }
    return Ok(properties);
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
    return the_steps_of_the_unmount(request)
        .map_err(|stop| return the_stop_naming_what_force_did(stop, &request.prepared.forced));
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
    // The handler's unmount turn opens this folder before anything else, so the wrapper makes it before it asks.
    let intent: RemovalIntent = RemovalIntent::fresh()?;
    request
        .staging
        .make_the_folder(clone_guid, request.common_dir, intent.nonce.as_str())?;
    // What: the clone-local values this removal's intent is written with, which a forced removal's arm names.
    // Why:  the intent and the caller's value and the force word travel as one property list,
    //  so no call lands the intent without them and one request carries all three under one nonce.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = theValuesTheUnmountCarries(request, intent.nonce);
    // ```
    let values: NvList = the_values_the_unmount_carries(request, &intent.nonce)?;
    let answer =
        request
            .unmount
            .request_the_unmount(&intent.mount_intent(), &values, clone_guid)?;
    let proof: UnmountProof = verify_the_clone_unmount(
        &answer,
        &ExpectedUnmount {
            clone_guid,
            nonce: intent.nonce.clone(),
        },
        prepared.recorded.clone_dataset.as_str(),
        &ScanFile::live(),
    )?;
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
    prove_the_adds_registration(request.common_dir, &prepared.recorded)
        .map_err(|stop| return stop.after_the_unmount(request.slot))?;
    let facts: PlanFacts = facts_of(
        &prepared.recorded,
        &prepared.proven,
        &proof,
        prepared.registration,
        request.clock,
    )
    .map_err(|stop| return stop.after_the_unmount(request.slot))?;
    let plan: DestructionPlan =
        DestructionPlan::first_write(facts, prepared.proven.own_snapshots.as_slice());
    let folder: PlanFolder = PlanFolder::open_or_create(request.common_dir).map_err(|refusal| {
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
                request.common_dir,
            ),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
            // What: this run unmounted the clone, and no destruction plan stands, because this entry refuses one.
            // Why:  the sentence a person reads names the mount or one force, which is the way on this state allows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // whatThisRunDidToTheClone: 'the-clone-is-unmounted-and-no-plan-stands'
            // ```
            what_this_run_did_to_the_clone:
                WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands,
        };
    })?;
    let plan_path: PathBuf = folder.publish(&plan).map_err(|refusal| {
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: folder.path().join(clone_guid.file_name()),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
            // What: nothing was published at the plan's name, and no earlier plan stands here either.
            // Why:  this run unmounted the clone, so the sentence names the mount or one force.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // whatThisRunDidToTheClone: 'the-clone-is-unmounted-and-no-plan-stands'
            // ```
            what_this_run_did_to_the_clone:
                WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands,
        };
    })?;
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
/// const [plan, planPath] = thePlanAResumedRemovalWrites({ commonDir, slot, staging, unmount, clock, prepared }, plan);
/// ```
pub(super) fn the_plan_a_resumed_removal_writes(
    request: &TheUnmountAndThePlan<'_>,
    plan: DestructionPlan,
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    return the_steps_of_a_resumed_plan(request, plan)
        .map_err(|stop| return the_stop_naming_what_force_did(stop, &request.prepared.forced));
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
/// const [plan, planPath] = theStepsOfAResumedPlan(request, plan);   // throws RemovalStop
/// ```
fn the_steps_of_a_resumed_plan(
    request: &TheUnmountAndThePlan<'_>,
    mut plan: DestructionPlan,
) -> Result<(DestructionPlan, PathBuf), RemovalStop> {
    let prepared: &PreparedRemoval = request.prepared;
    let clone_guid: DatasetGuid = prepared.proven.identities.clone.guid;
    let intent: RemovalIntent = RemovalIntent::fresh()?;
    request
        .staging
        .make_the_folder(clone_guid, request.common_dir, intent.nonce.as_str())?;
    // What: the clone-local values the second intent is written with, under this run's own nonce.
    // Why:  a resumed removal rewrites the plan under its own request, so its values carry that request's nonce and no other's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = theValuesTheUnmountCarries(request, intent.nonce);
    // ```
    let values: NvList = the_values_the_unmount_carries(request, &intent.nonce)?;
    let answer =
        request
            .unmount
            .request_the_unmount(&intent.mount_intent(), &values, clone_guid)?;
    let proof: UnmountProof = verify_the_clone_unmount(
        &answer,
        &ExpectedUnmount {
            clone_guid,
            nonce: intent.nonce.clone(),
        },
        prepared.recorded.clone_dataset.as_str(),
        &ScanFile::live(),
    )?;
    prove_the_adds_registration(request.common_dir, &prepared.recorded)
        .map_err(|stop| return stop.after_the_unmount(request.slot))?;
    plan.facts = facts_of(
        &prepared.recorded,
        &prepared.proven,
        &proof,
        prepared.registration,
        request.clock,
    )
    .map_err(|stop| return stop.after_the_unmount(request.slot))?;
    settle_the_recorded_names(
        &mut plan,
        prepared.proven.inventory.objects.as_slice(),
        WhatBecameOfTheClone::Standing,
    )
    .map_err(|stop| return stop.after_the_unmount(request.slot))?;
    let folder: PlanFolder = PlanFolder::open_or_create(request.common_dir).map_err(|refusal| {
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
                request.common_dir,
            ),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
            // What: this run unmounted the clone, and the plan an earlier run left stands, which this run adopted.
            // Why:  the slot is a pending removal, so the sentence names the cancellation command rather than a mount.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // whatThisRunDidToTheClone: 'the-clone-is-unmounted-and-its-plan-stands'
            // ```
            what_this_run_did_to_the_clone:
                WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands,
        };
    })?;
    let plan_path: PathBuf = folder.publish(&plan).map_err(|refusal| {
        // What: this run unmounted the clone for the second time, and the plan an earlier run left stands, because
        //       nothing was published over it.
        // Why:  the sentence a person reads says what this run did to the clone and the way back a standing plan
        //       allows, which is the same state the folder step of this entry reports (finding L1 of the second-pass
        //       read of 0.6.1-alpha.65).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return RemovalStop.planUnreadable({ whatThePlanCouldNotDo: 'be-published', whatThisRunDidToTheClone: 'the-clone-is-unmounted-and-its-plan-stands' });
        // ```
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: folder.path().join(prepared.recorded.clone_guid.file_name()),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
            what_this_run_did_to_the_clone:
                WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands,
        };
    })?;
    return Ok((plan, plan_path));
}
