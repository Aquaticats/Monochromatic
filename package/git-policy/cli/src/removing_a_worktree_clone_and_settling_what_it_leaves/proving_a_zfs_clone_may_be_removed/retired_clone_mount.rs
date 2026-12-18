//! What:
//!  Tell Cargo which mount of a finished ZFS worktree the account actually removed.
//! Why:
//!  A missing directory alone could be an offline filesystem.
//!  The boot and both unique mount numbers let Cargo match the observation it made while the clone was live.
//!  Cargo also compares the creation digest and the path and keeps all ordinary mount records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pending = observeBeforeUnmount(entry)
//! const done = removeUnderClaim(entry)
//! if (fullySettled(done)) pending?.publish(done)
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone;
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_creation;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_creation_proof::{
    clone_digest,
    proved_clone,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::unique_mount_number_of;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    RETIRED_MOUNT_SUFFIX, binding_name, home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_record::boot_identifier;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::path::{Path, PathBuf};

/// The identity read before the managed removal unmounts the worktree.
pub(super) struct MountedClone {
    /// The name in the add's record.
    dataset: String,
    /// The bytes Cargo can reconstruct independently.
    line: String,
    /// The mount point that must be gone.
    target: PathBuf,
    /// The registration that must be gone.
    admin: PathBuf,
}

/// A pending head request and a successful destroy with a partial settlement both keep mount protection.
pub(super) fn fully_settled(done: &TheRemovalDone) -> bool {
    return done.is_finished()
        && done.settle.removed_the_registration
        && done.settle.removed_the_underlay
        && done.settle.released_the_lock
        && done.records.plan_removed;
}

/// Read the non-recycled Linux mount number without holding the mount over the removal.
fn mount_number(path: &Path) -> Option<u64> {
    return unique_mount_number_of(&std::fs::File::open(path).ok()?).ok();
}

impl MountedClone {
    /// What:
    ///  Read a fresh add's exact creation marker,
    ///  checkout and clone while the claim excludes another add.
    /// Why:
    ///  After the unmount the same path would answer for the checkout underneath it.
    ///  A resumed removal,
    ///  an older add or a different registration layout supplies no proof.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (mountId(root) === mountId(slot)) return undefined
    /// ```
    pub(super) fn observe(entry: &RemovalEntry<'_>) -> Option<Self> {
        let common = entry.common_dir;
        let root = common.parent()?;
        let target = root.join(".claude/worktrees").join(entry.slot);
        let admin = common.join("worktrees").join(entry.slot);
        let bytes = read_creation(&admin)?;
        let binding = proved_clone(common, &admin, &target, &bytes)?;
        let checkout = mount_number(root)?;
        let clone = mount_number(&target)?;
        if checkout == clone || mount_number(target.parent()?) != Some(checkout) {
            return None;
        }
        let boot = boot_identifier().ok()?;
        let digest = clone_digest(&binding);
        let path = target.to_str()?;
        let line = format!("git-zfs-v1 {boot} {checkout} {clone} {digest} {path}\n");
        return Some(Self {
            dataset: binding.clone_dataset,
            line,
            target,
            admin,
        });
    }

    /// What:
    ///  Publish one receipt beside the former binding before releasing the slot.
    /// Why:
    ///  A partial removal,
    ///  an unreadable parent or a reused path leaves Cargo's protection intact.
    ///  A write failure needs manual reconciliation and must never repeat a destroy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (gone && fullySettled(done)) replacePrivateFile(receipt, observation)
    /// ```
    pub(super) fn publish(
        self,
        entry: &RemovalEntry<'_>,
        done: &TheRemovalDone,
    ) {
        let home = home_folder(entry.common_dir);
        let binding = home.join(binding_name(entry.slot));
        let mut one_still_present: bool = false;
        for path in [&self.target, &self.admin, &binding] {
            match std::fs::symlink_metadata(path) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => {
                    one_still_present = true;
                    break;
                }
            }
        }
        if done.slot != entry.slot
            || done.dataset != self.dataset
            || !fully_settled(done)
            || one_still_present
        {
            return;
        }
        let path = home.join(format!("{}{RETIRED_MOUNT_SUFFIX}", entry.slot));
        if let Err(error) = replace_private_file(&path, self.line.as_bytes()) {
            warn(
                "retiredCloneMount",
                &format!(
                    "the clone was removed but Cargo must keep protecting {} because {} could not be saved ({error})",
                    self.target.display(),
                    path.display()
                ),
            );
        }
    }
}
