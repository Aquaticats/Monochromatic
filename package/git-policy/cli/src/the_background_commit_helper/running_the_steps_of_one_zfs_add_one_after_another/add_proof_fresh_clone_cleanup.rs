//! What:
//!  Setting up the private recovery slot and removing the second clone a recovery made.
//! Why:
//!  The root handler mounts a clone at a slot whose underlay holds this checkout's pointer,
//!  so the recovery keeps one private slot and refuses foreign entries before any mount covers them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! prepareTheRecoverySlot(record, cloneRoot, tempSlot);
//! ```

use super::add_proof_recovery_slot_cleanup::{
    recovery_slot_folder_identity,
    the_recovery_pointer,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    remove_at,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::SHARED_PATHS_NAMED;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::{
    is_a_staging_name_for,
    write_exclusive_synced_with_mode,
};
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The pointer file's name inside one worktree folder.
const GIT_POINTER_NAME: &str = ".git";

/// The permission bits of the pointer file inside the recovery slot.
const RECOVERY_POINTER_MODE: u32 = 0o644;

/// The permission bits of the recovery slot folder.
const RECOVERY_SLOT_MODE: u32 = 0o755;

/// Refuse a recovery slot folder that holds an entry this comparison did not leave there.
fn refuse_foreign_entries(
    temp_path: &Path,
    record: &BindingRecord,
    foreign: &[std::ffi::OsString],
) -> String {
    let mut listed: Vec<String> = Vec::new();
    for name in foreign.iter().take(SHARED_PATHS_NAMED) {
        listed.push(format!("`{}`", name.to_string_lossy()));
    }
    let mut text: String = listed.join(", ");
    if foreign.len() > SHARED_PATHS_NAMED {
        text.push_str(format!(", and {} more", foreign.len() - SHARED_PATHS_NAMED).as_str());
    }
    return format!(
        "the recovery slot {} holds {text}, which this comparison did not leave there (it leaves only its own `.git` pointer), so the clone {} was not mounted over them. Nothing was mounted, overwritten or removed: the folder and everything in it, the comparison clone and its records stay as they are. Ways forward: move those entries out of the folder, then run the command again at that slot",
        temp_path.display(),
        record.clone_dataset
    );
}

/// What:
///  Ensure the private slot folder and its Git pointer exist for the root handler.
/// Why:
///  A killed pointer write must leave either the complete pointer or nothing an earlier writer left,
///  and a folder holding a person's entry receives no mount over it.
///
/// # Errors
/// The recovery slot cannot be made or opened,
/// it holds an entry this comparison did not leave there,
/// its `.git` names another registration,
/// or its pointer cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = openFolder(tempPath);
/// refuseForeign(entryNames(folder));
/// removeOwnStagedFiles(folder);
/// completeOrWriteThePointer(folder, expectedPointer);
/// return { path: tempPath, identity: identityOf(folder) };
/// ```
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
    let common: PathBuf = match record.repository_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no repository path")),
    };
    let checkout: PathBuf = match common.parent() {
        Some(parent) => parent.to_path_buf(),
        None => return Err(String::from("the repository path has no parent folder")),
    };
    let pointer: String = the_recovery_pointer(checkout.as_path(), temp_slot);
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
            let _mode: std::io::Result<()> = std::fs::set_permissions(
                temp_path.as_path(),
                std::fs::Permissions::from_mode(RECOVERY_SLOT_MODE),
            );
        }
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be examined ({error})",
                temp_path.display()
            ));
        }
    }
    let folder: std::fs::File = match open_folder(temp_path.as_path()) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be opened without following a link ({error}), so no clone was mounted over it and nothing in the folder was changed",
                temp_path.display()
            ));
        }
    };
    let names: Vec<std::ffi::OsString> = match entry_names(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be listed ({error}), so no clone was mounted over it and nothing in the folder was changed",
                temp_path.display()
            ));
        }
    };
    let mut foreign: Vec<std::ffi::OsString> = Vec::new();
    let mut own_staging: Vec<std::ffi::OsString> = Vec::new();
    for name in names.iter() {
        if name.as_os_str() == OsStr::new(GIT_POINTER_NAME) {
            continue;
        }
        let is_our_staging: bool = match name.to_str() {
            Some(text) => is_a_staging_name_for(text, GIT_POINTER_NAME),
            None => false,
        };
        if is_our_staging
            && let Ok(metadata) = entry_metadata_at(&folder, name.as_os_str())
            && metadata.is_file()
            && let Ok(found) =
                read_plain_file_at(&folder, Path::new(name.as_os_str()), GIT_FILE_LIMIT)
            && pointer.as_bytes().starts_with(found.as_slice())
        {
            own_staging.push(name.clone());
        } else {
            foreign.push(name.clone());
        }
    }
    if !foreign.is_empty() {
        return Err(refuse_foreign_entries(
            temp_path.as_path(),
            record,
            foreign.as_slice(),
        ));
    }
    for name in own_staging.iter() {
        if let Err(error) =
            remove_at(&folder, name.as_os_str(), false)
        {
            return Err(format!(
                "the recovery slot's staging file {} cannot be removed ({error})",
                temp_path.join(name).display()
            ));
        }
    }
    let pointer_path: PathBuf = temp_path.join(GIT_POINTER_NAME);
    let existing: Option<Vec<u8>> =
        match entry_metadata_at(&folder, OsStr::new(GIT_POINTER_NAME)) {
            Ok(metadata) => {
                if !metadata.is_file() {
                    return Err(format!(
                        "the recovery slot's .git {} is not one regular pointer file",
                        pointer_path.display()
                    ));
                }
                match read_plain_file_at(&folder, Path::new(GIT_POINTER_NAME), GIT_FILE_LIMIT) {
                    Ok(found) => Some(found),
                    Err(failure) => {
                        return Err(format!(
                            "the recovery slot's .git {} cannot be read ({failure})",
                            pointer_path.display()
                        ));
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(format!(
                    "the recovery slot's .git {} cannot be examined ({error})",
                    pointer_path.display()
                ));
            }
        };
    let needs_writing: bool = match existing.as_deref() {
        Some(found) if found == pointer.as_bytes() => false,
        // What: a shorter prefix is a kill during an earlier plain write that truncated the file.
        Some(found) if pointer.as_bytes().starts_with(found) => {
            if let Err(error) = remove_at(&folder, OsStr::new(GIT_POINTER_NAME), false) {
                return Err(format!(
                    "the recovery slot's unfinished .git {} cannot be removed ({error})",
                    pointer_path.display()
                ));
            }
            true
        }
        Some(_other) => {
            return Err(format!(
                "the recovery slot's .git {} names another registration",
                pointer_path.display()
            ));
        }
        None => true,
    };
    if needs_writing
        && let Err(failure) = write_exclusive_synced_with_mode(
            pointer_path.as_path(),
            pointer.as_bytes(),
            RECOVERY_POINTER_MODE,
        )
    {
        return Err(format!(
            "the recovery slot's .git {} cannot be written ({failure})",
            pointer_path.display()
        ));
    }
    let identity = recovery_slot_folder_identity(temp_path.as_path())?;
    return Ok((temp_path, identity));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_fresh_clone_cleanup_tests.rs"]
mod tests;
