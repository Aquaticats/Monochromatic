//! What:
//!  A bounded pass that removes from the worktree-clone record folder the
//!  released claims and retired mount receipts of slots whose worktrees are
//!  gone and settled.
//! Why:
//!  The folder kept one released claim for every slot name ever used and one
//!  retired receipt for every finished ZFS clone removal.
//!  The commit service runs this beside a landing,
//!  on the same housekeeping
//!  thread as the repository scratch sweep,
//!  so no command a person waits for
//!  pays for the backlog and a later pass finishes what one pass leaves.
//!  The deletion conditions and the order of steps are written in
//!  `package/git-policy/cli/doc/when-the-records-of-a-gone-worktree-may-go.md`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removed = sweepSettledWorktreeCloneRecords(commonDir);
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
use crate::converting_the_main_checkout::single_owner_claim_files::{
    generations,
    path_of,
};
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::remove_purpose_note;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::unique_mount_number_of;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::{
    LiveMountedDatasets,
    MountedDatasets,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_refusal::MountedDatasetRefusal;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::the_designs_datasets_in_the_mount_table::{
    the_checkout_dataset_at,
    the_designs_container_beside,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    RETIRED_MOUNT_SUFFIX,
    claim_prefix,
    home_folder,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::{
    SlotMount,
    slot_mount_of,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::sweeping_the_cut_off_adds_with_nothing_left_pool::{
    LivePoolLook,
    PoolLook,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::sweeping_the_cut_off_adds_with_nothing_left_record_folder::{
    slot_still_has_an_add_record,
    slots_to_look_at,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::boot_identifier;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_TREES_REMOVED_PER_COMMAND;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The facts of this boot and checkout that a retired receipt's question is
/// compared with.
pub(crate) struct MachineFacts {
    /// This kernel boot's identifier,
    /// or nothing when it could not be read.
    boot: Option<String>,
    /// The unique mount number of the checkout root,
    /// or nothing when it could not
    /// be read.
    checkout_mount: Option<u64>,
}

impl MachineFacts {
    /// Read this boot and the checkout root's mount number.
    pub(crate) fn current(common_dir: &Path) -> Self {
        let boot: Option<String> = boot_identifier().ok();
        let checkout_mount: Option<u64> = common_dir.parent().and_then(|root| {
            let root_file: std::fs::File = std::fs::File::open(root).ok()?;
            return unique_mount_number_of(&root_file).ok();
        });
        return Self {
            boot,
            checkout_mount,
        };
    }
}

/// The most slots one pass clears,
/// the same bound as the scratch sweep's
/// measured per-pass budget.
pub(crate) const RECORD_SLOTS_REMOVED_PER_PASS: usize = SCRATCH_TREES_REMOVED_PER_COMMAND;

use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_worktree_clone_record_rules::{
    candidate_of_entry,
    receipt_question_ended,
};

/// One pass's inputs and machine facts.
struct Sweep<'a> {
    /// The repository's common Git directory.
    common_dir: &'a Path,
    /// The worktree-clone record folder.
    home: &'a Path,
    /// The main checkout root.
    root: &'a Path,
    /// The pool facts stand-in or live device.
    pool: &'a dyn PoolLook,
    /// The mount table reader.
    mounts: &'a dyn MountedDatasets,
    /// This machine's boot and checkout mount facts.
    machine: &'a MachineFacts,
}

/// Whether no Git registration stands for `slot`.
fn registration_absent(
    common_dir: &Path,
    slot: &str,
) -> bool {
    let registration: PathBuf = common_dir.join("worktrees").join(slot);
    return match std::fs::symlink_metadata(registration.as_path()) {
        Ok(_found) => false,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        Err(_error) => false,
    };
}

/// Whether no clone dataset of `slot` stands in the design's pool.
fn no_clone_dataset(
    root: &Path,
    slot: &str,
    mounts: &dyn MountedDatasets,
    pool: &dyn PoolLook,
) -> bool {
    let checkout_dataset: String = match the_checkout_dataset_at(root, mounts) {
        Ok(dataset) => dataset,
        Err(MountedDatasetRefusal::TableUnreadable {
            ..
        }) => return false,
        Err(_other) => return true,
    };
    let Ok(container): Result<String, MountedDatasetRefusal> =
        the_designs_container_beside(checkout_dataset.as_str())
    else {
        return false;
    };
    let clone: String = format!("{container}/{slot}");
    return matches!(pool.object_is_absent(clone.as_str()), Ok(true));
}

/// Remove every generation of one slot's claim,
/// the collector's own last.
fn remove_claim_files(
    home: &Path,
    prefix: &OsStr,
    claim: &mut OwnerClaim,
) -> bool {
    let own: PathBuf = claim.path().to_path_buf();
    let mut listed: Vec<u64> = generations(home, prefix).unwrap_or_default();
    listed.sort_unstable();
    let mut removed_any: bool = false;
    for generation in listed {
        let path: PathBuf = path_of(home, prefix, generation);
        if path == own {
            continue;
        }
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
        let _note: std::io::Result<()> = remove_purpose_note(path.as_path());
        removed_any = true;
    }
    let own_removed: bool = match std::fs::remove_file(own.as_path()) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        Err(_error) => false,
    };
    if own_removed {
        let _note: std::io::Result<()> = remove_purpose_note(own.as_path());
        claim.hand_over();
        removed_any = true;
    }
    return removed_any;
}

impl Sweep<'_> {
    /// Whether the slot has no add record,
    /// registration,
    /// mount or clone
    /// dataset left.
    fn slot_is_settled(
        &self,
        slot: &str,
    ) -> bool {
        if slot_still_has_an_add_record(self.home, slot) {
            return false;
        }
        if !registration_absent(self.common_dir, slot) {
            return false;
        }
        let slot_path: PathBuf = self.root.join(".claude").join("worktrees").join(slot);
        if !matches!(
            slot_mount_of(self.mounts, slot_path.as_path()),
            SlotMount::Nothing
        ) {
            return false;
        }
        return no_clone_dataset(self.root, slot, self.mounts, self.pool);
    }

    /// Check one slot under its claim and remove what has settled.
    fn sweep_slot(
        &self,
        slot: &str,
        flags: u8,
    ) -> bool {
        let has_claim: bool = flags & 1 != 0;
        let has_receipt: bool = flags & 2 != 0;
        if !has_claim
            && !receipt_question_ended(
                self.home,
                slot,
                self.machine.boot.as_deref(),
                self.machine.checkout_mount,
            )
        {
            return false;
        }
        if !self.slot_is_settled(slot) {
            return false;
        }
        let prefix: std::ffi::OsString = claim_prefix(slot);
        let mut claim: OwnerClaim = match take_claim(self.home, prefix.as_os_str()) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            Ok(ClaimOutcome::Busy(_)) => return false,
            Err(_) => return false,
        };
        if !self.slot_is_settled(slot) {
            let _released: Result<(), _> = claim.release();
            return false;
        }
        let removed_claims: bool = remove_claim_files(self.home, prefix.as_os_str(), &mut claim);
        let receipt: PathBuf = self.home.join(format!("{slot}{RETIRED_MOUNT_SUFFIX}"));
        let removed_receipt: bool = has_receipt
            && receipt_question_ended(
                self.home,
                slot,
                self.machine.boot.as_deref(),
                self.machine.checkout_mount,
            )
            && match std::fs::remove_file(receipt.as_path()) {
                Ok(()) => true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
                Err(_error) => false,
            };
        return removed_claims || removed_receipt;
    }
}

/// Remove the settled slots' released claims and retireable receipts,
/// bounded
/// to one pass.
pub(crate) fn sweep_settled_worktree_clone_records(
    common_dir: &Path,
    pool: &dyn PoolLook,
    mounts: &dyn MountedDatasets,
    machine: &MachineFacts,
) -> usize {
    let home: PathBuf = home_folder(common_dir);
    let Ok(listing) = std::fs::read_dir(home.as_path()) else {
        return 0;
    };
    let mut candidates: BTreeMap<String, u8> = BTreeMap::new();
    for entry in listing.flatten() {
        let Some(name): Option<String> = entry.file_name().into_string().ok() else {
            continue;
        };
        let Some((slot, has_receipt)): Option<(String, bool)> = candidate_of_entry(name.as_str())
        else {
            continue;
        };
        let flags: &mut u8 = candidates.entry(slot).or_insert(0);
        *flags |= if has_receipt { 2 } else { 1 };
    }
    let blocked: BTreeSet<String> = match slots_to_look_at(home.as_path()) {
        Ok(found) => found,
        Err(_error) => return 0,
    };
    let Some(root): Option<&Path> = common_dir.parent() else {
        return 0;
    };
    let sweep: Sweep<'_> = Sweep {
        common_dir,
        home: home.as_path(),
        root,
        pool,
        mounts,
        machine,
    };
    let mut removed: usize = 0;
    for (slot, flags) in candidates {
        if removed >= RECORD_SLOTS_REMOVED_PER_PASS {
            break;
        }
        if blocked.contains(&slot) {
            continue;
        }
        if sweep.sweep_slot(slot.as_str(), flags) {
            removed += 1;
        }
    }
    return removed;
}

/// The service's collection of settled worktree-clone records.
pub(crate) fn sweep_settled_worktree_clone_records_live(common_dir: &Path) -> usize {
    let machine: MachineFacts = MachineFacts::current(common_dir);
    let pool: LivePoolLook = LivePoolLook::open();
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    return sweep_settled_worktree_clone_records(common_dir, &pool, &mounts, &machine);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "service_worktree_clone_record_sweep_tests.rs"]
mod tests;
