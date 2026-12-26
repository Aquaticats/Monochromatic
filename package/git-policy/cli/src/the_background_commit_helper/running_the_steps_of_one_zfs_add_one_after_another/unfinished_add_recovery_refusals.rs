//! What:
//!  The two refusals of a command that would work in a folder settling an unfinished add can take away:
//!  one names a registration a rollback removes,
//!  the other stands beside a copied Git administration no record could settle.
//! Why:
//!  Git run in either place would write where the next step deletes,
//!  so the command ends with the folder's name and nothing is lost.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseASelectedRegistration(record, registrations, slot);
//! refuseACopiedAdministrationInTheSlots(targeted, own, aWorktreeList, addDestination, removalDestination);
//! ```

use super::unfinished_add_recovery_slots::{
    a_command_names_the_slot,
    canonical_or_itself,
    the_slot_path,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::{
    Path,
    PathBuf,
};

/// Refuse a command that names a registration recovery may remove.
pub(super) fn refuse_a_selected_registration(
    record: &BindingRecord,
    registrations: &[PathBuf],
    slot: &str,
) -> Result<(), String> {
    if let Some(registration) = record.registration_path()
        && registrations.contains(&canonical_or_itself(&registration))
    {
        return Err(format!(
            "the command selected {} for unfinished worktree `{slot}`. Its registration can be removed during recovery. Finish or remove that worktree from the main checkout before using the registration",
            registration.display()
        ));
    }
    return Ok(());
}

/// Refuse a command beside a slot whose copied Git administration stands and whose record could not settle it.
pub(super) fn refuse_a_copied_administration_in_the_slots(
    targeted: &[(PathBuf, PathBuf)],
    own: &[PathBuf],
    a_worktree_list: bool,
    direct_add_destination: Option<&Path>,
    direct_removal_destination: Option<&Path>,
) -> Result<(), String> {
    for slot_path in targeted.iter().map(the_slot_path) {
        if own.contains(&slot_path.to_path_buf()) {
            continue;
        }
        // The add, a removal, and a worktree listing are never stopped by the copied-administration check.
        if a_worktree_list
            || a_command_names_the_slot(
                slot_path,
                [direct_add_destination, direct_removal_destination],
            )
        {
            continue;
        }
        let git_entry: PathBuf = slot_path.join(".git");
        let unsafe_entry: bool = match std::fs::symlink_metadata(git_entry.as_path()) {
            Ok(metadata) => !metadata.is_file(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => {
                return Err(format!(
                    "the slot `{}` `.git` entry {} cannot be examined ({error}), so this command did not run there",
                    slot_path.display(),
                    git_entry.display()
                ));
            }
        };
        if unsafe_entry {
            return Err(format!(
                "the slot `{}` holds a copied Git administration at {} that this command could not settle from its record, so this command did not run there",
                slot_path.display(),
                git_entry.display()
            ));
        }
    }
    return Ok(());
}
