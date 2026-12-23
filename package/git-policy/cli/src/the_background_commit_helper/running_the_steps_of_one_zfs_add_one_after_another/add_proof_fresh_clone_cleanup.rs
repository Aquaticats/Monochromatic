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

use super::add_proof_recovery_slot_cleanup::{
    recovery_slot_folder_identity,
    the_recovery_pointer,
};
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
