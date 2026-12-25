//! What:
//!  The changes of a clone's durable request around an add's unmount:
//!  reading whether it asks for a mount,
//!  cancelling that before a destroy,
//!  and putting it back to `mount` after a refused unmount,
//!  so a later sweep does not unmount it behind the add.
//! Why:
//!  The mount handler reads the durable request,
//!  and a request left at `unmount` lets a later sweep carry out what the refused unmount did not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeMountRequestBack(record); // a fresh nonce and MountIntent { operation: Mount }
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    MountIntent,
    MountOperation,
    read_intent,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::LiveGate;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;

/// Put the clone's durable request back to `mount` after a refused unmount,
/// so a later sweep does not unmount it behind the add.
pub(super) fn write_the_mount_request_back(record: &BindingRecord) -> Result<(), String> {
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the mount request's nonce cannot be made ({})",
                refusal.message()
            ));
        }
    };
    let writer: CloneIntentWriter =
        match CloneIntentWriter::open(&LiveGate, record.clone_dataset.as_str()) {
            Ok(writer) => writer,
            Err(refusal) => {
                return Err(format!(
                    "the mount request cannot be opened ({})",
                    refusal.message()
                ));
            }
        };
    return match writer.request(&MountIntent {
        operation: MountOperation::Mount,
        nonce,
    }) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(format!(
            "the mount request cannot be written ({})",
            refusal.message()
        )),
    };
}

/// What:
///  Whether the clone's durable property asks the root handler to mount it.
///  A clone that does not stand asks for nothing.
/// Why:
///  The handler acts on that property on its own,
///  so a destroy of such a clone races the handler's mount.
///
/// # Errors
/// The clone's properties cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMountIsAskedFor(device, clone): boolean
/// ```
pub(crate) fn a_mount_is_asked_for(
    device: &OpenedDevice,
    clone: &str,
) -> Result<bool, String> {
    let stats = match device.device.objset_stats(clone) {
        Ok(found) => found,
        Err(error) if error.errno() == Some(libc::ENOENT) => return Ok(false),
        Err(error) => {
            return Err(format!(
                "the clone `{clone}` properties cannot be read before its rollback ({error})"
            ));
        }
    };
    return Ok(match read_intent(Some(&stats.properties), clone) {
        IntentReading::Request(intent) => intent.operation == MountOperation::Mount,
        _other => false,
    });
}

/// What:
///  Cancel a pending mount request on a clone before its rollback unmounts or destroys it.
/// Why:
///  The root handler mounts any clone whose durable intent asks for `mount`,
///  and its sweep can mount the clone while a rollback is about to destroy it,
///  so the rollback replaces that intent with `unmount` first.
///
/// # Errors
/// The clone's properties cannot be read or the new intent cannot be written.
pub(crate) fn cancel_a_pending_mount(
    device: &OpenedDevice,
    clone: &str,
) -> Result<(), String> {
    if !a_mount_is_asked_for(device, clone)? {
        return Ok(());
    }
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => {
            return Err(format!(
                "the unmount request's nonce cannot be made ({})",
                refusal.message()
            ));
        }
    };
    let writer: CloneIntentWriter = match CloneIntentWriter::open(&LiveGate, clone) {
        Ok(writer) => writer,
        Err(refusal) => {
            return Err(format!(
                "the unmount request cannot be opened ({refusal:?})"
            ));
        }
    };
    return match writer.request(&MountIntent {
        operation: MountOperation::Unmount,
        nonce,
    }) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(format!(
            "the pending mount request cannot be cancelled ({refusal:?})"
        )),
    };
}
