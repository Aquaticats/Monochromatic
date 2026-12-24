//! What:
//!     Putting the private proof slot away:
//!     unmounting what a dead pass left there,
//!     and removing the folder as the recovery slot of a comparison clone is removed.
//! Why:
//!     A service can die with the clone mounted at the private slot,
//!     and the folder may go only after the root handler has dropped its record of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! unmountWhatADeadPassLeft(commonDir, record, slotPath, privateSlot, device);
//! putThePrivateSlotFolderAway(privatePath, identity, record, recordEnded);
//! ```

/// Import the open pool device.
/// What:
///     `OpenedDevice` is the handle every ZFS request goes through.
/// Why:
///     The unmount names the slot on the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenedDevice } from './add-zfs';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
/// Import the reader of one dataset's mount at one folder.
/// What:
///     `the_mount_at` answers `Some` when that dataset is mounted there.
/// Why:
///     A mount a dead pass left has to be seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theMountAt } from './add-mount';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
/// Import the record of one add.
/// What:
///     `BindingRecord` is the record a slot's add wrote.
/// Why:
///     It names the clone and the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BindingRecord } from './binding-record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the unmount of a recorded clone and its two answers.
/// What:
///     `unmount_a_recorded_clone` asks the root handler to unmount the clone the record names.
/// Why:
///     The leftover mount goes the way every clone mount goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmountARecordedClone } from './add-proof-unmount';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};
/// Import the pointer's text,
/// the wait for the handler and the remover.
/// What:
///     `the_recovery_pointer` is the text written into the folder's `.git`,
///     the wait ends when the root handler has dropped its record of the slot,
///     and `remove_the_recovery_slot` removes that folder and no other.
/// Why:
///     The private slot is put away as the recovery slot of a comparison clone is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeTheRecoverySlot } from './recovery-slot-cleanup';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_recovery_slot_cleanup::{
    remove_the_recovery_slot,
    the_recovery_pointer,
};
/// Import a folder's identity.
/// What:
///     `ObjectId` is what tells one folder on disk from another.
/// Why:
///     Only the folder that was prepared is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectId } from './identity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
/// Import the text type of the operating system.
/// What:
///     `OsStr` is borrowed text as the operating system holds it,
/// the sibling of `str`.
/// Why:
///     A file name comes in this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string.
/// ```
use std::ffi::OsStr;
/// Import the path types.
/// What:
///     `Path` is borrowed and `PathBuf` is owned.
/// Why:
///     The private slot stands beside the recorded one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     Remove the private slot folder the way the fresh comparison clone's recovery does:
///     after the root handler has ended its record of the slot,
///     only the folder that was prepared,
///     and only while it holds nothing but the pointer written for it.
///     `&dyn Fn(&str) -> bool` is a borrowed function,
///     here the wait for the handler.
/// Why:
///     A folder removed while the handler still holds its identity is refused when it is made again,
///     and a person's entry in it is not this program's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putThePrivateSlotFolderAway(privatePath, identity, record, recordEnded): void
/// ```
///
/// # Errors
/// The handler still holds its record of the slot,
/// the record names no checkout,
/// or the folder cannot be examined or removed.
pub(super) fn put_the_private_slot_folder_away(
    private_path: &Path,
    identity: &ObjectId,
    record: &BindingRecord,
    record_ended: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
    // `.parent()` and `.file_name()` answer `Option`s; a pair of them is taken apart at once.
    let (Some(worktrees_parent), Some(private_slot)) = (
        private_path.parent(),
        private_path.file_name().and_then(OsStr::to_str),
    ) else {
        return Err(String::from("the private proof slot names no folder"));
    };
    // The checkout is the folder holding the repository's `.git`.
    let repository: Option<PathBuf> = record.repository_path();
    let Some(checkout) = repository.as_deref().and_then(Path::parent) else {
        return Err(String::from("the record names no checkout folder"));
    };
    // `!` is "not": the folder stays while the handler holds its record.
    if !record_ended(private_slot) {
        return Err(format!(
            "the root handler still holds its record of the private proof slot {}, so the folder stays for the next pass",
            private_path.display()
        ));
    }
    // `.as_str()` lends the pointer's text to the remover, which compares the file with it.
    let pointer: String = the_recovery_pointer(checkout, private_slot);
    return remove_the_recovery_slot(
        worktrees_parent,
        private_slot,
        identity,
        pointer.as_str(),
    );
}

/// What:
///     Unmount the clone from its private slot when an earlier pass left it mounted there.
///     `Result<(), String>` is "nothing,
///     or the text of a refusal";
///     `()` is the empty value,
///     like `void`.
/// Why:
///     A service that dies between the mount and the unmount leaves the mount standing.
///     Unmounting loses nothing:
///     the clone keeps every file,
///     and the proof that follows mounts it again and compares the whole tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountWhatADeadPassLeft(commonDir, record, slotPath, privateSlot, device): void
/// ```
///
/// # Errors
/// The mounts cannot be read,
/// or the clone cannot be unmounted,
/// which keeps the clone.
pub(super) fn unmount_what_a_dead_pass_left(
    common_dir: &Path,
    record: &BindingRecord,
    slot_path: &Path,
    private_slot: &str,
    device: &OpenedDevice,
) -> Result<(), String> {
    // `.parent()` answers the folder holding the slot, as `Some`, or `None` for a root path.
    // `let Some(x) = y else { ... }` takes the value out, or leaves through the block.
    let Some(worktrees_parent) = slot_path.parent() else {
        return Err(String::from("the slot path has no parent folder"));
    };
    // `.join(...)` appends one name to a path and answers a new owned path.
    let private_path: PathBuf = worktrees_parent.join(private_slot);
    // What:     `the_mount_at` answers `Some` when this clone is mounted at that folder.
    //           `.is_none()` is true for "no such mount".
    // Why:      With no mount there is nothing to do, the usual case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theMountAt(privatePath, record.cloneDataset) === undefined) return;
    // ```
    if the_mount_at(private_path.as_path(), record.clone_dataset.as_str())?.is_none() {
        // `Ok(())` is the success variant holding nothing.
        return Ok(());
    }
    // A `git worktree add` run since the death may have named the slot back; the handler reads this name.
    device.set_clone_slot(record.clone_dataset.as_str(), private_slot)?;
    // `match` takes each variant of the answer apart; `_lines` is log text nobody here prints.
    return match unmount_a_recorded_clone(common_dir, private_path.as_path(), record, device) {
        Ok((AddedCloneUnmount::Unmounted, _lines)) => Ok(()),
        Ok((AddedCloneUnmount::HeldByAnotherNamespace, _lines)) => Err(format!(
            "another mount namespace holds the clone `{}` at `{}`, where an earlier pass left it mounted. Ways forward: end the process that holds it, then run the command again",
            record.clone_dataset,
            private_path.display()
        )),
        Err(refusal) => Err(refusal.message),
    };
}
