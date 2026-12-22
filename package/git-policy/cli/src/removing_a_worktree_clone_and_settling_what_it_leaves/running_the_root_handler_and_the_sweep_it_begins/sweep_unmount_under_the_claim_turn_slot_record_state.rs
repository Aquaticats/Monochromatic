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
    MountFacts,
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
    let still_mounted: bool = the_table_names_the_clone_or_its_slot(
        rows.as_slice(),
        verified.dataset_name.as_str(),
        canonical_slot,
    );
    return (previous_done, still_mounted);
}

/// What:
///  Whether a mount table has a row of the clone's dataset at any place,
///  or a row of anything at the clone's slot.
/// Why:
///  Either one means the clone or its slot is still in use,
///  so nothing may treat the clone as unmounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = rows.some((row) => row.mountPoint === slot || (row.type === 'zfs' && row.source === dataset));
/// ```
fn the_table_names_the_clone_or_its_slot(
    rows: &[MountFacts],
    dataset_name: &str,
    canonical_slot: &Path,
) -> bool {
    for row in rows {
        if row.mount_point == canonical_slot
            || (row.filesystem_type == "zfs" && row.source == dataset_name)
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a mount table proves that the clone is mounted nowhere and its slot is free.
/// Why:
///  A table without rows is one that was not read,
///  because a running system always lists its root,
///  and a removal destroys the clone on this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proves = rows.length > 0 && !namesTheCloneOrItsSlot(rows, dataset, slot);
/// ```
fn the_table_proves_the_clone_unmounted(
    rows: &[MountFacts],
    dataset_name: &str,
    canonical_slot: &Path,
) -> bool {
    return !rows.is_empty()
        && !the_table_names_the_clone_or_its_slot(rows, dataset_name, canonical_slot);
}

/// What:
///  Read the host's mount table and answer whether it proves the clone unmounted.
/// Why:
///  A removal of a clone that is not mounted asks for an unmount that has already happened (issue 7217).
///  A table that cannot be read proves nothing,
///  so the turn goes on to its own checks and refuses there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmounted = provesUnmounted(parse(readFileSync('/proc/self/mountinfo')), dataset, slot);
/// ```
pub(super) fn the_clone_is_mounted_nowhere(
    dataset_name: &str,
    canonical_slot: &Path,
) -> bool {
    // What: `match` separates the text that was read from a refused read.
    // Why:  a refused read must not look like a table without the clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { table = readFileSync(path, 'utf8'); } catch { return false; }
    // ```
    let table: String = match read_plain_text_at(Path::new(MOUNTINFO_PATH), MOUNT_TABLE_LIMIT) {
        Ok(table) => table,
        Err(_refusal) => return false,
    };
    return the_table_proves_the_clone_unmounted(
        parse_mount_table(table.as_bytes()).as_slice(),
        dataset_name,
        canonical_slot,
    );
}

/// The controls of the reading a removal of an unmounted clone rests on.
#[cfg(test)]
#[path = "sweep_unmount_under_the_claim_turn_slot_record_state_tests.rs"]
mod tests;
