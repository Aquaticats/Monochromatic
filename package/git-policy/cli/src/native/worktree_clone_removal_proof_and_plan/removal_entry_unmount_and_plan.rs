//! What:
//!  The steps a removal takes after its proof and before its plan stands:
//!  the staging folder the unmount handler binds,
//!  the `unmount` intent and the request that carries it,
//!  the verified answer,
//!  the registration proved again,
//!  and the plan this run writes and publishes.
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
//!  so a caller that reports one says what was changed and not only what stopped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [plan, planPath] = unmountAndWriteThePlan({ commonDir, slot, staging, unmount, clock, prepared });
//! ```

/// Import the identity of the clone the handler is asked to take down.
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
/// Import the folder a plan is published in.
use crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder;
/// Import the plan's own fields and the plan a first write makes.
use crate::worktree_clone_removal_proof_and_plan::plan_record::{
    DestructionPlan,
    PlanFacts,
};
/// Import the process facts the plan's header carries.
use crate::worktree_clone_removal_proof_and_plan::removal_clock::RemovalClock;
/// Import the derivation of the plan's fields from the proof and the add's record.
use crate::worktree_clone_removal_proof_and_plan::removal_entry_facts::facts_of;
/// Import the proof and loss the steps before the first write left.
use crate::worktree_clone_removal_proof_and_plan::removal_entry_types::PreparedRemoval;
/// Import the registration check this half makes a second time,
/// after the unmount.
use crate::worktree_clone_removal_proof_and_plan::removal_identities::prove_the_adds_registration;
/// Import the folder the unmount handler binds,
/// which the wrapper makes before it asks.
use crate::worktree_clone_removal_proof_and_plan::removal_staging_folder::RemovalStagingFolder;
/// Import every way the removal stops,
/// and which step of the plan's write could not be done.
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
};
/// Import the unmount intent,
/// the seam that takes the clone down,
/// and the answer's check.
use crate::worktree_clone_removal_proof_and_plan::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    UnmountProof,
    verify_the_answer,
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
    request.staging.make_the_folder(clone_guid)?;
    let intent: RemovalIntent = RemovalIntent::fresh()?;
    let answer = request
        .unmount
        .request_the_unmount(&intent.mount_intent(), clone_guid)?;
    let proof: UnmountProof = verify_the_answer(
        &answer,
        &ExpectedUnmount {
            clone_guid,
            nonce: intent.nonce.clone(),
        },
    )?;
    // The design verifies the clone GUID, the underlay identity and the Git registration again after the unmount, so a
    // registration swapped during the request stops the plan rather than the destroy. The proof is the same identity
    // comparison the entry made before the request, so a registration whose inode and birth time changed refuses here.
    prove_the_adds_registration(request.common_dir, &prepared.recorded)?;
    let facts: PlanFacts = facts_of(
        &prepared.recorded,
        &prepared.proven,
        &proof,
        prepared.registration,
        request.clock,
    )?;
    let plan: DestructionPlan =
        DestructionPlan::first_write(facts, prepared.proven.own_snapshots.as_slice());
    let folder: PlanFolder = PlanFolder::open_or_create(request.common_dir).map_err(|refusal| {
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: crate::worktree_clone_binding_record::registration_home::plans_folder(
                request.common_dir,
            ),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
        };
    })?;
    let plan_path: PathBuf = folder.publish(&plan).map_err(|refusal| {
        return RemovalStop::PlanUnreadable {
            slot: String::from(request.slot),
            path: folder.path().join(clone_guid.file_name()),
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
        };
    })?;
    return Ok((plan, plan_path));
}
