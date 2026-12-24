//! What:
//!  Unmounting a comparison clone through the handler,
//!  with its destruction plan written before the request and removed once the handler answers.
//! Why:
//!  The handler answers an unmount request only when a staging claim or a destruction
//!  plan with the same nonce stands for it.
//!  A kill after the request is written leaves the plan so the handler may still answer,
//!  and a kill before the answer leaves the plan for the next command to find and finish.
//!  Once the handler answers,
//!  the plan is no longer needed and the next cleanup removes any that a kill left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = unmountTheCompareClone({ plan, ... }, staging, unmount, seams);
//! ```

use super::add_proof_compare_clone_plan::{
    CompareClonePlanSource,
    publish_the_compare_clone_plan,
};
use super::add_proof_compare_clone_seams::{
    CompareCloneSeam,
    TheCompareCloneRun,
};
use super::add_proof_unmount::AddedCloneUnmount;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::staged_unmount::{
    AStagedUnmount,
    BuildsTheIntentValues,
    ChecksTheUnmountAnswer,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    RemovalIntent,
    RemovalUnmount,
    RunsOnceTheIntentStands,
    UnmountAnswer,
    verify_the_answer,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::path::Path;

/// What:
///  Everything one comparison clone's unmount request names.
/// Why:
///  The staging claim,
///  the plan and the unmount intent share the clone's GUID,
///  the dataset name and the recovery slot path,
///  so one value carries them and no request can pair one clone's claim with another's plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCompareCloneUnmount = { plan; commonDir; destination; cloneDataset; cloneGuid };
/// ```
pub(super) struct TheCompareCloneUnmount<'a> {
    /// The plan the clone carries before its request.
    pub(super) plan: &'a CompareClonePlanSource<'a>,
    /// The repository's common Git directory.
    pub(super) common_dir: &'a Path,
    /// The private recovery slot path where the clone is mounted.
    pub(super) destination: &'a Path,
    /// The clone dataset's full name.
    pub(super) clone_dataset: &'a str,
    /// The live clone's GUID.
    pub(super) clone_guid: DatasetGuid,
}

/// What:
///  The values a comparison clone's unmount request carries,
///  which are none after the plan is written under its nonce.
/// Why:
///  The plan must be published after the nonce is known and before the handler sees the request,
///  and the request itself carries no caller property.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const values = { values: (nonce) => { publishPlan(plan, nonce); return []; } };
/// ```
struct TheCompareCloneIntentValues<'a> {
    plan: &'a CompareClonePlanSource<'a>,
    seams: &'a dyn TheCompareCloneRun,
}

impl BuildsTheIntentValues for TheCompareCloneIntentValues<'_> {
    fn values(
        self,
        nonce: &RequestNonce,
    ) -> Result<NvList, RemovalStop> {
        if let Err(reason) = self.seams.stop_at(CompareCloneSeam::StagingClaimStands) {
            return Err(RemovalStop::TheIntentValuesCouldNotBeNamed {
                said: reason,
            });
        }
        match publish_the_compare_clone_plan(self.plan, nonce) {
            Ok(_written) => {}
            Err(reason) => {
                return Err(RemovalStop::TheIntentValuesCouldNotBeNamed {
                    said: reason,
                });
            }
        }
        if let Err(reason) = self.seams.stop_at(CompareCloneSeam::PlanStands) {
            return Err(RemovalStop::TheIntentValuesCouldNotBeNamed {
                said: reason,
            });
        }
        return Ok(NvList::new());
    }
}

/// What:
///  The answer check one comparison clone's unmount request makes.
/// Why:
///  The handler's answer must name this clone and this nonce,
///  and the mount table must prove the slot gone before anything is destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckAnswer { check(answer, nonce) { verify(answer, cloneGuid, nonce); assertNotMounted(destination, cloneDataset); return 'unmounted'; } }
/// ```
struct TheCompareCloneAnswerCheck<'a> {
    clone_guid: DatasetGuid,
    destination: &'a Path,
    clone_dataset: &'a str,
}

impl ChecksTheUnmountAnswer<AddedCloneUnmount> for TheCompareCloneAnswerCheck<'_> {
    fn check(
        self,
        answer: &UnmountAnswer,
        nonce: &RequestNonce,
    ) -> Result<AddedCloneUnmount, RemovalStop> {
        match verify_the_answer(
            answer,
            &ExpectedUnmount {
                clone_guid: self.clone_guid,
                nonce: nonce.clone(),
            },
        ) {
            Ok(_proof) => {}
            Err(stop) if is_the_handler_naming_another_mount(&stop) => {
                return Ok(AddedCloneUnmount::HeldByAnotherNamespace);
            }
            Err(stop) => return Err(stop),
        }
        let mounted: bool = match the_mount_at(self.destination, self.clone_dataset) {
            Ok(found) => found.is_some(),
            Err(said) => {
                return Err(RemovalStop::UnmountFailed {
                    step: String::from("mount-table"),
                    said,
                });
            }
        };
        if mounted {
            return Err(RemovalStop::UnmountFailed {
                step: String::from("mount-table"),
                said: format!(
                    "the compare clone {} is still mounted at {} after the handler's unmount receipt, so nothing is destroyed",
                    self.clone_dataset,
                    self.destination.display()
                ),
            });
        }
        return Ok(AddedCloneUnmount::Unmounted);
    }
}

/// What:
///  What one comparison clone's request does once it is written:
///  it asks the run's seams about the point `request-written`.
///  `'a` says the struct borrows the seams and cannot outlive them,
///  and `&dyn` is a borrowed value of any type that carries out the interface.
/// Why:
///  A test stops the cleanup here,
///  with the plan standing and the handler not yet waited for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopOnceWritten = { run: () => seams.stopAt('request-written') };
/// ```
struct TheStopOnceTheRequestIsWritten<'a> {
    seams: &'a dyn TheCompareCloneRun,
}

impl RunsOnceTheIntentStands for TheStopOnceTheRequestIsWritten<'_> {
    fn run(&self) -> Result<(), String> {
        return self.seams.stop_at(CompareCloneSeam::RequestWritten);
    }
}

/// Whether the handler refused because another mount namespace holds the clone.
fn is_the_handler_naming_another_mount(stop: &RemovalStop) -> bool {
    return matches!(
        stop,
        RemovalStop::UnmountFailed {
            step,
            ..
        } if step == "holder-held"
    );
}

/// What:
///  Ask the handler to unmount one comparison clone with its plan standing first.
/// Why:
///  The staging claim is made before the plan,
///  the plan with the request's nonce before the intent,
///  and the plan stays through the handler's wait so a killed command still leaves a request the handler may answer.
///  Once the handler answered,
///  the plan is removed whatever the answer was.
///
/// # Errors
/// The staging claim or plan could not be written,
/// the request failed without an answer,
/// the answer refused,
/// or the mount is still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = unmountTheCompareClone(the, staging, unmount, seams);
/// ```
pub(super) fn unmount_the_compare_clone(
    the: &TheCompareCloneUnmount<'_>,
    staging: &dyn RemovalStagingFolder,
    unmount: &dyn RemovalUnmount,
    seams: &dyn TheCompareCloneRun,
) -> Result<AddedCloneUnmount, String> {
    let intent: RemovalIntent = match RemovalIntent::fresh() {
        Ok(intent) => intent,
        Err(stop) => return Err(stop.message()),
    };
    let staged: AStagedUnmount<'_> = AStagedUnmount {
        common_dir: the.common_dir,
        clone_guid: the.clone_guid,
        staging,
        unmount,
    };
    let asked: Result<AddedCloneUnmount, RemovalStop> = staged
        .request_the_intent_with_named_seams_and_hook(
            &intent,
            TheCompareCloneIntentValues {
                plan: the.plan,
                seams,
            },
            TheCompareCloneAnswerCheck {
                clone_guid: the.clone_guid,
                destination: the.destination,
                clone_dataset: the.clone_dataset,
            },
            // `&` lends the value for this call only.
            &TheStopOnceTheRequestIsWritten {
                seams,
            },
        );
    match &asked {
        Ok(answer) => {
            seams.stop_at(CompareCloneSeam::HandlerAnswered)?;
            return Ok(match answer {
                AddedCloneUnmount::Unmounted => AddedCloneUnmount::Unmounted,
                AddedCloneUnmount::HeldByAnotherNamespace => {
                    AddedCloneUnmount::HeldByAnotherNamespace
                }
            });
        }
        Err(stop) => return Err(stop.message()),
    }
}
