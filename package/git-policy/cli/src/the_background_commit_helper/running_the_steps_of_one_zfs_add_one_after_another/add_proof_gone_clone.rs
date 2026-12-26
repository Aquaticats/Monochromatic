//! What:
//!  Whether the settle of a clone whose worktree is gone needs no proof of its tree.
//! Why:
//!  Such a copy needs no private slot,
//!  mount or comparison when it is unmounted everywhere and still counts what it was made with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const needed = aGoneCloneNeedsNoProof(device, home, slot, record, privateSlot);
//! ```

use super::add_proof_mount_request_back::cancel_a_pending_mount;
use super::add_proof_untouched_clone::the_copy_holds_what_it_was_made_with;
use super::add_proof_unmounted_clone::the_clone_is_mounted;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::written_space_when_made;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the settle of a copy whose worktree is gone needs no proof of its tree:
///  the copy is mounted neither at its slot nor at the private proof slot
///  and still counts what it was made with.
/// Why:
///  Such a copy needs no private slot,
///  mount or comparison.
///  A copy a killed settle left mounted,
///  and a private slot folder it left behind,
///  go to the proof,
///  which puts them away.
///
/// # Errors
/// The mount table cannot be read,
/// or a pending mount request cannot be cancelled.
pub(crate) fn a_gone_clone_needs_no_proof(
    device: &OpenedDevice,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    private_slot: &str,
) -> Result<bool, String> {
    let Some(slot_path) = record.slot_path() else {
        return Ok(false);
    };
    let private_at: PathBuf = slot_path.with_file_name(private_slot);
    if std::fs::symlink_metadata(private_at.as_path()).is_ok() {
        return Ok(false);
    }
    // `slot` is the name the copy's records are filed under, which for a copy an add gave up is not the
    // worktree's.
    let Some(made_with) = written_space_when_made(home, slot, record) else {
        return Ok(false);
    };
    for place in [slot_path.as_path(), private_at.as_path()] {
        if the_clone_is_mounted(place, record)? {
            return Ok(false);
        }
    }
    // The request the add made outlives its worktree. There is no folder left to mount at, so it is
    // replaced, and the handler keeps its hands off the copy.
    cancel_a_pending_mount(device, record.clone_dataset.as_str())?;
    return Ok(the_copy_holds_what_it_was_made_with(
        device, slot, record, made_with,
    ));
}
