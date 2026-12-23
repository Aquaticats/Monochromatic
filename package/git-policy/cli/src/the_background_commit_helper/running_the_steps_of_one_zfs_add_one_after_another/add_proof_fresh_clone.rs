//! What:
//!  Proving that only the add's own recorded changes touched an interrupted clone,
//!  using synced written space and a fresh clone of the origin snapshot.
//! Why:
//!  Zero written space after syncing the clone's file system and then the pool proves nobody wrote.
//!  Otherwise a second clone mounted at a private slot is the baseline,
//!  and the comparison accepts only differences the add's records explain.
//!  A comparison clone another command left behind is cleared before a kept-path shortcut answers,
//!  and a cleanup that fails beside a difference is named in the same sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const same = await proveOnlyTheAddChanged(record, cloneRoot, device, commonDir);
//! ```

use super::add_proof_compare_clone_cleanup::{
    CleansUpTheCompareClone,
    TheLiveCompareCloneCleanup,
};
use super::add_proof_compare_clone_record::{
    compare_clone_name,
    recovery_slot,
};
use super::add_proof_fresh_clone_cleanup::prepare_the_recovery_slot;
use super::add_proof_kept_path::{
    kept_tree_shortcut,
    publish_kept_path,
    remove_kept_path,
};
use super::add_proof_origin_changes::{
    compare_and_keep_path,
};
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::wait_for_the_mount;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::path::{
    Path,
    PathBuf,
};

/// The proof the settle uses for one add,
/// and whether the comparison must decide even when written space answers zero.
#[derive(Debug)]
pub(crate) struct TheFillsProof {
    /// The record's proof,
    /// or the binding's origin snapshot when no record of this add stands.
    pub(crate) proof: FillTreeProof,
    /// True when the record is missing,
    /// so the fresh-copy comparison is the proof.
    pub(crate) compare_always: bool,
}

/// Read this add's mount proof,
/// or use the binding's origin snapshot when no record of this add stands.
/// A damaged record or one of another format still refuses to the caller.
///
/// # Errors
/// The record cannot be read or holds no recognized proof.
pub(crate) fn fill_proof_for_settle(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<TheFillsProof, String> {
    return match read_fill_tree_proof(home, slot, &record.nonce)? {
        Some(proof) => Ok(TheFillsProof {
            proof,
            compare_always: false,
        }),
        None => Ok(TheFillsProof {
            proof: FillTreeProof::OriginSnapshot(record.origin_snapshot.clone()),
            compare_always: true,
        }),
    };
}

/// Whether a proof names the origin snapshot the binding records,
/// or a legacy whole-tree digest.
///
/// # Errors
/// An origin proof names another snapshot.
pub(crate) fn proof_names_the_adds_origin(
    proof: &FillTreeProof,
    record: &BindingRecord,
) -> Result<(), String> {
    return match proof {
        FillTreeProof::OriginSnapshot(snapshot)
            if snapshot.as_str() == record.origin_snapshot.as_str() =>
        {
            Ok(())
        }
        FillTreeProof::OriginSnapshot(_) => Err(String::from(
            "the fill's proof names another origin snapshot",
        )),
        FillTreeProof::Legacy(_) => Ok(()),
    };
}

/// Sync the file system that holds one open folder.
fn sync_the_folder(folder: &Path) -> Result<(), String> {
    let held: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(folder) {
        Ok(file) => file,
        Err(error) => {
            return Err(format!(
                "the clone folder {} cannot be opened for its sync ({error})",
                folder.display()
            ));
        }
    };
    use std::os::fd::AsRawFd as _;
    // SAFETY: the descriptor is open for the folder on the mount being synced.
    let answer: libc::c_int = unsafe { libc::syncfs(held.as_raw_fd()) };
    if answer != 0 {
        return Err(format!(
            "the clone folder {} could not be synced ({})",
            folder.display(),
            std::io::Error::last_os_error()
        ));
    }
    return Ok(());
}

/// Wait for the second clone's mount without writing a notice.
fn no_mount_notice(_elapsed: std::time::Duration) {}

/// The hold-step word a guest control names to save a file between the comparison and the unmount.
const HOLD_AFTER_THE_COMPARISON_STEP: &str = "recovery-comparison";

/// Wait after the comparison when a guest control asks to save a file before the unmount.
fn hold_after_the_comparison() -> Result<(), String> {
    let stops: Stops = Stops::from_environment()?;
    return stops.hold(HOLD_AFTER_THE_COMPARISON_STEP);
}

/// What:
///  Clear the comparison clone an earlier command left,
///  then answer whether the kept path still keeps this tree.
/// Why:
///  A kill after the kept-path record is written leaves the compare-clone record and slot behind;
///  cleaning them before the shortcut answers keeps the tree without leaving that clone for good,
///  and with no compare-clone record the check costs one missing-file look and no pool call.
///
/// # Errors
/// A cleanup refuses,
/// or the recorded path still keeps the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearTheCompareCloneBeforeTheKeptTreeShortcut(cleanup, commonDir, home, slot, record, cloneRoot, worktreesParent, device): void {
///   cleanup.clearTheCompareClone(commonDir, home, slot, record, worktreesParent, device);
///   const reason = keptTreeShortcut(cloneRoot, home, slot, record.nonce);
///   if (reason !== undefined) throw reason;
/// }
/// ```
pub(super) fn clear_the_compare_clone_before_the_kept_tree_shortcut<C: CleansUpTheCompareClone>(
    cleanup: &C,
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    clone_root: &Path,
    worktrees_parent: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    let kept_reason: Option<String> = kept_tree_shortcut(clone_root, home, slot, &record.nonce);
    let cleaned: Result<(), String> = cleanup.clear_the_compare_clone(
        common_dir,
        home,
        slot,
        record,
        worktrees_parent,
        device,
    );
    return match kept_reason {
        Some(reason) => Err(the_failure_and_its_cleanup(reason, cleaned)),
        None => match cleaned {
            Ok(()) => Ok(()),
            Err(failure) => Err(the_failure_and_its_cleanup(String::new(), Err(failure))),
        },
    };
}

/// What:
///  Combine the comparison's answer and its cleanup's answer.
/// Why:
///  When the trees differ and the cleanup also fails,
///  both belong in the sentence so the person learns the tree was kept and what still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theComparisonAndItsCleanup(compared: Result, cleaned: Result): Result {
///   if (!compared.ok) return cleaned.ok ? compared : new Error(`${compared.message}; the second clone could not be removed after the comparison (${cleaned.message})`);
///   return cleaned.ok ? ok : new Error(`the second clone could not be removed after the comparison (${cleaned.message})`);
/// }
/// ```
pub(super) fn the_comparison_and_its_cleanup(
    mounted_and_compared: Result<(), String>,
    cleaned: Result<(), String>,
) -> Result<(), String> {
    return match mounted_and_compared {
        Ok(()) => match cleaned {
            Ok(()) => Ok(()),
            Err(reason) => Err(the_failure_and_its_cleanup(String::new(), Err(reason))),
        },
        Err(reason) => Err(the_failure_and_its_cleanup(reason, cleaned)),
    };
}

/// Put a cleanup failure into the sentence of the failure that ended the comparison.
fn the_failure_and_its_cleanup(
    reason: String,
    cleaned: Result<(), String>,
) -> String {
    return match cleaned {
        Ok(()) => reason,
        Err(cleanup) if reason.is_empty() => format!(
            "the second clone could not be removed after the comparison ({cleanup})"
        ),
        Err(cleanup) => format!(
            "{reason}; the second clone could not be removed after the comparison ({cleanup})"
        ),
    };
}

/// Mount the second clone and compare both trees.
fn mount_and_compare(
    device: &OpenedDevice,
    temp_clone: &str,
    temp_slot: &str,
    temp_path: &Path,
    clone_root: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), String> {
    device.set_clone_slot(temp_clone, temp_slot)?;
    let mount_nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => return Err(refusal.message()),
    };
    device.request_the_mount(temp_clone, &mount_nonce)?;
    wait_for_the_mount(temp_path, temp_clone, no_mount_notice)?;
    let mut kept: Option<super::add_proof_kept_path::KeptPathFact> = None;
    return match compare_and_keep_path(clone_root, temp_path, home, slot, &record.nonce, &mut kept)
    {
        Ok(()) => {
            remove_kept_path(home, slot);
            Ok(())
        }
        Err(reason) => {
            if let Some(fact) = kept.as_ref() {
                let _written: Result<(), String> =
                    publish_kept_path(home, slot, &record.nonce, fact);
            }
            Err(format!("the tree differs from the fresh copy: {reason}"))
        }
    };
}

/// What:
///  Prove that nothing but the add's own recorded changes touched the clone.
/// Why:
///  Zero written space after syncing the clone's file system and the pool proves nobody wrote,
///  and otherwise a fresh clone gives the baseline for comparing the clone.
///  A write watch on every folder is armed before either proof runs,
///  and returned so the callers check it after the unmount and before the destroy.
///
/// # Errors
/// The write watch cannot be armed,
/// a sync or space read failed,
/// the fresh copy could not be made or removed,
/// the comparison found a difference no record explains,
/// or a cleanup failed.
pub(crate) fn the_clone_holds_only_the_adds_changes(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    clone_root: &Path,
    device: &OpenedDevice,
    compare_always: bool,
) -> Result<WritesAfterTheComparison, String> {
    return the_clone_holds_only_the_adds_changes_with_cleanup(
        common_dir,
        home,
        slot,
        record,
        clone_root,
        device,
        compare_always,
        &TheLiveCompareCloneCleanup,
    );
}

/// What:
///  Prove that nothing but the add's own recorded changes touched the clone,
///  with the cleanup step a control can answer.
/// Why:
///  A host control proves the kept-tree shortcut resumes a killed cleanup without a pool,
///  while the release passes the live cleanup.
///
/// # Errors
/// The same refusals as the release function,
/// or the cleanup this step answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function proveOnlyTheAddChangedWithCleanup(commonDir, home, slot, record, cloneRoot, device, compareAlways, cleanup): WritesAfterTheComparison
/// ```
pub(crate) fn the_clone_holds_only_the_adds_changes_with_cleanup<C: CleansUpTheCompareClone>(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    clone_root: &Path,
    device: &OpenedDevice,
    compare_always: bool,
    cleanup: &C,
) -> Result<WritesAfterTheComparison, String> {
    let worktrees_parent: PathBuf = match clone_root.parent() {
        Some(parent) => parent.to_path_buf(),
        None => return Err(String::from("the clone root has no worktrees parent")),
    };
    if !compare_always {
        clear_the_compare_clone_before_the_kept_tree_shortcut(
            cleanup,
            common_dir,
            home,
            slot,
            record,
            clone_root,
            worktrees_parent.as_path(),
            device,
        )?;
    } else {
        cleanup.clear_the_compare_clone(
            common_dir,
            home,
            slot,
            record,
            worktrees_parent.as_path(),
            device,
        )?;
    }
    let writes: WritesAfterTheComparison =
        WritesAfterTheComparison::watch_every_folder(clone_root)?;
    if !compare_always {
        let synced_folder: bool = sync_the_folder(clone_root).is_ok();
        let synced_pool: bool = synced_folder && device.sync_pool(record.pool.as_str()).is_ok();
        let wrote_nothing: bool = synced_pool
            && match device.written_since(
                record.clone_dataset.as_str(),
                record.origin_snapshot.as_str(),
            ) {
                Ok(0) => true,
                Ok(_) | Err(_) => false,
            };
        if wrote_nothing {
            hold_after_the_comparison()?;
            return Ok(writes);
        }
    }
    let temp_slot: String = recovery_slot(slot);
    let (temp_path, folder_identity) =
        prepare_the_recovery_slot(record, clone_root, temp_slot.as_str())?;
    let container: String = match record.clone_dataset.rsplit_once('/') {
        Some((container, _leaf)) => String::from(container),
        None => return Err(String::from("the clone dataset has no container")),
    };
    let temp_clone: String = format!("{container}/{temp_slot}");
    let record_path: PathBuf = home.join(compare_clone_name(slot));
    let text: String = format!(
        "slot={slot}\ntempSlot={temp_slot}\nclone={temp_clone}\nsnapshot={}\nfolder={}\nnonce={}\n",
        record.origin_snapshot,
        folder_identity.encode(),
        record.nonce.as_str()
    );
    if let Err(error) = replace_private_file(record_path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the compare-clone record {} cannot be written ({error})",
            record_path.display()
        ));
    }
    if let Err(error) =
        device.clone_the_origin(temp_clone.as_str(), record.origin_snapshot.as_str())
    {
        let cleaned: Result<(), String> = cleanup.clear_the_compare_clone(
            common_dir,
            home,
            slot,
            record,
            worktrees_parent.as_path(),
            device,
        );
        return Err(the_failure_and_its_cleanup(error, cleaned));
    }
    let mounted_and_compared: Result<(), String> = mount_and_compare(
        device,
        temp_clone.as_str(),
        temp_slot.as_str(),
        temp_path.as_path(),
        clone_root,
        home,
        slot,
        record,
    );
    let cleaned: Result<(), String> = cleanup.clear_the_compare_clone(
        common_dir,
        home,
        slot,
        record,
        worktrees_parent.as_path(),
        device,
    );
    the_comparison_and_its_cleanup(mounted_and_compared, cleaned)?;
    hold_after_the_comparison()?;
    return Ok(writes);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_fresh_clone_tests.rs"]
mod tests;
