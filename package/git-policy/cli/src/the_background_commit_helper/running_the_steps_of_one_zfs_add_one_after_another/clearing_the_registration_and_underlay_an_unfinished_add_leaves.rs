//! What:
//!  Removing the pointer,
//!  the add's own registration (or one already gone),
//!  and its empty underlay folder,
//!  for a rollback whose record names no clone GUID.
//! Why:
//!  The add recorded the registration's identity before any clone was made,
//!  so a rollback with no clone clears that registration only when the folder is the one recorded,
//!  and clears the pointer and an underlay whose identity the record proves,
//!  so no slot stays half-cleared and nothing another author made is touched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await clearWhatIsLeft(commonDir, slotPath, record);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_recipe::{
    NoSeams,
    clear_registration,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_removals::ToClear;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Remove the pointer and registration when the registration directory itself is gone,
/// and the empty underlay folder whose identity the record holds.
pub(super) fn clear_what_is_left(
    common_dir: &Path,
    slot_path: &Path,
    record: &BindingRecord,
) -> Result<(), String> {
    let Some(slot_name) = slot_path.file_name() else {
        return Err(String::from("the slot path names no last component"));
    };
    let Some(slot_parent_path) = slot_path.parent() else {
        return Err(String::from("the slot path names no parent folder"));
    };
    let Some(registration) = record.registration_path() else {
        return Ok(());
    };
    let Some(registration_name) = registration.file_name() else {
        return Ok(());
    };
    // What: a registration that still stands is removed only when it is the one the record identified.
    // Why:  a rollback with no clone GUID has no destruction proof to release a lock through,
    //  and the accessible folder is the record's own only when its inode and birth time match.
    if registration.is_dir() {
        let Some(recorded) = record.registration_identity else {
            return Err(format!(
                "the registration {} still stands and the record names no identity for it, so nothing removes it",
                registration.display()
            ));
        };
        let opened: std::fs::File = match std::fs::File::open(registration.as_path()) {
            Ok(opened) => opened,
            Err(error) => {
                return Err(format!(
                    "the registration {} cannot be opened ({error}), so nothing removes it",
                    registration.display()
                ));
            }
        };
        let live = match identity_of(&opened) {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the registration {} cannot be identified ({error}), so nothing removes it",
                    registration.display()
                ));
            }
        };
        if live.inode != recorded.inode() || live.birth != recorded.birth() {
            return Err(format!(
                "the registration {} answers another folder than the record names, so nothing removes it",
                registration.display()
            ));
        }
    }
    let slot_parent: std::fs::File = match std::fs::File::open(slot_parent_path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the slot's parent {} cannot be opened ({error})",
                slot_parent_path.display()
            ));
        }
    };
    let worktrees_path: PathBuf = common_dir.join("worktrees");
    let worktrees_parent: std::fs::File = match std::fs::File::open(worktrees_path.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "Git's worktrees folder {} cannot be opened ({error})",
                worktrees_path.display()
            ));
        }
    };
    let to: ToClear<'_> = ToClear {
        slot_parent: &slot_parent,
        slot_pointer_name: slot_name,
        slot: slot_path,
        worktrees_parent: &worktrees_parent,
        registration_name,
        registration: registration.as_path(),
    };
    if let Err(refusal) = clear_registration(&to, &mut NoSeams) {
        return Err(refusal.message());
    }
    let folder: std::fs::File = match open_directory_at(&slot_parent, slot_name) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the underlay folder {} cannot be opened ({error})",
                slot_path.display()
            ));
        }
    };
    let live = match identity_of(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the underlay folder {} cannot be identified ({error})",
                slot_path.display()
            ));
        }
    };
    if let Some(recorded) = record.slot_identity
        && (live.inode != recorded.inode() || live.birth != recorded.birth())
    {
        return Ok(());
    }
    let entries: Vec<OsString> = match entry_names(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the underlay folder {} cannot be listed ({error})",
                slot_path.display()
            ));
        }
    };
    if entries.is_empty()
        && let Err(error) = remove_at(&slot_parent, slot_name, true)
    {
        return Err(format!(
            "the empty underlay folder {} cannot be removed ({error})",
            slot_path.display()
        ));
    }
    return Ok(());
}
