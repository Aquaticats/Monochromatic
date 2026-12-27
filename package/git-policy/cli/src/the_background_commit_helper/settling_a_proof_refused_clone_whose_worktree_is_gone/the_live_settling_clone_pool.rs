//! What:
//!  The live answer to the settle's pool seam,
//!  over this machine's typed ZFS device and the add's own tree proof.
//! Why:
//!  The service settles a proof-refused clone through the same proof the add's resume runs:
//!  the clone is mounted at a private slot first because its own slot is gone,
//!  its tree is compared with the fill proof,
//!  the write watch is checked after the unmount,
//!  and only then are its own snapshots and its head destroyed.
//!  The device is opened only when a settling clone's binding stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool = TheLiveSettlingClonePool.open();
//! ```

use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_compare_clone_removal_cleanup::destroy_the_adds_origin_snapshot;
/// Import the removal of a second clone a comparison left.
/// What:
///  `clean_up_compare_clone` unmounts and destroys the second clone one record names.
/// Why:
///  A second clone keeps the origin snapshot it was made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanUpCompareClone } from './add_proof_compare_clone_cleanup';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_compare_clone_cleanup::clean_up_compare_clone;
use std::path::Path;
use super::settling_clone_pool::{
    CloneAtName,
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
use super::settling_proof_mounted_at_a_private_slot::prove_the_gone_clones_tree;
// The settling command's own name for "the one act on the pool it makes".
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TheAddsOriginSnapshot } from './settling-command';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_removals::TheAddsOriginSnapshot;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;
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
pub(crate) struct TheLiveSettlingClonePool {
    device: OpenedDevice,
}

impl TheLiveSettlingClonePool {
    /// Open this machine's typed ZFS device after the compatibility gate.
    ///
    /// # Errors
    /// The gate refused or the device cannot be opened.
    pub(crate) fn open() -> Result<TheLiveSettlingClonePool, String> {
        let device: OpenedDevice = OpenedDevice::open()?;
        return Ok(TheLiveSettlingClonePool {
            device,
        });
    }
}

/// An error's text as the sentence a refusal carries.
fn the_device_error_text(
    error: monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError
) -> String {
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
        } => Some(format!(
            "`{}` was refused with errno {errno}",
            submitted.name
        )),
        NameOutcome::Unknown {
            said,
        } => Some(format!("`{}` answered unknown ({said})", submitted.name)),
    };
}

/// What:
///     A type with no fields (TS:
///     an empty class).
///     The pool is opened only when it is asked.
/// Why:
///     The settling command ends an origin snapshot by the same checks and the same call as this service,
///     and a run that ends none must not open `/dev/zfs` for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePoolThatEndsAnOrigin = { destroy: (record) => LivePool.open().destroyOriginSnapshot(record) };
/// ```
pub(crate) struct TheLivePoolThatEndsAnOrigin;

/// `impl Trait for Type` says the type keeps the trait's promise (TS:
/// `implements`).
impl TheAddsOriginSnapshot for TheLivePoolThatEndsAnOrigin {
    fn destroy(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        // `?` returns at once with the reason when the pool cannot be opened.
        return TheLiveSettlingClonePool::open()?.destroy_origin_snapshot(record);
    }
}

impl SettlingClonePool for TheLiveSettlingClonePool {
    fn clone_at_name(
        &self,
        name: &str,
    ) -> Result<Option<CloneAtName>, String> {
        let identity = match self.device.identity_reading(name) {
            ObjectIdentityReading::Present(identity) => identity,
            ObjectIdentityReading::Absent(_) => return Ok(None),
            ObjectIdentityReading::Refused(reason) => return Err(reason),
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
        return prove_the_gone_clones_tree(request, &self.device);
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
            let answer: RequestResult = send_request(&self.device.device, pool, chunk.as_slice())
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

    fn destroy_the_origin_snapshot_of_a_given_up_clone(
        &self,
        home: &Path,
        key: &str,
        record: &BindingRecord,
    ) -> Result<(), String> {
        // `let ... else` returns when the record names no slot path or repository.
        let (Some(common_dir), Some(slot_path)) = (record.repository_path(), record.slot_path())
        else {
            return Err(String::from(
                "the record names no repository and slot path, so the origin snapshot stays",
            ));
        };
        let Some(worktrees_parent) = slot_path.parent() else {
            return Err(String::from(
                "the slot path has no parent folder, so the origin snapshot stays",
            ));
        };
        // A comparison this service was stopped in left its second clone's record beside the clone's own.
        clean_up_compare_clone(
            common_dir.as_path(),
            home,
            key,
            record,
            worktrees_parent,
            &self.device,
        )?;
        let (Some(guid), Some(createtxg)) = (
            record.origin_snapshot_guid,
            record.origin_snapshot_createtxg,
        ) else {
            return Ok(());
        };
        return self.device.destroy_the_added_snapshot(
            record.pool.as_str(),
            record.origin_snapshot.as_str(),
            guid,
            createtxg,
        );
    }

    fn destroy_origin_snapshot(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String> {
        if record.origin_snapshot_guid.is_none() || record.origin_snapshot_createtxg.is_none() {
            return Err(String::from(
                "the binding records no origin snapshot identity, so the origin snapshot stays",
            ));
        }
        return destroy_the_adds_origin_snapshot(&self.device, record);
    }
}
