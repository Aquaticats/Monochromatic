//! What:
//!  Put the clone's durable request back to `mount` after a refused unmount,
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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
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
