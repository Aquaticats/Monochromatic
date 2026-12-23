//! What:
//!  Setting up the private recovery slot and removing the second clone a recovery made.
//! Why:
//!  The root handler mounts a clone at a slot whose underlay holds this checkout's pointer,
//!  so the recovery keeps one private slot and removes the second clone on every path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! cleanUpCompareClone(home, slot, commonDir, worktreesParent, device);
//! ```

use super::add_proof_compare_clone_record::{
    compare_clone_name,
    read_compare_clone,
};
use super::add_proof_recovery_slot_cleanup::{
    recovery_slot_folder_identity,
    remove_the_recovery_slot,
    the_recovery_pointer,
    wait_for_the_handler_slot_record_to_end,
};
use super::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_clone_at,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// Remove the second clone a compare-clone record names,
/// if it still stands.
///
/// # Errors
/// The second clone's identity does not match,
/// the handler refuses its unmount,
/// or the pool refuses its destroy.
pub(crate) fn clean_up_compare_clone(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    worktrees_parent: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    let Some(pending) = read_compare_clone(
        home,
        slot,
        &record.nonce,
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
    )? else {
        return Ok(());
    };
    let temp_slot_path: PathBuf = worktrees_parent.join(pending.temp_slot.as_str());
    let mut unmount_was_served: bool = false;
    let live = match device.identity_of(pending.clone.as_str()) {
        Ok(identity) => Some(identity),
        Err(reason)
            if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
        {
            None
        }
        Err(reason) => return Err(reason),
    };
    if let Some(identity) = live {
        let origin: Option<String> = device.origin_of(pending.clone.as_str())?;
        if origin.as_deref() != Some(pending.snapshot.as_str()) {
            return Err(format!(
                "the dataset {} is not a clone of `{}`, so nothing destroys it",
                pending.clone, pending.snapshot
            ));
        }
        let mounted: bool = {
            let found = the_mount_at(temp_slot_path.as_path(), pending.clone.as_str())?;
            found.is_some()
        };
        if mounted {
            let answer: AddedCloneUnmount = unmount_a_clone_at(
                common_dir,
                temp_slot_path.as_path(),
                pending.clone.as_str(),
                identity.guid,
            )?;
            if answer == AddedCloneUnmount::HeldByAnotherNamespace {
                return Err(format!(
                    "another mount namespace holds the fresh clone `{}` so it cannot be unmounted",
                    pending.clone
                ));
            }
            unmount_was_served = true;
        }
        device.destroy_the_clone_with_or_without_recorded_identity(
            pending.clone.as_str(),
            Some((identity.guid, identity.createtxg)),
            pending.snapshot.as_str(),
        )?;
    }
    let path: PathBuf = home.join(compare_clone_name(slot));
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "the compare-clone record {} cannot be removed ({error})",
                path.display()
            ));
        }
    }
    if unmount_was_served && wait_for_the_handler_slot_record_to_end(pending.temp_slot.as_str()) {
        let checkout: PathBuf = match record.repository_path() {
            Some(found) => match found.parent() {
                Some(parent) => parent.to_path_buf(),
                None => return Err(String::from("the record names no checkout folder")),
            },
            None => return Err(String::from("the record names no checkout folder")),
        };
        let pointer: String = the_recovery_pointer(checkout.as_path(), pending.temp_slot.as_str());
        remove_the_recovery_slot(
            worktrees_parent,
            pending.temp_slot.as_str(),
            &pending.folder,
            pointer.as_str(),
        )?;
    }
    return Ok(());
}

/// Ensure the private slot folder and its Git pointer exist for the root handler.
pub(crate) fn prepare_the_recovery_slot(
    record: &BindingRecord,
    slot_path: &Path,
    temp_slot: &str,
) -> Result<(PathBuf, crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId), String> {
    let worktrees_parent: PathBuf = match slot_path.parent() {
        Some(parent) => parent.to_path_buf(),
        None => return Err(String::from("the slot path has no parent folder")),
    };
    let temp_path: PathBuf = worktrees_parent.join(temp_slot);
    match std::fs::symlink_metadata(temp_path.as_path()) {
        Ok(metadata) => {
            if !metadata.is_dir() {
                return Err(format!(
                    "the recovery slot {} is not a folder",
                    temp_path.display()
                ));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Err(failure) = std::fs::create_dir(temp_path.as_path()) {
                return Err(format!(
                    "the recovery slot {} cannot be made ({failure})",
                    temp_path.display()
                ));
            }
            let _mode: std::io::Result<()> =
                std::fs::set_permissions(temp_path.as_path(), std::fs::Permissions::from_mode(0o755));
        }
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be examined ({error})",
                temp_path.display()
            ));
        }
    }
    let common: PathBuf = match record.repository_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no repository path")),
    };
    let checkout: PathBuf = match common.parent() {
        Some(parent) => parent.to_path_buf(),
        None => return Err(String::from("the repository path has no parent folder")),
    };
    let pointer_path: PathBuf = temp_path.join(".git");
    let pointer: String = the_recovery_pointer(checkout.as_path(), temp_slot);
    match std::fs::symlink_metadata(pointer_path.as_path()) {
        Ok(metadata) => {
            if !metadata.is_file() {
                return Err(format!(
                    "the recovery slot's .git {} is not one regular pointer file",
                    pointer_path.display()
                ));
            }
            let existing: Vec<u8> = match read_plain_file(pointer_path.as_path(), GIT_FILE_LIMIT) {
                Ok(found) => found,
                Err(failure) => {
                    return Err(format!(
                        "the recovery slot's .git {} cannot be read ({failure})",
                        pointer_path.display()
                    ));
                }
            };
            if existing != pointer.as_bytes() {
                return Err(format!(
                    "the recovery slot's .git {} names another registration",
                    pointer_path.display()
                ));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Err(failure) = std::fs::write(pointer_path.as_path(), pointer.as_bytes()) {
                return Err(format!(
                    "the recovery slot's .git {} cannot be written ({failure})",
                    pointer_path.display()
                ));
            }
            let _mode: std::io::Result<()> =
                std::fs::set_permissions(pointer_path.as_path(), std::fs::Permissions::from_mode(0o644));
        }
        Err(error) => {
            return Err(format!(
                "the recovery slot's .git {} cannot be examined ({error})",
                pointer_path.display()
            ));
        }
    }
    let identity = recovery_slot_folder_identity(temp_path.as_path())?;
    return Ok((temp_path, identity));
}
