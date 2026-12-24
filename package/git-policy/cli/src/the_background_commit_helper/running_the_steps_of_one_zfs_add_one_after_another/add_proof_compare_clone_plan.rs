//! What:
//!  The destruction plan a comparison clone carries before its unmount is requested,
//!  and the removal of that plan after the handler answered.
//! Why:
//!  The root handler refuses an unmount request that neither a live staging claim nor a
//!  destruction plan with the request's nonce proves waited for an answer.
//!  An ordinary removal writes a plan once it reaches its destruction,
//!  while a comparison clone's plan is written before the request,
//!  with the request's own nonce,
//!  and kept until the handler answers so a killed command still leaves a request the handler may answer safely.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = publishCompareClonePlan(source, nonce);
//! removeCompareClonePlan(commonDir, cloneGuid);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_file::remove_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_folder::remove_the_folder_when_empty;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanFacts,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::{
    RemovalClock,
    TheLiveClock,
};
use super::add_proof_compare_clone_record::CompareClone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The facts the compare-clone plan's fields are built from.
/// Why:
///  The plan names the clone,
///  the shared origin snapshot and the comparison slot,
///  and one value carries them so no caller pairs one clone's GUID with another clone's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompareClonePlanSource = { commonDir; pending; record; cloneGuid; cloneCreatetxg; target };
/// ```
pub(super) struct CompareClonePlanSource<'a> {
    /// The repository's common Git directory,
    /// where the plan folder lives.
    pub(super) common_dir: &'a Path,
    /// The compare-clone record whose clone and snapshot the plan names.
    pub(super) pending: &'a CompareClone,
    /// The add's binding record whose origin identities the plan copies.
    pub(super) record: &'a BindingRecord,
    /// The live clone's GUID,
    /// which is the plan's key and file name.
    pub(super) clone_guid: DatasetGuid,
    /// The transaction group the clone was created in.
    pub(super) clone_createtxg: u64,
    /// The private recovery slot's path,
    /// which the plan records as its target.
    pub(super) target: &'a Path,
}

/// What:
///  Publish the compare-clone plan under the clone's GUID with this request's nonce.
/// Why:
///  The handler reads the plan before answering the unmount request,
///  and the plan's `unmountNonce` must equal the request's nonce for the answer to be allowed.
///
/// # Errors
/// The plan's clock facts cannot be read,
/// the plan folder cannot be made,
/// or the plan fails its bounds or cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = publishCompareClonePlan({ commonDir, pending, cloneGuid, ... }, nonce);
/// ```
pub(super) fn publish_the_compare_clone_plan(
    source: &CompareClonePlanSource<'_>,
    nonce: &RequestNonce,
) -> Result<DestructionPlan, String> {
    let Some(origin_dataset) = source.record.origin_dataset.as_deref() else {
        return Err(String::from(
            "the add record names no origin dataset for the compare clone plan",
        ));
    };
    let Some(origin_dataset_guid) = source.record.origin_dataset_guid else {
        return Err(String::from(
            "the add record names no origin dataset GUID for the compare clone plan",
        ));
    };
    let Some(origin_snapshot_guid) = source.record.origin_snapshot_guid else {
        return Err(String::from(
            "the add record names no origin snapshot GUID for the compare clone plan",
        ));
    };
    let Some(origin_snapshot_createtxg) = source.record.origin_snapshot_createtxg else {
        return Err(String::from(
            "the add record names no origin snapshot transaction group for the compare clone plan",
        ));
    };
    let clock: TheLiveClock = TheLiveClock;
    let run: RequestNonce = match clock.run() {
        Ok(run) => run,
        Err(stop) => return Err(stop.message()),
    };
    let owner: String = match clock.owner() {
        Ok(owner) => owner,
        Err(stop) => return Err(stop.message()),
    };
    let facts: PlanFacts = PlanFacts {
        run,
        owner,
        started: clock.started(),
        clone_dataset: source.pending.clone.clone(),
        clone_guid: source.clone_guid,
        clone_createtxg: source.clone_createtxg,
        origin_dataset: String::from(origin_dataset),
        origin_dataset_guid,
        origin_snapshot: source.pending.snapshot.clone(),
        origin_snapshot_guid,
        origin_snapshot_createtxg,
        registration_id: source.pending.temp_slot.as_bytes().to_vec(),
        admin: source.pending.folder.encode(),
        target: source.target.to_path_buf(),
        unmount_nonce: nonce.clone(),
        unmount_mount_id: None,
    };
    let plan: DestructionPlan = DestructionPlan::first_write(facts, &[]);
    let folder_path: PathBuf = plans_folder(source.common_dir);
    let folder: PlanFolder = match PlanFolder::open_or_create(source.common_dir) {
        Ok(folder) => folder,
        Err(refusal) => {
            return Err(format!(
                "the compare clone's destruction plan folder {} cannot be made ({})",
                folder_path.display(),
                refusal.message(folder_path.as_path())
            ));
        }
    };
    let plan_path: PathBuf = folder.path().join(source.clone_guid.file_name());
    match folder.publish(&plan) {
        Ok(_written) => {}
        Err(refusal) => {
            return Err(format!(
                "the compare clone's destruction plan {} cannot be written ({})",
                plan_path.display(),
                refusal.message(plan_path.as_path())
            ));
        }
    }
    return Ok(plan);
}

/// What:
///  Remove the compare-clone plan once the handler answered or the clone is gone.
/// Why:
///  The plan is kept until the handler answers the unmount request,
///  and no plan for a comparison clone stays after its clone's cleanup.
///  An empty plan folder goes with the last plan it held.
///
/// # Errors
/// A plan at the clone's name cannot be read or cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeCompareClonePlan(commonDir, cloneGuid);
/// ```
pub(super) fn remove_the_compare_clone_plan(
    common_dir: &Path,
    clone_guid: DatasetGuid,
) -> Result<(), String> {
    let folder: PathBuf = plans_folder(common_dir);
    let path: PathBuf = folder.join(clone_guid.file_name());
    match std::fs::symlink_metadata(path.as_path()) {
        Ok(_found) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let _gone: bool = remove_the_folder_when_empty(folder.as_path());
            return Ok(());
        }
        Err(error) => {
            return Err(format!(
                "the compare clone's destruction plan {} cannot be examined ({error})",
                path.display()
            ));
        }
    }
    let plan: DestructionPlan = match read_the_plan(common_dir, clone_guid) {
        Ok(found) => found,
        Err(refusal) => {
            return Err(format!(
                "the compare clone's destruction plan {} cannot be read ({})",
                path.display(),
                refusal.message(path.as_path())
            ));
        }
    };
    match remove_the_plan(common_dir, &plan) {
        Ok(()) => {}
        Err(said) => {
            return Err(format!(
                "the compare clone's destruction plan {} cannot be removed ({said})",
                path.display()
            ));
        }
    }
    let _gone: bool = remove_the_folder_when_empty(folder.as_path());
    return Ok(());
}
