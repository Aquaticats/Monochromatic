//! What:
//!  Rolling an unfinished ZFS add back:
//!  unmount the clone when it stands at the slot,
//!  destroy the clone and its origin snapshot by the identities the record carries,
//!  clear the registration,
//!  its lock and the empty underlay,
//!  and remove the add's records last.
//! Why:
//!  Before the fill has prepared the exchange the worktree is not usable,
//!  and leaving it is the state that lets a later Git command commit into a copy.
//!  The add's own order destroys only what the record proves,
//!  and this file follows it so a kill at any step leaves a state the next command can finish.
//!  A registration already gone is no refusal:
//!  the records and an empty underlay still go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rollBackTheUnfinishedAdd(common, homePath, record, claim);
//! ```

use super::add_proof_objects::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};
use super::add_proof_retry::remove_settle_marker;
use crate::converting_the_main_checkout::single_owner_claim::OwnerClaim;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::CloneDestructionProof;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    open_or_create_home,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_recipe::{
    NoSeams,
    clear_registration,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_removals::{
    TheSubmodulesFolder,
    ToClear,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::{
    RegistrationSettle,
    SettleRequest,
    TheLiveSettle,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_removals::{
    RemovalsToMake,
    make_the_removals,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::SettlingStep;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The placeholder a record's removed plan would name,
/// which the steps here never read because no plan is removed.
fn placeholder_guid() -> DatasetGuid {
    return DatasetGuid::parse("0").expect("zero is a canonical decimal GUID");
}

/// The phase a record needs once its clone's live identity is known,
/// so the lock's proof can name a clone GUID the record carries.
fn record_the_live_clones_identity(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &mut BindingRecord,
    live: Option<(DatasetGuid, u64)>,
) -> Result<(), String> {
    let Some((guid, createtxg)) = live else {
        return Ok(());
    };
    if record.clone_guid == Some(guid) {
        return Ok(());
    }
    record.clone_guid = Some(guid);
    record.clone_createtxg = Some(createtxg);
    if record.phase == Phase::Snapshotted {
        record.phase = Phase::Cloned;
    }
    let home: std::fs::File = match open_or_create_home(common_dir) {
        Ok(home) => home,
        Err(error) => {
            return Err(format!(
                "the wrapper's record folder {} cannot be opened ({error})",
                home_path.display()
            ));
        }
    };
    return match write_binding(&home, slot, record) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the add's record cannot be written with the clone's identity ({error})"
        )),
    };
}

/// Remove the pointer and registration when the registration directory itself is gone,
/// and the empty underlay folder whose identity the record holds.
fn clear_what_is_left(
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
    if registration.is_dir() {
        return Ok(());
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
    if entries.is_empty() {
        if let Err(error) = remove_at(&slot_parent, slot_name, true) {
            return Err(format!(
                "the empty underlay folder {} cannot be removed ({error})",
                slot_path.display()
            ));
        }
    }
    return Ok(());
}

/// What:
///  Roll one unfinished add back and release its claim.
/// Why:
///  A clone destroyed and a snapshot destroyed prove the lock may go,
///  and the registration, the slot's pointer, the underlay and every record follow the order
///  the removal settle and the settling command already own.
///
/// # Errors
/// The clone is held by another mount namespace,
/// the pool refused a read or a destroy,
/// the registration is another's,
/// or a record cannot be removed.
pub(super) fn roll_back_the_unfinished_add(
    common_dir: &Path,
    home_path: &Path,
    binding_record: &BindingRecord,
    claim: &mut OwnerClaim,
) -> Result<(), String> {
    let mut record: BindingRecord = binding_record.clone();
    let slot: String = match record.slot_name() {
        Some(slot) => slot,
        None => return Err(String::from("the record names no slot name")),
    };
    let slot_path: PathBuf = match record.slot_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no slot path")),
    };
    let device: OpenedDevice = OpenedDevice::open()?;
    let mounted: bool = {
        let found = the_mount_at(slot_path.as_path(), record.clone_dataset.as_str())?;
        found.is_some()
    };
    let live_clone: Option<(DatasetGuid, u64)> =
        match device.identity_of(record.clone_dataset.as_str()) {
            Ok(identity) => Some((identity.guid, identity.createtxg)),
            Err(reason)
                if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
            {
                None
            }
            Err(reason) => return Err(reason),
        };
    record_the_live_clones_identity(
        common_dir,
        home_path,
        slot.as_str(),
        &mut record,
        live_clone,
    )?;
    if mounted {
        let (answer, _lines) =
            match unmount_a_recorded_clone(common_dir, slot_path.as_path(), &record, &device) {
                Ok(answer) => answer,
                Err(refusal) => return Err(refusal.message),
            };
        if answer == AddedCloneUnmount::HeldByAnotherNamespace {
            return Err(format!(
                "another mount namespace holds the clone `{}` so it cannot be unmounted without waiting",
                record.clone_dataset
            ));
        }
    }
    let recorded_pair: Option<(DatasetGuid, u64)> =
        match (record.clone_guid, record.clone_createtxg) {
            (Some(guid), Some(txg)) => Some((guid, txg)),
            _pair => None,
        };
    let clone_guid_for_proof: Option<DatasetGuid> = device
        .destroy_the_clone_with_or_without_recorded_identity(
            record.clone_dataset.as_str(),
            recorded_pair,
            record.origin_snapshot.as_str(),
        )?
        .or(record.clone_guid);
    if let (Some(guid), Some(txg)) = (
        record.origin_snapshot_guid,
        record.origin_snapshot_createtxg,
    ) {
        device.destroy_the_added_snapshot(
            record.pool.as_str(),
            record.origin_snapshot.as_str(),
            guid,
            txg,
        )?;
    }
    let registration: PathBuf = record.registration_path().unwrap_or_default();
    match (clone_guid_for_proof, registration.is_dir()) {
        (Some(guid), true) => {
            let proof: CloneDestructionProof = CloneDestructionProof::an_owed_clone(
                slot.as_str(),
                record.clone_dataset.as_str(),
                guid,
            );
            let opened: std::fs::File = match std::fs::File::open(registration.as_path()) {
                Ok(opened) => opened,
                Err(error) => {
                    return Err(format!(
                        "the registration {} cannot be opened ({error})",
                        registration.display()
                    ));
                }
            };
            let live = match identity_of(&opened) {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "the registration {} cannot be identified ({error})",
                        registration.display()
                    ));
                }
            };
            if let Some(recorded) = record.registration_identity
                && (live.inode != recorded.inode() || live.birth != recorded.birth())
            {
                return Err(format!(
                    "the registration {} answers another folder than the record names",
                    registration.display()
                ));
            }
            let admin: String = live.encode();
            let registration_name: Vec<u8> = match registration.file_name() {
                Some(name) => name.as_bytes().to_vec(),
                None => Vec::new(),
            };
            let request: SettleRequest<'_> = SettleRequest {
                common_dir,
                slot: slot.as_str(),
                slot_path: slot_path.as_path(),
                registration_id: registration_name.as_slice(),
                admin: admin.as_str(),
                slot_identity: record.slot_identity,
                proof: &proof,
                the_submodules_folder: TheSubmodulesFolder::Kept,
            };
            if let Err(stop) = TheLiveSettle.settle_the_registration(&request) {
                return Err(stop.message());
            }
        }
        _other => clear_what_is_left(common_dir, slot_path.as_path(), &record)?,
    }
    remove_capture(home_path, slot.as_str());
    remove_settle_marker(home_path, slot.as_str())?;
    let to: RemovalsToMake<'_> = RemovalsToMake {
        common_dir,
        slot: slot.as_str(),
        slot_path: slot_path.as_path(),
        registration: registration.as_path(),
        nonce: &record.nonce,
        clone_guid: clone_guid_for_proof.unwrap_or_else(placeholder_guid),
    };
    let steps: [SettlingStep; 4] = [
        SettlingStep::TheOriginInventory,
        SettlingStep::TheCloneInventory,
        SettlingStep::TheBinding,
        SettlingStep::TheClaim,
    ];
    if let Err(stop) = make_the_removals(&to, steps.as_slice(), claim) {
        return Err(stop.sentence());
    }
    return Ok(());
}
