//! What:
//!  Removing the second clone a compare-clone record names,
//!  with its destruction plan standing before its unmount request is answered
//!  and every record of that comparison cleared afterwards.
//! Why:
//!  The second clone is temporary,
//!  so its unmount needs the handler's proof that a request waited for an answer:
//!  a live staging claim or a destruction plan carrying the request's nonce.
//!  A concurrent cleanup can remove the staging claim folder between the request and the handler's answer,
//!  so the plan is written before the request and kept until the answer.
//!  A kill at every point leaves a state the next cleanup clears by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! cleanUpCompareClone(commonDir, home, slot, record, worktreesParent, device);
//! ```

use super::add_proof_compare_clone_cleanup_operations::{
    LiveCompareCloneCleanup,
    TheCompareCloneCleanup,
};
use super::add_proof_compare_clone_plan::{
    CompareClonePlanSource,
    remove_the_compare_clone_plan,
};
use super::add_proof_compare_clone_record::{
    compare_clone_name,
    read_compare_clone,
};
use super::add_proof_compare_clone_seams::{
    CompareCloneSeam,
    NoCompareCloneStop,
    TheCompareCloneRun,
};
use super::add_proof_compare_clone_unmount::{
    TheCompareCloneUnmount,
    unmount_the_compare_clone,
};
use super::add_proof_recovery_slot_cleanup::{
    remove_the_recovery_slot,
    the_recovery_pointer,
};
use super::add_proof_unmount::AddedCloneUnmount;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every input of one compare-clone cleanup.
/// Why:
///  One value keeps the common directory,
///  the compare record and the pool seam paired,
///  so a control hands in a fixture and the release hands in the command's own values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCompareCloneCleanupRun = { commonDir; home; slot; record; worktreesParent; cleanup };
/// ```
pub(super) struct TheCompareCloneCleanupRun<'a> {
    /// The repository's common Git directory.
    pub(super) common_dir: &'a Path,
    /// The home holding the compare-clone record.
    pub(super) home: &'a Path,
    /// The recorded slot whose second clone this is.
    pub(super) slot: &'a str,
    /// The add's binding record that the compare record and plan are checked against.
    pub(super) record: &'a BindingRecord,
    /// The folder holding the private recovery slot.
    pub(super) worktrees_parent: &'a Path,
    /// The pool,
    /// staging and unmount operations.
    pub(super) cleanup: &'a dyn TheCompareCloneCleanup,
}

/// What:
///  One cleanup of a comparison clone's leftovers,
///  as a seam a host control answers without a pool.
/// Why:
///  A host control proves the kept-tree shortcut clears leftovers before it answers,
///  while the release answers every call with the live pool route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CleansUpTheCompareClone { clearTheCompareClone(commonDir, home, slot, record, worktreesParent, device): void }
/// ```
pub(crate) trait CleansUpTheCompareClone {
    /// Remove the compare clone and its records when one still stands.
    fn clear_the_compare_clone(
        &self,
        common_dir: &Path,
        home: &Path,
        slot: &str,
        record: &BindingRecord,
        worktrees_parent: &Path,
        device: &OpenedDevice,
    ) -> Result<(), String>;
}

/// What:
///  The release answer to `CleansUpTheCompareClone`,
///  over the opened device.
/// Why:
///  The production path uses the same trait so a control and the release share the shortcut code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheLiveCompareCloneCleanup implements CleansUpTheCompareClone {}
/// ```
pub(crate) struct TheLiveCompareCloneCleanup;

impl CleansUpTheCompareClone for TheLiveCompareCloneCleanup {
    fn clear_the_compare_clone(
        &self,
        common_dir: &Path,
        home: &Path,
        slot: &str,
        record: &BindingRecord,
        worktrees_parent: &Path,
        device: &OpenedDevice,
    ) -> Result<(), String> {
        return clean_up_compare_clone(common_dir, home, slot, record, worktrees_parent, device);
    }
}

/// Remove the second clone a compare-clone record names,
/// if it still stands,
/// leaving no compare record,
/// no recovery slot folder,
/// no plan and no claim.
///
/// # Errors
/// The second clone's identity does not match,
/// the handler refuses its unmount,
/// the pool refuses its destroy,
/// or a record cannot be removed.
pub(crate) fn clean_up_compare_clone(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    worktrees_parent: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    let cleanup: LiveCompareCloneCleanup<'_> = LiveCompareCloneCleanup::new(device);
    return clean_up_the_compare_clone(
        &TheCompareCloneCleanupRun {
            common_dir,
            home,
            slot,
            record,
            worktrees_parent,
            cleanup: &cleanup,
        },
        &NoCompareCloneStop,
    );
}

/// What:
///  One compare-clone cleanup with the seam that can stop it at a kill point.
/// Why:
///  A control stops at each point and runs the same cleanup again to prove the next command
///  clears what a killed command left.
pub(super) fn clean_up_the_compare_clone(
    run: &TheCompareCloneCleanupRun<'_>,
    seams: &dyn TheCompareCloneRun,
) -> Result<(), String> {
    let Some(pending) = read_compare_clone(
        run.home,
        run.slot,
        &run.record.nonce,
        run.record.clone_dataset.as_str(),
        run.record.origin_snapshot.as_str(),
    )?
    else {
        return Ok(());
    };
    let temp_slot_path: PathBuf = run.worktrees_parent.join(pending.temp_slot.as_str());
    let live: Option<ObjectIdentity> = run.cleanup.live_clone(pending.clone.as_str())?;
    if let Some(identity) = live {
        let origin: Option<String> = run.cleanup.origin_of(pending.clone.as_str())?;
        if origin.as_deref() != Some(pending.snapshot.as_str()) {
            return Err(format!(
                "the dataset {} is not a clone of `{}`, so nothing destroys it",
                pending.clone, pending.snapshot
            ));
        }
        let mounted: bool = run
            .cleanup
            .is_mounted(temp_slot_path.as_path(), pending.clone.as_str())?;
        if mounted {
            let plan_source: CompareClonePlanSource<'_> = CompareClonePlanSource {
                common_dir: run.common_dir,
                pending: &pending,
                record: run.record,
                clone_guid: identity.guid,
                clone_createtxg: identity.createtxg,
                target: temp_slot_path.as_path(),
            };
            let the: TheCompareCloneUnmount<'_> = TheCompareCloneUnmount {
                plan: &plan_source,
                common_dir: run.common_dir,
                destination: temp_slot_path.as_path(),
                clone_dataset: pending.clone.as_str(),
                clone_guid: identity.guid,
            };
            let unmount: Box<dyn RemovalUnmount> = match run
                .cleanup
                .open_unmount(run.common_dir, pending.clone.as_str())
            {
                Ok(unmount) => unmount,
                Err(stop) => return Err(stop.message()),
            };
            let answer: AddedCloneUnmount =
                unmount_the_compare_clone(&the, run.cleanup, unmount.as_ref(), seams)?;
            if answer == AddedCloneUnmount::HeldByAnotherNamespace {
                let _lines: Vec<String> =
                    run.cleanup.release_staging(run.common_dir, identity.guid);
                remove_the_compare_clone_plan(run.common_dir, identity.guid)?;
                return Err(format!(
                    "another mount namespace holds the fresh clone `{}` so it cannot be unmounted",
                    pending.clone
                ));
            }
        }
        let _lines: Vec<String> = run.cleanup.release_staging(run.common_dir, identity.guid);
        seams.stop_at(CompareCloneSeam::StagingCleaned)?;
        let _ended: bool = run
            .cleanup
            .wait_for_slot_record_end(pending.temp_slot.as_str());
        seams.stop_at(CompareCloneSeam::HandlerRecordEnded)?;
        remove_the_recovery_slot_holding(run, &pending)?;
        seams.stop_at(CompareCloneSeam::RecoverySlotRemoved)?;
        run.cleanup.destroy_clone(
            pending.clone.as_str(),
            identity.guid,
            identity.createtxg,
            pending.snapshot.as_str(),
        )?;
        seams.stop_at(CompareCloneSeam::CloneDestroyed)?;
        remove_the_compare_clone_plan(run.common_dir, identity.guid)?;
    } else {
        remove_any_plan_naming_the_clone(run.common_dir, pending.clone.as_str())?;
        let _ended: bool = run
            .cleanup
            .wait_for_slot_record_end(pending.temp_slot.as_str());
        remove_the_recovery_slot_holding(run, &pending)?;
    }
    remove_the_compare_record(run, run.slot)?;
    return Ok(());
}

/// Remove the private recovery slot folder after the handler's record ended.
fn remove_the_recovery_slot_holding(
    run: &TheCompareCloneCleanupRun<'_>,
    pending: &super::add_proof_compare_clone_record::CompareClone,
) -> Result<(), String> {
    let checkout: PathBuf = match run.record.repository_path() {
        Some(found) => match found.parent() {
            Some(parent) => parent.to_path_buf(),
            None => return Err(String::from("the record names no checkout folder")),
        },
        None => return Err(String::from("the record names no checkout folder")),
    };
    let pointer: String = the_recovery_pointer(checkout.as_path(), pending.temp_slot.as_str());
    return remove_the_recovery_slot(
        run.worktrees_parent,
        pending.temp_slot.as_str(),
        &pending.folder,
        pointer.as_str(),
    );
}

/// Remove any plan from the plan folder that names this clone's dataset,
/// used when the clone is already gone so no live identity names its GUID.
fn remove_any_plan_naming_the_clone(
    common_dir: &Path,
    clone_dataset: &str,
) -> Result<(), String> {
    return match the_plan_naming_the_clone(common_dir, None, clone_dataset) {
        Ok(Some(found)) => remove_the_compare_clone_plan(common_dir, found.clone_guid),
        Ok(None) => Ok(()),
        Err(refusal) => Err(format!(
            "the compare clone's destruction plan cannot be read ({})",
            refusal.sentence
        )),
    };
}

/// Remove the compare-clone record and tolerate its absence.
fn remove_the_compare_record(
    run: &TheCompareCloneCleanupRun<'_>,
    slot: &str,
) -> Result<(), String> {
    let path: PathBuf = run.home.join(compare_clone_name(slot));
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the compare-clone record {} cannot be removed ({error})",
            path.display()
        )),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_compare_clone_cleanup_tests.rs"]
mod tests;
