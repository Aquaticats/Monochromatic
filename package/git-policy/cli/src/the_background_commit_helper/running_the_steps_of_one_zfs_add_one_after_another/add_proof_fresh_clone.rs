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
use super::add_proof_fresh_clone_cleanup_outcome::{
    clear_the_compare_clone_before_the_kept_tree_shortcut,
    the_comparison_and_its_cleanup,
    the_failure_and_its_cleanup,
};
use super::add_proof_kept_path::{
    publish_kept_path,
    remove_kept_path,
};
use super::add_proof_unanswered::{
    publish_unanswered_proof,
    receipts_for_this_thread,
    unanswered_proof_line,
};
use super::add_proof_origin_changes::{
    compare_and_keep_path,
};
use super::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use super::add_proof_shared_by_the_settle_and_the_comparison::{
    COMPARE_REASON_NOTE,
    sync_the_folder,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::wait_for_the_mount;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
    note,
};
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

/// Wait for the second clone's mount without writing a notice.
fn no_mount_notice(_elapsed: std::time::Duration) {}

/// The hold-step word a guest control names to save a file between the comparison and the unmount.
const HOLD_AFTER_THE_COMPARISON_STEP: &str = "recovery-comparison";

/// The hold-step word a guest control names to end the command while the second clone is mounted.
const HOLD_WITH_THE_SECOND_CLONE_MOUNTED_STEP: &str = "recovery-compare-mounted";

/// Wait at one step when a guest control names it:
/// after the comparison to save a file before the unmount,
/// or with the second clone mounted to end the command there.
fn hold_when_asked(step: &str) -> Result<(), String> {
    let stops: Stops = Stops::from_environment()?;
    return stops.hold(step);
}

/// Wait for the second clone's mount,
/// recording that the proof ended with no answer from the root handler when the wait runs out.
fn wait_for_the_compare_clone_mount(
    temp_path: &Path,
    temp_clone: &str,
    clone_root: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), String> {
    if wait_for_the_mount(temp_path, temp_clone, no_mount_notice).is_err() {
        let _written: Result<(), String> =
            publish_unanswered_proof(home, slot, record, &receipts_for_this_thread());
        return Err(unanswered_proof_line(
            slot,
            clone_root,
            record.clone_dataset.as_str(),
            record.origin_snapshot.as_str(),
        ));
    }
    return Ok(());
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
    wait_for_the_compare_clone_mount(temp_path, temp_clone, clone_root, home, slot, record)?;
    hold_when_asked(HOLD_WITH_THE_SECOND_CLONE_MOUNTED_STEP)?;
    let mut kept: Option<super::add_proof_kept_path::KeptPathFact> = None;
    return match compare_and_keep_path(clone_root, temp_path, home, slot, &record.nonce, &mut kept)
    {
        Ok(()) => {
            remove_kept_path(home, slot);
            Ok(())
        }
        Err(reason) => {
            return a_refused_comparison(reason, kept.as_ref(), home, slot, &record.nonce);
        }
    };
}

/// What:
///  Answer a comparison that found a difference,
///  keeping the word that ended a try bare and publishing what a difference kept.
/// Why:
///  A try that was asked to let go stops there with the word alone,
///  and another difference names what the comparison found beside the kept path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRefusedComparison(reason, kept, home, slot, nonce): Result {
///   if (theTryLetGo()) return err(reason);
///   if (kept) publishKeptPath(home, slot, nonce, kept);
///   return err(`the tree differs from the fresh copy: ${reason}`);
/// }
/// ```
fn a_refused_comparison(
    reason: String,
    kept: Option<&super::add_proof_kept_path::KeptPathFact>,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<(), String> {
    if crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::the_try_let_go() {
        return Err(reason);
    }
    if let Some(fact) = kept {
        let _written: Result<(), String> = publish_kept_path(home, slot, nonce, fact);
    }
    return Err(format!("the tree differs from the fresh copy: {reason}"));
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
    let entered: bool = begin_step("zfsProofWatch");
    let watched: Result<WritesAfterTheComparison, String> =
        WritesAfterTheComparison::watch_every_folder(clone_root);
    end_step(entered);
    let writes: WritesAfterTheComparison = watched?;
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
            hold_when_asked(HOLD_AFTER_THE_COMPARISON_STEP)?;
            return Ok(writes);
        }
    }
    // The add's timing record says why the trees are compared; a reason the settle noted before stays.
    if compare_always {
        note(
            COMPARE_REASON_NOTE,
            "no record of this add's mount stands, so the trees are compared",
        );
    }
    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked()?;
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
    let comparing: bool = begin_step("zfsProofCompare");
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
    end_step(comparing);
    let cleaned: Result<(), String> = cleanup.clear_the_compare_clone(
        common_dir,
        home,
        slot,
        record,
        worktrees_parent.as_path(),
        device,
    );
    the_comparison_and_its_cleanup(mounted_and_compared, cleaned)?;
    hold_when_asked(HOLD_AFTER_THE_COMPARISON_STEP)?;
    return Ok(writes);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_fresh_clone_tests.rs"]
mod tests;
