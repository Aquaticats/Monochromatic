//! What:
//!  The proof of an unfinished add's tree before its rollback may destroy it:
//!  the mounted proof in its record's own format,
//!  and the unmounted clone proved through pool written space and a mount.
//! Why:
//!  A changed clone or a person's edit must keep the tree and its records,
//!  and these steps are kept apart so the rollback files stay within the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheAddsTree(commonDir, homePath, slot, record, slotPath, device);
//! ```

use super::add_proof_fresh_clone::the_clone_holds_only_the_adds_changes;
use super::add_proof_tree::{
    digest_for_rollback,
    the_tree_is_kept_line,
};
use super::add_proof_unmounted_clone::{
    UnmountedCloneSteps,
    mount_the_clone_at_its_slot,
    prove_an_unmounted_clone,
    the_clone_is_mounted,
    the_clone_stands,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;

/// What:
///  Settle an earlier release's whole-tree digest record as that release did.
/// Why:
///  An add interrupted by an older release keeps its own record and proof,
///  so this release compares the live tree with that digest as before.
///
/// # Errors
/// The live tree differs from the digest or cannot be read.
pub(crate) fn settle_a_legacy_fill_digest(
    _home_path: &Path,
    _slot: &str,
    _record: &BindingRecord,
    slot_path: &Path,
    digest: &str,
) -> Result<(), String> {
    let now: String = match digest_for_rollback(slot_path, digest) {
        Ok(now) => now,
        Err(why) => {
            return Err(format!("its tree could not be read ({why})"));
        }
    };
    if now != digest {
        return Err(String::from(
            "the tree differs from the tree the add last wrote",
        ));
    }
    return Ok(());
}

/// What:
///  Run the proof a mounted clone gets,
///  in its record's own format.
/// Why:
///  A mounted and a just-mounted clone pass the same proof,
///  whether the record is this release's origin proof or an earlier release's digest.
///
/// # Errors
/// The proof names another snapshot or its comparison keeps the tree.
fn prove_the_mounted_tree(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    device: &OpenedDevice,
    proof: &FillTreeProof,
) -> Result<(), String> {
    return match proof {
        FillTreeProof::Legacy(digest) => {
            settle_a_legacy_fill_digest(home_path, slot, record, slot_path, digest.as_str())
        }
        FillTreeProof::OriginSnapshot(snapshot) => {
            if snapshot.as_str() != record.origin_snapshot.as_str() {
                return Err(String::from(
                    "the fill's proof names another origin snapshot",
                ));
            }
            the_clone_holds_only_the_adds_changes(
                common_dir,
                home_path,
                slot,
                record,
                slot_path,
                device,
            )
        }
    };
}

/// The unmounted clone's four steps over the live device and the same mounted proof.
struct UnmountedAddProof<'a> {
    common_dir: &'a Path,
    home_path: &'a Path,
    slot: &'a str,
    record: &'a BindingRecord,
    slot_path: &'a Path,
    device: &'a OpenedDevice,
    proof: &'a FillTreeProof,
}

impl UnmountedCloneSteps for UnmountedAddProof<'_> {
    fn sync_the_pool(&mut self) -> Result<(), String> {
        return self.device.sync_pool(self.record.pool.as_str());
    }

    fn written_since_the_origin(&mut self) -> Result<u64, String> {
        return self.device.written_since(
            self.record.clone_dataset.as_str(),
            self.record.origin_snapshot.as_str(),
        );
    }

    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        return mount_the_clone_at_its_slot(
            self.device,
            self.record,
            self.slot,
            self.slot_path,
        );
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        return prove_the_mounted_tree(
            self.common_dir,
            self.home_path,
            self.slot,
            self.record,
            self.slot_path,
            self.device,
            self.proof,
        );
    }
}

/// What:
///  Keep a clone's tree unless this release can prove only the add changed it,
///  settling an earlier release's digest record as that release did.
/// Why:
///  A fresh record names the origin snapshot,
///  and zero written space after a sync is trusted,
///  while any other difference is compared with a fresh clone of that snapshot.
///  An unmounted clone is proved through the pool's written space and mounted when needed.
///
/// # Errors
/// The proof record is missing or damaged,
/// a sync or read failed,
/// the clone could not be mounted,
/// or a difference is unexplained.
pub(super) fn keep_the_adds_tree(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    if !the_clone_stands(device, record)? {
        return Ok(());
    }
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
    let proved: Result<(), String> = if the_clone_is_mounted(slot_path, record)? {
        prove_the_mounted_tree(
            common_dir,
            home_path,
            slot,
            record,
            slot_path,
            device,
            &proof,
        )
    } else {
        let mut steps = UnmountedAddProof {
            common_dir,
            home_path,
            slot,
            record,
            slot_path,
            device,
            proof: &proof,
        };
        prove_an_unmounted_clone(&mut steps)
    };
    return match proved {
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
