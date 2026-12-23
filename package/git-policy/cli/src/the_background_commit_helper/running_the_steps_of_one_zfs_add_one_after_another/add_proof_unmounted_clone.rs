//! What:
//!  Proving an unmounted clone's tree before a rollback may destroy it.
//! Why:
//!  A power cut or restart can leave the add's clone unmounted while a person's draft lies in its dataset.
//!  ZFS answers written space without a mount,
//!  and when something was written the clone is mounted at its slot so the same tree proof runs as for a mounted one.
//!  A clone that cannot be mounted is kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! proveAnUnmountedClone(steps); // sync pool, read written, mount if non-zero, prove mounted
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    the_mount_at,
    wait_for_the_mount,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;
use std::time::Duration;

/// One unmounted clone proof's four steps,
/// named so a control can drive each answer without a pool.
pub(super) trait UnmountedCloneSteps {
    /// Sync the pool before its written space is read.
    fn sync_the_pool(&mut self) -> Result<(), String>;
    /// The space the clone wrote since its origin snapshot.
    fn written_since_the_origin(&mut self) -> Result<u64, String>;
    /// Mount the clone at its slot.
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String>;
    /// Run the same proof a mounted clone gets.
    fn prove_the_mounted_clone(&mut self) -> Result<(), String>;
}

/// What:
///  Prove an unmounted clone's tree through the four steps.
/// Why:
///  Zero written space after the pool sync means nobody wrote,
///  and any written space mounts the clone so the mounted proof can decide.
///
/// # Errors
/// The pool sync or written-space read failed,
/// the clone could not be mounted,
/// or the mounted proof kept the tree.
pub(super) fn prove_an_unmounted_clone<S: UnmountedCloneSteps>(
    steps: &mut S,
) -> Result<(), String> {
    steps.sync_the_pool()?;
    let written: u64 = steps.written_since_the_origin()?;
    if written == 0 {
        return Ok(());
    }
    steps.mount_the_clone_at_its_slot()?;
    return steps.prove_the_mounted_clone();
}

/// Whether the clone dataset still answers the pool.
pub(super) fn the_clone_stands(
    device: &OpenedDevice,
    record: &BindingRecord,
) -> Result<bool, String> {
    return match device.identity_of(record.clone_dataset.as_str()) {
        Ok(_found) => Ok(true),
        Err(reason)
            if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
        {
            Ok(false)
        }
        Err(reason) => Err(reason),
    };
}

/// Whether the clone's mount stands at its slot now.
pub(super) fn the_clone_is_mounted(
    slot_path: &Path,
    record: &BindingRecord,
) -> Result<bool, String> {
    return match the_mount_at(slot_path, record.clone_dataset.as_str()) {
        Ok(found) => Ok(found.is_some()),
        Err(reason) => Err(reason),
    };
}

/// Wait for a mount without writing a notice.
fn no_mount_notice(_elapsed: Duration) {}

/// What:
///  Mount the add's existing clone at its slot the way a normal add does.
/// Why:
///  An unmounted clone whose dataset wrote something needs the mounted proof,
///  and the root handler attaches it through the same slot property and intent a new add writes.
///
/// # Errors
/// The record names no slot,
/// the pool refused the slot property or mount request,
/// or the mount did not appear before the wait's bound.
pub(super) fn mount_the_clone_at_its_slot(
    device: &OpenedDevice,
    record: &BindingRecord,
    slot: &str,
    slot_path: &Path,
) -> Result<(), String> {
    if the_clone_is_mounted(slot_path, record)? {
        return Ok(());
    }
    device.set_clone_slot(record.clone_dataset.as_str(), slot)?;
    device.request_the_mount(record.clone_dataset.as_str(), &record.nonce)?;
    wait_for_the_mount(slot_path, record.clone_dataset.as_str(), no_mount_notice)?;
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_unmounted_clone_tests.rs"]
mod tests;
