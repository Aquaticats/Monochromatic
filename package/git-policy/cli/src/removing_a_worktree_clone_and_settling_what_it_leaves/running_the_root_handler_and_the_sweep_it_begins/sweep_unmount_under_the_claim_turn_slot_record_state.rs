//! What:
//!  The previous done receipt and the host mount table read for a clone whose slot identity record is absent.
//! Why:
//!  The unmount turn names what those two answers say when it refuses the answer,
//!  and this reading stands in its own file so the turn stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [previousDone, stillMounted] = slotRecordAbsentState(context, verified, canonicalSlot);
//! ```

/// The mounting and receipt types the two reads name.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
/// The receipt's own outcome words.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
/// The mount table's path and parser.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    parse_mount_table,
};
/// The bounded read of the mount table.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_text_at,
};
/// The root handler's verified clone and turn context.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Whether the clone's own receipt says the last unmount finished,
///  and whether the host mount table still names a mount of the clone or its canonical slot.
/// Why:
///  Both answers are named in the refusal and decide whether an unmounted answer is returned instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slotRecordAbsentState(context, verified, canonicalSlot): [boolean, boolean]
/// ```
pub(super) fn previous_done_and_still_mounted(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    canonical_slot: &Path,
) -> (bool, bool) {
    let mut previous_done: bool = false;
    if let Some(receipt) = context.receipts.read(verified.dataset).ok().flatten() {
        previous_done =
            receipt.operation == MountOperation::Unmount && receipt.outcome == ReceiptOutcome::Done;
    }
    let table: String =
        read_plain_text_at(Path::new(MOUNTINFO_PATH), MOUNT_TABLE_LIMIT).unwrap_or_default();
    let rows = parse_mount_table(table.as_bytes());
    let mut still_mounted: bool = false;
    for row in rows.iter() {
        if row.mount_point == canonical_slot
            || (row.filesystem_type == "zfs" && row.source == verified.dataset_name)
        {
            still_mounted = true;
            break;
        }
    }
    return (previous_done, still_mounted);
}
