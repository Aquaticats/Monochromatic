//! What:
//!  Removing a recovery slot folder after the handler served its unmount,
//!  and waiting for the handler's slot record to end first.
//! Why:
//!  The handler ends a slot's identity record after an unmount root served,
//!  so the folder can go only after that unmount and only while it holds nothing but the pointer this program wrote.
//!  A folder whose identity differs or that holds another entry is kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeTheRecoverySlot(parent, tempSlot, folder, pointer);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    SLOT_IDENTITY_STORE_PATH,
    SlotIdentityStore,
    StoreRefusal,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::mount_request_wait::{
    MOUNT_REQUEST_POLL_INTERVAL,
    PROVISIONAL_MOUNT_REQUEST_DEADLINE,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::ffi::OsStr;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// The pointer text one recovery slot holds for the handler.
pub(super) fn the_recovery_pointer(
    checkout: &Path,
    temp_slot: &str,
) -> String {
    return format!(
        "gitdir: {}/.git/worktrees/{temp_slot}\n",
        checkout.display()
    );
}

/// The held identity of the recovery slot folder.
pub(super) fn recovery_slot_folder_identity(
    temp_path: &Path,
) -> Result<ObjectId, String> {
    let folder: std::fs::File = match open_root(temp_path) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be opened ({error})",
                temp_path.display()
            ));
        }
    };
    return match identity_of(&folder) {
        Ok(found) => Ok(found),
        Err(error) => Err(format!(
            "the recovery slot {} cannot be identified ({error})",
            temp_path.display()
        )),
    };
}

/// Whether the handler's identity record for this recovery slot has ended.
fn handler_slot_record_ended(temp_slot: &str) -> bool {
    let store = match SlotIdentityStore::open(Path::new(SLOT_IDENTITY_STORE_PATH)) {
        Ok(store) => store,
        Err(StoreRefusal::Missing {
            ..
        }) => return true,
        Err(_unreadable) => return false,
    };
    return match store.slot(temp_slot) {
        Err(StoreRefusal::NoSlotRecord {
            ..
        }) => true,
        _other => false,
    };
}

/// Wait for the handler to finish ending its slot record after a served unmount.
/// The pause holds this command's own thread on the synchronous recovery route;
/// the ceiling ends it and the end of the handler's record ends it.
pub(super) fn wait_for_the_handler_slot_record_to_end(temp_slot: &str) -> bool {
    let started: Instant = Instant::now();
    while started.elapsed() < PROVISIONAL_MOUNT_REQUEST_DEADLINE {
        if handler_slot_record_ended(temp_slot) {
            return true;
        }
        let left: Duration = PROVISIONAL_MOUNT_REQUEST_DEADLINE.saturating_sub(started.elapsed());
        std::thread::sleep(MOUNT_REQUEST_POLL_INTERVAL.min(left));
    }
    return handler_slot_record_ended(temp_slot);
}

/// What:
///  Remove the recovery slot folder when it is the recorded folder and holds only the pointer this program wrote.
/// Why:
///  A swapped folder or one holding another entry is kept,
///  so nothing a person put there is deleted.
///  The folder and its names are reached through held descriptors.
pub(super) fn remove_the_recovery_slot(
    worktrees_parent: &Path,
    temp_slot: &str,
    expected_folder: &ObjectId,
    pointer: &str,
) -> Result<(), String> {
    let parent: std::fs::File = match open_root(worktrees_parent) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the worktrees folder {} cannot be opened ({error})",
                worktrees_parent.display()
            ));
        }
    };
    let folder: std::fs::File = match open_directory_at(&parent, OsStr::new(temp_slot)) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be opened ({error})",
                worktrees_parent.join(temp_slot).display()
            ));
        }
    };
    let live: ObjectId = match identity_of(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be identified ({error})",
                worktrees_parent.join(temp_slot).display()
            ));
        }
    };
    if &live != expected_folder {
        return Ok(());
    }
    let names: Vec<std::ffi::OsString> = match entry_names(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the recovery slot {} cannot be listed ({error})",
                worktrees_parent.join(temp_slot).display()
            ));
        }
    };
    let only_git = match names.first() {
        Some(name) => name.as_os_str() == OsStr::new(".git"),
        None => false,
    };
    if names.len() != 1 || !only_git {
        return Ok(());
    }
    let existing: Vec<u8> = match read_plain_file_at(&folder, Path::new(".git"), GIT_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the recovery slot's .git {} cannot be read ({error})",
                worktrees_parent.join(temp_slot).display()
            ));
        }
    };
    if existing != pointer.as_bytes() {
        return Ok(());
    }
    if let Err(error) = remove_at(&folder, OsStr::new(".git"), false) {
        return Err(format!(
            "the recovery slot's .git {} cannot be removed ({error})",
            worktrees_parent.join(temp_slot).display()
        ));
    }
    match remove_at(&parent, OsStr::new(temp_slot), true) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!(
                "the empty recovery slot {} cannot be removed ({error})",
                worktrees_parent.join(temp_slot).display()
            ));
        }
        _ => {}
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_recovery_slot_cleanup_tests.rs"]
mod tests;
