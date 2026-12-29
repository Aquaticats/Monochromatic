//! What:
//!  The properties and answer check every unmount request shares,
//!  and the resumed removal's unmount proof,
//!  which publishes the standing plan under the request's fresh nonce before it asks
//!  only while the clone is already mounted nowhere.
//! Why:
//!  A clone mounted at its slot may be written into again if the command is killed while it waits,
//!  so its plan keeps the earlier nonce until the new unmount request is answered;
//!  a clone already mounted nowhere cannot gain work while the command waits,
//!  so publishing first lets a kill after the request finish by the plain repeat.
//!  A holder that blocks one try makes the next try take its own nonce and publish where that rule allows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const proof = theResumedUnmountProof(request, cloneGuid, folder, plan);
//! ```

use super::plan_publication::PlanFolder;
use super::plan_record::{
    DestructionPlan,
    the_removal_dies_at,
};
use super::removal_clock::RemovalClock;
use super::removal_entry_types::PreparedRemoval;
use super::removal_force::RemovalForce;
use super::removal_staging_folder::RemovalStagingFolder;
use super::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
use super::staged_unmount::{
    AStagedUnmount,
    BuildsTheIntentValues,
    ChecksTheUnmountAnswer,
};
use super::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    UnmountAnswer,
    UnmountProof,
    verify_the_clone_unmount,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::PlanRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::is_the_handlers_rollback;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The clone-local properties one unmount request carries before its intent.
/// Why:
///  A forced removal's caller and force properties travel with the intent under one nonce,
///  and the count a person gave decides which of the two the handler may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheValuesTheUnmountCarries = { force: RemovalForce; values?: TheHoldersAForceEnds };
/// ```
pub(super) struct TheValuesTheUnmountCarries<'a> {
    /// How many forces the command carried.
    pub(super) force: RemovalForce,
    /// The arm that names the forced properties,
    /// or nothing when no force was given.
    pub(super) values: Option<&'a dyn TheHoldersAForceEnds>,
}

impl BuildsTheIntentValues for TheValuesTheUnmountCarries<'_> {
    fn values(
        self,
        nonce: &RequestNonce,
    ) -> Result<NvList, RemovalStop> {
        return the_values_the_unmount_carries(self.force, self.values, nonce);
    }
}

/// What:
///  The check every unmount answer passes before its proof is accepted.
/// Why:
///  Both entries verify the same dataset,
///  operation,
///  nonce and outcome,
///  and the holder scan of a refused receipt is read under the same request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCheckedUnmount = { prepared: PreparedRemoval; cloneGuid: DatasetGuid };
/// ```
pub(super) struct TheCheckedUnmount<'a> {
    /// The proof and loss the steps before the first write left.
    pub(super) prepared: &'a PreparedRemoval,
    /// The clone the request names.
    pub(super) clone_guid: DatasetGuid,
}

impl ChecksTheUnmountAnswer<UnmountProof> for TheCheckedUnmount<'_> {
    fn check(
        self,
        answer: &UnmountAnswer,
        nonce: &RequestNonce,
    ) -> Result<UnmountProof, RemovalStop> {
        return verify_the_clone_unmount(
            answer,
            &ExpectedUnmount {
                clone_guid: self.clone_guid,
                nonce: nonce.clone(),
            },
            self.prepared.recorded.clone_dataset.as_str(),
            &ScanFile::live(),
        );
    }
}

fn the_intent_values_could_not_be_named(said: String) -> RemovalStop {
    return RemovalStop::TheIntentValuesCouldNotBeNamed {
        said,
    };
}

/// What:
///  The stop a plan publication refused,
///  naming the file and what this run did to the clone.
/// Why:
///  Both entries publish the plan at the same place and report a refusal the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const published = aPublishedPlanOrItsStop(result, slot, path, whatThisRunDid);
/// ```
pub(super) fn a_published_plan_or_its_stop<T>(
    result: Result<T, PlanRefusal>,
    slot: &str,
    path: PathBuf,
    what_this_run_did_to_the_clone: WhatThisRunDidToTheClone,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(refusal) => Err(RemovalStop::PlanUnreadable {
            slot: String::from(slot),
            path,
            refusal,
            what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
            what_this_run_did_to_the_clone,
        }),
    };
}

/// What:
///  The clone-local properties a removal's intent is written with,
///  empty for no force.
/// Why:
///  A forced removal's caller property and force property travel with the intent,
///  so one call lands all three under one nonce and the design's order puts the caller's value first.
///
/// # Throws
/// The arm's sentence for an identity or nonce that could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const values = theValuesTheUnmountCarries(force, arm, nonce);
/// ```
fn the_values_the_unmount_carries(
    force: RemovalForce,
    values: Option<&dyn TheHoldersAForceEnds>,
    nonce: &RequestNonce,
) -> Result<NvList, RemovalStop> {
    if !force.is_given() {
        return Ok(NvList::new());
    }
    let Some(arm) = values else {
        return Err(RemovalStop::TheIntentValuesCouldNotBeNamed {
            said: String::from(
                "this removal carried a force and this build gave it no arm to name the process that asked, so no caller property and no force property could be written",
            ),
        });
    };
    let mut properties: NvList = arm
        .the_callers_property(nonce.as_str())
        .map_err(the_intent_values_could_not_be_named)?;
    if force.is_twice() {
        let word: NvList = arm
            .the_force_property(nonce.as_str())
            .map_err(the_intent_values_could_not_be_named)?;
        properties.pairs.extend(word.pairs);
    }
    return Ok(properties);
}

/// What:
///  What a resumed unmount request reads from the removal that makes it.
/// Why:
///  The plan folder,
///  the request's seams,
///  the clock and the proof travel together
///  so a resumed request cannot pair one clone's plan with another clone's folder or identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheResumedUnmount = { commonDir; slot; staging; unmount; clock; force; values; prepared; cloneGuid; folder; cloneMountedNowhere };
/// ```
pub(super) struct TheResumedUnmount<'a> {
    /// The common Git directory of the repository whose clone this is.
    pub(super) common_dir: &'a Path,
    /// The slot this removal's plan is filed under.
    pub(super) slot: &'a str,
    /// The folder the handler binds.
    pub(super) staging: &'a dyn RemovalStagingFolder,
    /// The request that takes the clone down.
    pub(super) unmount: &'a dyn RemovalUnmount,
    /// The process facts the plan's header carries.
    pub(super) clock: &'a dyn RemovalClock,
    /// How many forces this command carried.
    pub(super) force: RemovalForce,
    /// The arm that names the forced properties,
    /// or nothing.
    pub(super) values: Option<&'a dyn TheHoldersAForceEnds>,
    /// The proof and loss the steps before the first write left.
    pub(super) prepared: &'a PreparedRemoval,
    /// The clone the request names.
    pub(super) clone_guid: DatasetGuid,
    /// The plan folder the resumed removal publishes into.
    pub(super) folder: &'a PlanFolder,
    /// Whether this command's mount table proves the clone is mounted nowhere.
    pub(super) clone_mounted_nowhere: bool,
    /// The check made after a wait for the claim or for a holder at the unmount,
    /// and nothing for a removal that makes no check.
    pub(super) after_a_wait: Option<&'a dyn Fn() -> Result<(), String>>,
}

/// What:
///  Ask for a resumed removal's unmount,
///  publishing the standing plan under that request's nonce before it asks only while the clone is mounted nowhere.
/// Why:
///  A clone mounted nowhere cannot gain work while the command waits,
///  so a kill after the request write leaves a plan and request of one nonce that the next repeat finishes;
///  a clone mounted at its slot keeps the earlier plan nonce until the answer is verified,
///  so a kill while the request waits leaves a mismatch the next unforced removal refuses over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) {
///   const intent = freshIntent();
///   plan.facts = factsWith(intent.nonce);
///   if (cloneMountedNowhere) publish(plan);
///   const answer = askUnmount(intent);
///   if (holderBlocked) continue;
///   return verify(answer);
/// }
/// ```
pub(super) fn the_resumed_unmount_proof(
    request: &TheResumedUnmount<'_>,
    plan: &mut DestructionPlan,
) -> Result<UnmountProof, RemovalStop> {
    loop {
        let intent: RemovalIntent = RemovalIntent::fresh()?;
        plan.facts.run = request.clock.run()?;
        plan.facts.owner = request.clock.owner()?;
        plan.facts.started = request.clock.started();
        plan.facts.unmount_nonce = intent.nonce.clone();
        plan.facts.unmount_mount_id = None;
        // What: whether the plan is published before the request, which only a clone mounted nowhere allows.
        // Why:  a kill while a mounted clone waits leaves the old plan nonce beside the new request, so the next
        //  unforced removal refuses rather than destroying work written after the kill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (request.cloneMountedNowhere) { publish(plan); theRemovalDiesAt('after-resumed-plan-published'); }
        // ```
        if request.clone_mounted_nowhere {
            let _published: PathBuf = a_published_plan_or_its_stop(
                request.folder.publish(plan),
                request.slot,
                request.folder.path().join(request.clone_guid.file_name()),
                WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
            )?;
            the_removal_dies_at("after-resumed-plan-published");
        }
        let answered: Result<UnmountProof, RemovalStop> = AStagedUnmount {
            common_dir: request.common_dir,
            clone_guid: request.clone_guid,
            staging: request.staging,
            unmount: request.unmount,
        }
        .request_the_intent_with_named_seams(
            &intent,
            TheValuesTheUnmountCarries {
                force: request.force,
                values: request.values,
            },
            TheCheckedUnmount {
                prepared: request.prepared,
                clone_guid: request.clone_guid,
            },
        );
        match answered {
            Ok(proof) => {
                the_removal_dies_at("after-resumed-unmount-answered");
                return Ok(proof);
            }
            Err(stop) => {
                if let RemovalStop::UnmountFailed {
                    step,
                    said,
                } = &stop
                    && (is_the_handlers_rollback(step.as_str())
                        || step == RefusalWord::HolderHeld.word())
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
                return Err(stop);
            }
        }
    }
}
