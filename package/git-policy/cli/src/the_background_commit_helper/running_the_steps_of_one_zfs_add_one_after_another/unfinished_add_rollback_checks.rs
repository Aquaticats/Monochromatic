//! What:
//!  The identity and tree proofs the unfinished-add rollback makes under the slot's claim:
//!  the live clone's GUID,
//!  creation transaction group and origin against the record,
//!  the origin snapshot's own identity,
//!  and the mounted tree against the digest the fill last wrote.
//! Why:
//!  A changed clone or a person's edit must keep the tree and its records,
//!  and these checks are kept apart so the rollback file stays within the line limit
//!  and each one can be controlled without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const live = identityCheckedUnderTheClaim(record, live, origin);
//! theOriginSnapshotIsTheRecords(device, record);
//! keepOnlyTheFillsTree(homePath, slot, record, slotPath);
//! ```

use super::add_proof_fresh_clone::the_clone_holds_only_the_adds_changes;
use super::add_proof_tree::{
    digest_for_rollback,
    the_tree_is_kept_line,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::open_or_create_home;
use std::path::Path;

/// What:
///  Check the live clone against the identity and origin the record names,
///  or accept the live identity only for a `snapshotted` record that names none.
/// Why:
///  A name reused by another clone must keep its tree,
///  records and snapshot;
///  only the clone this add made,
///  from this add's origin snapshot,
///  may be recorded and destroyed.
pub(super) fn identity_checked_under_the_claim(
    record: &BindingRecord,
    live: Option<(DatasetGuid, u64)>,
    live_origin: Option<&str>,
) -> Result<Option<(DatasetGuid, u64)>, String> {
    let Some((guid, createtxg)) = live else {
        return Ok(None);
    };
    if live_origin != Some(record.origin_snapshot.as_str()) {
        return Err(format!(
            "the clone `{}` is made from `{}` and the record names `{}`, so nothing destroys it and its records stay",
            record.clone_dataset,
            live_origin.unwrap_or("nothing"),
            record.origin_snapshot
        ));
    }
    match (record.clone_guid, record.clone_createtxg) {
        (Some(recorded_guid), Some(recorded_txg)) => {
            if recorded_guid != guid || recorded_txg != createtxg {
                return Err(format!(
                    "the clone `{}` answers GUID {} at transaction group {createtxg}, and the record names GUID {} at {recorded_txg}, so nothing destroys it and its records stay",
                    record.clone_dataset,
                    guid.file_name(),
                    recorded_guid.file_name()
                ));
            }
        }
        (Some(recorded_guid), None) => {
            return Err(format!(
                "the record names the clone `{}` GUID {} without its creation transaction group, so nothing destroys it and its records stay",
                record.clone_dataset,
                recorded_guid.file_name()
            ));
        }
        (None, _) => {}
    }
    return Ok(Some((guid, createtxg)));
}

/// The phase a record needs once its clone's live identity is known,
/// so the lock's proof can name a clone GUID the record carries.
pub(super) fn record_the_live_clones_identity(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &mut BindingRecord,
    live: Option<(DatasetGuid, u64)>,
    live_origin: Option<&str>,
) -> Result<(), String> {
    let Some((guid, createtxg)) = identity_checked_under_the_claim(record, live, live_origin)?
    else {
        return Ok(());
    };
    if record.clone_guid == Some(guid) && record.clone_createtxg == Some(createtxg) {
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

/// What:
///  Refuse to destroy a clone whose origin snapshot is not the one its record names.
/// Why:
///  A snapshot recreated at the same name answers another identity,
///  and a clone of another snapshot is not the clone this add made.
pub(super) fn the_origin_snapshot_is_the_records(
    device: &OpenedDevice,
    record: &BindingRecord,
) -> Result<(), String> {
    let (Some(guid), Some(txg)) = (
        record.origin_snapshot_guid,
        record.origin_snapshot_createtxg,
    ) else {
        return Err(format!(
            "the record names the origin snapshot `{}` without its identity, so nothing destroys the clone",
            record.origin_snapshot
        ));
    };
    let live = match device.identity_of(record.origin_snapshot.as_str()) {
        Ok(found) => found,
        Err(reason)
            if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
        {
            return Err(format!(
                "the origin snapshot `{}` the record names does not answer, so nothing destroys the clone",
                record.origin_snapshot
            ));
        }
        Err(reason) => return Err(reason),
    };
    if live.guid != guid || live.createtxg != txg {
        return Err(format!(
            "the origin snapshot `{}` answers GUID {} at transaction group {}, and the record names GUID {} at {txg}, so nothing destroys the clone",
            record.origin_snapshot,
            live.guid.file_name(),
            live.createtxg,
            guid.file_name()
        ));
    }
    return Ok(());
}

/// What:
///  Settle an earlier release's whole-tree digest record as that release did.
/// Why:
///  An add interrupted by an older release keeps its own record and proof,
///  so this release compares the live tree with that digest as before.
///
/// # Errors
/// The live tree differs from the digest or cannot be read.
pub(super) fn settle_a_legacy_fill_digest(
    _home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    digest: &str,
) -> Result<(), String> {
    let now: String = match digest_for_rollback(slot_path, digest) {
        Ok(now) => now,
        Err(why) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("its tree could not be read ({why})").as_str(),
            ));
        }
    };
    if now != digest {
        return Err(the_tree_is_kept_line(
            slot,
            slot_path,
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            "the tree differs from the tree the add last wrote",
        ));
    }
    return Ok(());
}

/// What:
///  Keep a mounted tree unless this release can prove only the add changed it,
///  settling an earlier release's digest record as that release did.
/// Why:
///  A fresh record names the origin snapshot,
///  and zero written space after a sync is trusted,
///  while any other difference is compared with a fresh clone of that snapshot.
///
/// # Errors
/// The proof record is missing or damaged,
/// a sync or read failed,
/// or a difference is unexplained.
pub(super) fn keep_the_adds_tree(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    device: &crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice,
) -> Result<(), String> {
    let proof = match read_fill_tree_proof(home_path, slot, &record.nonce) {
        Ok(Some(proof)) => proof,
        Ok(None) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                "the fill recorded no tree digest for this add",
            ));
        }
        Err(reason) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("its tree proof cannot be read ({reason})").as_str(),
            ));
        }
    };
    return match proof {
        FillTreeProof::Legacy(digest) => {
            settle_a_legacy_fill_digest(home_path, slot, record, slot_path, digest.as_str())
        }
        FillTreeProof::OriginSnapshot(snapshot) => {
            if snapshot != record.origin_snapshot {
                return Err(the_tree_is_kept_line(
                    slot,
                    slot_path,
                    record.clone_dataset.as_str(),
                    record.origin_snapshot.as_str(),
                    "the fill's proof names another origin snapshot",
                ));
            }
            return match the_clone_holds_only_the_adds_changes(
                common_dir,
                home_path,
                slot,
                record,
                slot_path,
                device,
            ) {
                Ok(()) => Ok(()),
                Err(reason) => Err(the_tree_is_kept_line(
                    slot,
                    slot_path,
                    record.clone_dataset.as_str(),
                    record.origin_snapshot.as_str(),
                    reason.as_str(),
                )),
            };
        }
    };
}

/// What:
///  Refuse to unmount or destroy a mounted tree the fill cannot prove it last wrote.
/// Why:
///  A person may have written into an interrupted slot;
///  a missing digest and a different digest both keep the tree,
///  clone,
///  snapshot and records.
#[cfg(test)]
pub(super) fn keep_only_the_fills_tree(
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
) -> Result<(), String> {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::read_fill_tree;
    let recorded: String = match read_fill_tree(home_path, slot, &record.nonce) {
        Ok(Some(digest)) => digest,
        Ok(None) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                "the fill recorded no tree digest",
            ));
        }
        Err(reason) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("its tree digest cannot be read ({reason})").as_str(),
            ));
        }
    };
    let now: String = match digest_for_rollback(slot_path, &recorded) {
        Ok(now) => now,
        Err(why) => {
            return Err(the_tree_is_kept_line(
                slot,
                slot_path,
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
                format!("its tree could not be read ({why})").as_str(),
            ));
        }
    };
    if now != recorded {
        return Err(the_tree_is_kept_line(
            slot,
            slot_path,
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            "the tree differs from the tree the add last wrote",
        ));
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_rollback_tests.rs"]
mod tests;
