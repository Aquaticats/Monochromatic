//! What:
//!  Finishing the exchange of an unfinished ZFS add whose restore already ran:
//!  the pointer the trash prepared,
//!  the private index made whole,
//!  the one swap,
//!  the check of the result,
//!  the binding's filled phase,
//!  and the trash hand-over.
//! Why:
//!  The last steps of the fill already proved the written tree;
//!  a command killed after the trash entry was prepared,
//!  or after the swap itself,
//!  leaves only this work to a later wrapper command.
//!  `unfinished_add_recovery.rs` chooses this path from the records,
//!  and this file is the order those last steps take.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await finishTheUnfinishedAdd(common, homePath, slot, record, realGit, overlay);
//! ```

use super::add_proof_kept_path::remove_kept_path;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_check::check_the_filled_worktree;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::hand_over_to_the_service;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange::exchange_the_git_entry;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_preparation::prepare_the_exchange;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    publish_the_private_index,
    published_stands,
    the_publication_ran,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The pointer bytes the record saved.
fn saved_pointer(record: &BindingRecord) -> Result<&[u8], String> {
    return match record.pointer.as_deref() {
        Some(pointer) if !pointer.is_empty() => Ok(pointer),
        _missing => Err(String::from(
            "the record holds no saved pointer bytes, so the exchange cannot be finished",
        )),
    };
}

/// The trash the clone still holds,
/// when one stands.
fn the_trash(slot_path: &Path) -> Result<Option<TrashManifest>, String> {
    return super::add_fill_leave_outs::the_trash_of_a_filled_clone(slot_path);
}

/// Whether the fill reached the point where only the exchange is left.
pub(super) fn fill_is_ready_to_exchange(record: &BindingRecord) -> bool {
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    let Some(admin_path) = record.registration_path() else {
        return false;
    };
    let mounted: bool = record.phase == Phase::Mounted
        || (record.phase == Phase::Cloned
            && matches!(
                super::add_proof_unmounted_clone::the_clone_is_mounted(slot_path.as_path(), record,),
                Ok(true)
            ));
    if !mounted || record.pointer.is_none() {
        return false;
    }
    let git_entry: PathBuf = slot_path.join(".git");
    if !git_entry.is_file() && !git_entry.is_dir() {
        return false;
    }
    return exchange_was_prepared(slot_path.as_path(), admin_path.as_path());
}

/// A saved pointer entry or public index means the working files are finished.
/// Both ordinary recovery and another add must avoid repeating the restore.
pub(super) fn exchange_was_prepared(
    slot_path: &Path,
    admin_path: &Path,
) -> bool {
    let prepared: bool = match the_trash(slot_path) {
        Ok(Some(manifest)) => manifest.copied_git.is_some(),
        _prepared_nothing => false,
    };
    return prepared || the_publication_ran(admin_path);
}

/// Write the binding's filled phase,
/// record the clone for automatic removal,
/// and hand the trash over.
fn remember_the_worktree(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    slot_path: &Path,
    record: &mut BindingRecord,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    manifest: Option<TrashManifest>,
) -> Result<(), String> {
    let home: std::fs::File = match open_or_create_home(common_dir) {
        Ok(home) => home,
        Err(error) => {
            return Err(format!(
                "the wrapper's record folder {} cannot be opened ({error})",
                home_path.display()
            ));
        }
    };
    remove_capture(home_path, slot);
    remove_kept_path(home_path, slot);
    if let Some(found) = manifest {
        let trash: PendingTrash = PendingTrash {
            destination: slot_path.to_path_buf(),
            common_dir: common_dir.to_path_buf(),
            manifest: found,
            taken_over: 0,
            quiet: false,
        };
        let context: GitContext = GitContext {
            real_git: real_git.to_path_buf(),
            overlay: overlay.to_vec(),
            global_prefix: Vec::new(),
            common_dir: Some(common_dir.to_path_buf()),
            step_record: crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::nothing(),
        };
        let mut ignored: Vec<u8> = Vec::new();
        let _handed: Result<(), String> = hand_over_to_the_service(&context, &trash, &mut ignored);
    }
    record.phase = Phase::Filled;
    if let Err(error) = write_binding(&home, slot, record) {
        return Err(format!(
            "the finished add's record cannot be written ({error})"
        ));
    }
    let _recorded: Result<(), String> =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record_clone(
            common_dir,
            slot_path,
            record,
        );
    return Ok(());
}

/// What:
///  Finish the exchange or the check of a filled worktree an unfinished add left.
/// Why:
///  A worktree whose `.git` is already the saved pointer needs only its check and records;
///  one whose `.git` is still the copied directory and whose trash prepared its pointer entry
///  needs the private index published,
///  the one swap,
///  the check and the records.
///
/// # Errors
/// The record names no pointer or registration,
/// the slot's `.git` is neither the pointer nor the copied directory,
/// the fill was not prepared,
/// the index cannot be published,
/// the exchange or the check refused,
/// or the record cannot be written.
pub(super) fn finish_the_unfinished_add(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
) -> Result<(), String> {
    let pointer: Vec<u8> = saved_pointer(record)?.to_vec();
    let slot_path: std::path::PathBuf = match record.slot_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no slot path")),
    };
    let admin_path: std::path::PathBuf = match record.registration_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no registration")),
    };
    let git_entry: std::path::PathBuf = slot_path.join(".git");
    let metadata: std::fs::Metadata = match std::fs::symlink_metadata(git_entry.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the slot's .git {} cannot be examined ({error})",
                git_entry.display()
            ));
        }
    };
    let mut manifest: Option<TrashManifest> = the_trash(slot_path.as_path())?;
    if metadata.is_dir() {
        let Some(found) = manifest.take() else {
            return Err(String::from(
                "the slot holds the copied Git administration and its trash cannot be read, so the exchange cannot finish",
            ));
        };
        if found.copied_git.is_none() {
            return Err(String::from(
                "the slot holds the copied Git administration and its trash prepared no pointer entry, so the exchange cannot finish",
            ));
        }
        let prepared = prepare_the_exchange(slot_path.as_path(), pointer.as_slice(), Some(found))?;
        let admin: std::fs::File = match open_root(admin_path.as_path()) {
            Ok(open) => open,
            Err(error) => {
                return Err(format!(
                    "the registration {} cannot be opened ({error})",
                    admin_path.display()
                ));
            }
        };
        if !published_stands(admin_path.as_path()) {
            publish_the_private_index(&admin, admin_path.as_path())?;
        }
        exchange_the_git_entry(slot_path.as_path(), &prepared)?;
        manifest = Some(prepared.manifest);
    } else if !metadata.is_file() {
        return Err(format!(
            "the slot's .git {} is neither the saved pointer nor the copied Git administration",
            git_entry.display()
        ));
    }
    check_the_filled_worktree(
        slot_path.as_path(),
        admin_path.as_path(),
        common_dir,
        pointer.as_slice(),
    )?;
    let mut finished: BindingRecord = record.clone();
    return remember_the_worktree(
        common_dir,
        home_path,
        slot,
        slot_path.as_path(),
        &mut finished,
        real_git,
        overlay,
        manifest,
    );
}
