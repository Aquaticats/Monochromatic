//! What:
//!  The live answer to the settle's pool seam,
//!  over this machine's typed ZFS device and the add's own tree proof.
//! Why:
//!  The service settles a proof-refused clone through the same proof the add's resume runs:
//!  the clone is mounted at its slot first when it is unmounted,
//!  its tree is compared with the fill proof,
//!  the write watch is checked after the unmount,
//!  and only then are its own snapshots and its head destroyed.
//!  The device is opened only when a settling clone's binding stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool = TheLiveSettlingClonePool.open();
//! ```

use super::settling_clone_pool::{
    CloneAtName,
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::the_removals_request_budget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_refusal::BatchRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::plan_requests;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::{
    RequestResult,
    send_request,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_name_outcome::{
    NameOutcome,
    SubmittedName,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_keep_tree_after_a_late_write::{
    MountTheCloneAtItsSlot,
    keep_the_tree_if_written_after_the_comparison,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_objects::{
    TheProofPlace,
    keep_a_tree_the_add_did_not_write_for,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};

/// What:
///  The pool seam over this machine's ZFS device.
/// Why:
///  The live answer opens the device once for one service pass
///  and answers every clone of that pass through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheLiveSettlingClonePool { device: OpenedDevice; }
/// ```
pub struct TheLiveSettlingClonePool {
    device: OpenedDevice,
}

impl TheLiveSettlingClonePool {
    /// Open this machine's typed ZFS device after the compatibility gate.
    ///
    /// # Errors
    /// The gate refused or the device cannot be opened.
    pub fn open() -> Result<TheLiveSettlingClonePool, String> {
        let device: OpenedDevice = OpenedDevice::open()?;
        return Ok(TheLiveSettlingClonePool {
            device,
        });
    }
}

/// A proof or unmount refusal's sentence.
fn the_refusal_message(refusal: StepRefusal) -> String {
    return refusal.message;
}

/// An error's text as the sentence a refusal carries.
fn the_device_error_text(error: monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError) -> String {
    return error.to_string();
}

/// Why the snapshot destroy could not be planned.
fn an_unplanned_snapshot_destroy(refusal: BatchRefusal) -> String {
    return format!("the snapshot destroy could not be planned ({refusal})");
}

/// Why the snapshot destroy request could not be built.
fn an_unbuilt_snapshot_destroy(refusal: BatchRefusal) -> String {
    return format!("the snapshot destroy request could not be built ({refusal})");
}

/// Why one submitted snapshot did not answer destroyed.
fn an_undestroyed_snapshot_answer(submitted: &SubmittedName) -> Option<String> {
    return match &submitted.outcome {
        NameOutcome::Destroyed => None,
        NameOutcome::Refused {
            errno,
        } => Some(format!("`{}` was refused with errno {errno}", submitted.name)),
        NameOutcome::Unknown {
            said,
        } => Some(format!("`{}` answered unknown ({said})", submitted.name)),
    };
}

impl SettlingClonePool for TheLiveSettlingClonePool {
    fn clone_at_name(
        &self,
        name: &str,
    ) -> Result<Option<CloneAtName>, String> {
        let identity = match self.device.identity_of(name) {
            Ok(identity) => identity,
            Err(reason)
                if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
            {
                return Ok(None);
            }
            Err(reason) => return Err(reason),
        };
        let origin: String = self.device.origin_of(name)?.unwrap_or_default();
        return Ok(Some(CloneAtName {
            guid: identity.guid,
            createtxg: identity.createtxg,
            origin,
        }));
    }

    fn prove_the_clone_holds_only_the_adds_changes(
        &self,
        request: TheSettleProofRequest<'_>,
    ) -> Result<(), String> {
        let slot_path = match request.record.slot_path() {
            Some(path) => path,
            None => return Err(String::from("the record names no slot path")),
        };
        let place = TheProofPlace {
            common_dir: request.common_dir,
            home: request.home,
            slot: request.slot,
            destination: slot_path.as_path(),
            device: &self.device,
        };
        let writes = keep_a_tree_the_add_did_not_write_for(
            place,
            request.record,
            request.baseline,
        )
        .map_err(the_refusal_message)?;
        let (unmounted, _lines): (AddedCloneUnmount, Vec<String>) = unmount_a_recorded_clone(
            request.common_dir,
            slot_path.as_path(),
            request.record,
            &self.device,
        )
        .map_err(the_refusal_message)?;
        if let AddedCloneUnmount::HeldByAnotherNamespace = unmounted {
            return Err(format!(
                "another mount namespace holds the clone `{}`, so it cannot be unmounted and its snapshot and its head stay",
                request.record.clone_dataset
            ));
        }
        let remount: MountTheCloneAtItsSlot<'_> = MountTheCloneAtItsSlot {
            device: &self.device,
            record: request.record,
            slot: request.slot,
            slot_path: slot_path.as_path(),
        };
        return keep_the_tree_if_written_after_the_comparison(
            writes,
            request.slot,
            slot_path.as_path(),
            request.record,
            request.home,
            &remount,
        );
    }

    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<ListedSnapshot>, String> {
        let mut listed: Vec<ListedSnapshot> = Vec::new();
        let mut cursor: u64 = 0;
        loop {
            let Some(step) = self
                .device
                .device
                .snapshot_list_next(clone, cursor)
                .map_err(the_device_error_text)?
            else {
                break;
            };
            cursor = step.cursor;
            listed.push(ListedSnapshot {
                name: step.name,
                createtxg: step.stats.dds_creation_txg,
            });
        }
        return Ok(listed);
    }

    fn destroy_snapshots(
        &self,
        pool: &str,
        names: &[String],
    ) -> Result<(), String> {
        let requested = plan_requests(pool, names, the_removals_request_budget())
            .map_err(an_unplanned_snapshot_destroy)?;
        for chunk in requested.chunks() {
            let answer: RequestResult =
                send_request(&self.device.device, pool, chunk.as_slice())
                    .map_err(an_unbuilt_snapshot_destroy)?;
            let RequestResult::Answered(outcome) = answer else {
                unreachable!("a planned chunk is never empty, so send_request submits it");
            };
            if outcome.errno() == Some(libc::EBUSY) {
                return Err(String::from(
                    "the pool answered EBUSY while destroying the clone's snapshots",
                ));
            }
            if let Some(said) = outcome
                .names()
                .iter()
                .find_map(an_undestroyed_snapshot_answer)
            {
                return Err(format!("the snapshot destroy was refused ({said})"));
            }
        }
        return Ok(());
    }

    fn destroy_clone(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) else {
            return Err(String::from(
                "the binding records no clone identity, so the clone was not destroyed",
            ));
        };
        return self.device.destroy_the_added_clone(
            record.clone_dataset.as_str(),
            guid,
            txg,
            record.origin_snapshot.as_str(),
        );
    }

    fn destroy_origin_snapshot(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        let (Some(guid), Some(txg)) = (
            record.origin_snapshot_guid,
            record.origin_snapshot_createtxg,
        ) else {
            return Err(String::from(
                "the binding records no origin snapshot identity, so the origin snapshot stays",
            ));
        };
        return self.device.destroy_the_added_snapshot(
            record.pool.as_str(),
            record.origin_snapshot.as_str(),
            guid,
            txg,
        );
    }
}
