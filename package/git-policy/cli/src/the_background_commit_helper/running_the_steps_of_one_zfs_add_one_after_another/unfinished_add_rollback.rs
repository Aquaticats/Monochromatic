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

use super::add_proof_kept_path::remove_kept_path;
/// Import the question whether a removal asked this thread to let go.
/// What:
///  `give_way_if_asked` answers a refusal when it did.
/// Why:
///  A removal a person typed wins over a try to settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveWayIfAsked } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked;
use super::add_proof_compare_clone_removal_cleanup::destroy_the_adds_origin_snapshot;
use super::add_proof_retry::remove_settle_marker;
use super::add_proof_objects::TheProofPlace;
use super::add_proof_untouched_clone::{
    AsItWasMade,
    unmount_a_clone_nobody_wrote_into,
};
use super::add_proof_shown_untouched::EveryEntry;
use super::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};
use super::add_proof_mount_request_back::cancel_a_pending_mount;
use super::add_proof_keep_tree_after_a_late_write::{
    MountTheCloneAtItsSlot,
    keep_the_tree_if_written_after_the_comparison,
};
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use super::clearing_the_registration_and_underlay_an_unfinished_add_leaves::clear_what_is_left;
use super::add_proof_unmounted_clone::the_record_names_an_unmounted_clone;
use super::unfinished_add_rollback_checks::{
    record_the_live_clones_identity,
    the_origin_snapshot_is_the_records,
    the_registration_is_the_records,
};
use super::unfinished_add_rollback_tree::keep_the_adds_tree;
use crate::converting_the_main_checkout::single_owner_claim::OwnerClaim;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::CloneDestructionProof;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_removals::TheSubmodulesFolder;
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

/// What:
///  The rollback's refusal for a clone another mount namespace keeps mounted.
/// Why:
///  Both places that unmount the clone refuse in the same words.
fn held_by_another_namespace(record: &BindingRecord) -> String {
    return format!(
        "another mount namespace holds the clone `{}` so it cannot be unmounted without waiting",
        record.clone_dataset
    );
}

/// What:
///  Roll one unfinished add back and release its claim.
/// Why:
///  A clone destroyed and a snapshot destroyed prove the lock may go,
///  and the registration,
///  the slot's pointer,
///  the underlay and every record follow the order the removal settle and the settling command already own.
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
    // What: the registration's identity is checked before any destroy.
    // Why:  a rollback with no clone GUID removes the registration only when it is this add's own folder,
    //  and a different folder stops the rollback before it changes anything.
    the_registration_is_the_records(&record)?;
    let device: OpenedDevice = OpenedDevice::open()?;
    let live_clone: Option<(DatasetGuid, u64)> =
        match device.identity_reading(record.clone_dataset.as_str()) {
            ObjectIdentityReading::Present(identity) => Some((identity.guid, identity.createtxg)),
            ObjectIdentityReading::Absent(_) => None,
            ObjectIdentityReading::Refused(reason) => return Err(reason),
        };
    let live_origin: Option<String> = match live_clone {
        Some(_present) => device.origin_of(record.clone_dataset.as_str())?,
        None => None,
    };
    record_the_live_clones_identity(
        common_dir,
        home_path,
        slot.as_str(),
        &mut record,
        live_clone,
        live_origin.as_deref(),
    )?;
    if live_clone.is_some() {
        the_origin_snapshot_is_the_records(&device, &record)?;
    }
    let recorded_pair: Option<(DatasetGuid, u64)> =
        match (record.clone_guid, record.clone_createtxg) {
            (Some(guid), Some(txg)) => Some((guid, txg)),
            _pair => None,
        };
    let mut destroy_attempt: u32 = 0;
    let mut tree_proved: bool = false;
    let mut writes: Option<WritesAfterTheComparison> = None;
    let mut late_checked: bool = false;
    // A clone nobody wrote into since it was made needs no proof of its tree and no check for a late write.
    if live_clone.is_some() {
        let place: TheProofPlace<'_> = TheProofPlace {
            common_dir,
            home: home_path,
            slot: slot.as_str(),
            destination: slot_path.as_path(),
            device: &device,
        };
        // The rollback's tree proof reads every entry anyway when it is needed, so the walk may answer first.
        let (made, _lines) =
            match unmount_a_clone_nobody_wrote_into(place, &record, EveryEntry::MayBeRead, None) {
                Ok(made) => made,
                Err(refusal) => return Err(refusal.message),
            };
        match made {
            AsItWasMade::Untouched {
                ..
            } => {
                tree_proved = true;
                late_checked = true;
            }
            AsItWasMade::ProveIt => {}
            AsItWasMade::Held => {
                return Err(held_by_another_namespace(&record));
            }
        }
        // The record names the unmounted clone before the proof may stop, so an add that takes the
        // claim mounts the clone again from the `cloned` phase it resumes from.
        the_record_names_an_unmounted_clone(common_dir, home_path, slot.as_str(), &mut record)?;
    }
    let clone_guid_for_proof: Option<DatasetGuid> = loop {
        if live_clone.is_some() && !tree_proved {
            writes = keep_the_adds_tree(
                common_dir,
                home_path,
                slot.as_str(),
                &record,
                slot_path.as_path(),
                &device,
            )?;
            tree_proved = true;
        }
        // The record names the unmounted clone before a command that asked can take the claim,
        // so the add mounts the clone again from the `cloned` phase it resumes from.
        the_record_names_an_unmounted_clone(common_dir, home_path, slot.as_str(), &mut record)?;
        // `?` returns before anything is unmounted or destroyed when a command asked this try to let go.
        give_way_if_asked()?;
        if live_clone.is_some() {
            cancel_a_pending_mount(&device, record.clone_dataset.as_str())?;
        }
        let mounted: bool = {
            let found = the_mount_at(slot_path.as_path(), record.clone_dataset.as_str())?;
            found.is_some()
        };
        if mounted {
            let (answer, _lines) = match unmount_a_recorded_clone(
                common_dir,
                slot_path.as_path(),
                &record,
                &device,
                None,
            ) {
                Ok(answer) => answer,
                Err(refusal) => return Err(refusal.message),
            };
            if answer == AddedCloneUnmount::Held {
                return Err(held_by_another_namespace(&record));
            }
        }
        if live_clone.is_some() && !late_checked {
            let remount: MountTheCloneAtItsSlot<'_> = MountTheCloneAtItsSlot {
                device: &device,
                record: &record,
                slot: slot.as_str(),
                slot_path: slot_path.as_path(),
            };
            keep_the_tree_if_written_after_the_comparison(
                writes.take(),
                slot.as_str(),
                slot_path.as_path(),
                &record,
                home_path,
                &remount,
            )?;
            late_checked = true;
        }
        // The record names the unmounted clone before a command that asked can take the claim.
        the_record_names_an_unmounted_clone(common_dir, home_path, slot.as_str(), &mut record)?;
        // The last place a try may let go: after the destroy it finishes.
        give_way_if_asked()?;
        match device.destroy_the_clone_with_or_without_recorded_identity(
            record.clone_dataset.as_str(),
            recorded_pair,
            record.origin_snapshot.as_str(),
        ) {
            Ok(guid) => break guid.or(record.clone_guid),
            Err(reason) if destroy_attempt < 2 && reason.contains("busy") => {
                destroy_attempt += 1;
            }
            Err(reason) => return Err(reason),
        }
    };
    if let Err(reason) = destroy_the_adds_origin_snapshot(&device, &record) {
        let mount_path: PathBuf = crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path(record.nonce.as_str());
        if mount_path.is_dir() {
            return Err(format!(
                "the origin snapshot `{}` is held by its mount at {}, and the next sweep takes that mount away; after it runs, the next `git worktree add` or `git worktree remove` finishes the snapshot's destroy ({reason})",
                record.origin_snapshot,
                mount_path.display()
            ));
        }
        return Err(reason);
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
    remove_kept_path(home_path, slot.as_str());
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(home_path, slot.as_str());
    remove_settle_marker(home_path, slot.as_str())?;
    let to: RemovalsToMake<'_> = RemovalsToMake {
        common_dir,
        slot: slot.as_str(),
        slot_path: slot_path.as_path(),
        registration: registration.as_path(),
        nonce: &record.nonce,
        clone_guid: clone_guid_for_proof.unwrap_or_else(placeholder_guid),
        // The steps below hold no snapshot step, because this rollback ended the snapshot above.
        // The two fields say which record and which destroy such a step would mean.
        binding: &record,
        origin: &device,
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
