//! What:
//!  The proof of an unfinished add's tree before its rollback may destroy it:
//!  the mounted proof in its record's own format,
//!  and the unmounted clone mounted first so its intent log replays before that proof.
//! Why:
//!  A changed clone or a person's edit must keep the tree and its records,
//!  and these steps are kept apart so the rollback files stay within the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheAddsTree(commonDir, homePath, slot, record, slotPath, device);
//! ```

use super::add_proof_compare_clone_cleanup::TheLiveCompareCloneCleanup;
use super::add_proof_fresh_clone::{
    TheFillsProof,
    fill_proof_for_settle,
    proof_names_the_adds_origin,
    the_clone_holds_only_the_adds_changes,
};
use super::add_proof_fresh_clone_cleanup_outcome::clear_the_compare_clone_before_the_kept_tree_shortcut;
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
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::FillTreeProof;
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
///  whether the record is this release's origin proof,
///  an earlier release's digest,
///  or missing,
///  and each proof returns its write watch for the check after the unmount.
///
/// # Errors
/// The proof names another snapshot,
/// its write watch cannot be armed,
/// or its comparison keeps the tree.
fn prove_the_mounted_tree(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    device: &OpenedDevice,
    fills: &TheFillsProof,
) -> Result<Option<WritesAfterTheComparison>, String> {
    proof_names_the_adds_origin(&fills.proof, record)?;
    return match &fills.proof {
        FillTreeProof::Legacy(digest) => {
            let writes: WritesAfterTheComparison =
                WritesAfterTheComparison::watch_every_folder(slot_path)?;
            settle_a_legacy_fill_digest(home_path, slot, record, slot_path, digest.as_str())?;
            Ok(Some(writes))
        }
        FillTreeProof::OriginSnapshot(_) => Ok(Some(the_clone_holds_only_the_adds_changes(
            common_dir,
            home_path,
            slot,
            record,
            slot_path,
            device,
            fills.compare_always,
        )?)),
    };
}

/// The unmounted clone's two steps over the live device and the same mounted proof.
struct UnmountedAddProof<'a> {
    common_dir: &'a Path,
    home_path: &'a Path,
    slot: &'a str,
    record: &'a BindingRecord,
    slot_path: &'a Path,
    device: &'a OpenedDevice,
    fills: &'a TheFillsProof,
    writes: Option<WritesAfterTheComparison>,
}

impl UnmountedCloneSteps for UnmountedAddProof<'_> {
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String> {
        return mount_the_clone_at_its_slot(self.device, self.record, self.slot, self.slot_path);
    }

    fn prove_the_mounted_clone(&mut self) -> Result<(), String> {
        self.writes = prove_the_mounted_tree(
            self.common_dir,
            self.home_path,
            self.slot,
            self.record,
            self.slot_path,
            self.device,
            self.fills,
        )?;
        return Ok(());
    }
}

/// What:
///  Keep a clone's tree unless this release can prove only the add changed it,
///  settling an earlier release's digest record as that release did.
/// Why:
///  A fresh record names the origin snapshot,
///  and zero written space after a sync is trusted,
///  while any other difference is compared with a fresh clone of that snapshot.
///  A missing mount record compares with the binding's origin snapshot,
///  and an unmounted clone mounts first so its intent log replays.
///
/// # Errors
/// The proof record is damaged or names another snapshot,
/// its write watch cannot be armed,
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
) -> Result<Option<WritesAfterTheComparison>, String> {
    if !the_clone_stands(device, record)? {
        return Ok(None);
    }
    let fills: TheFillsProof = match fill_proof_for_settle(home_path, slot, record) {
        Ok(fills) => fills,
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
    let proved: Result<Option<WritesAfterTheComparison>, String> =
        if the_clone_is_mounted(slot_path, record)? {
            prove_the_mounted_tree(
                common_dir, home_path, slot, record, slot_path, device, &fills,
            )
        } else {
            let worktrees_parent: &Path = match slot_path.parent() {
                Some(parent) => parent,
                None => return Err(String::from("the clone root has no worktrees parent")),
            };
            match clear_the_compare_clone_before_the_kept_tree_shortcut(
                &TheLiveCompareCloneCleanup,
                common_dir,
                home_path,
                slot,
                record,
                slot_path,
                worktrees_parent,
                device,
            ) {
                Err(reason) => Err(reason),
                Ok(()) => {
                    let mut steps = UnmountedAddProof {
                        common_dir,
                        home_path,
                        slot,
                        record,
                        slot_path,
                        device,
                        fills: &fills,
                        writes: None,
                    };
                    match prove_an_unmounted_clone(&mut steps) {
                        Ok(()) => Ok(steps.writes.take()),
                        Err(reason) => Err(reason),
                    }
                }
            }
        };
    return match proved {
        Ok(writes) => Ok(writes),
        Err(reason) => Err(the_tree_is_kept_line(
            slot,
            slot_path,
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
            reason.as_str(),
        )),
    };
}
