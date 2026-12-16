//! What:
//!  The two settles a proof refusal can take:
//!  settling this attempt's clone and snapshot to try a new record and snapshot,
//!  and settling them to finish the worktree with Git's own checkout.
//! Why:
//!  The accepted decision of 2026-11-22 requires the add to destroy only what it made and recorded
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`),
//!  and issue 6974 asks for a bounded second record and snapshot before that fallback.
//!  Both settles unmount the clone,
//!  destroy the clone and the origin snapshot by the identities the record names,
//!  and keep the slot folder and its Git registration so the next record's clone mounts at the same slot
//!  or Git's own checkout fills the same folder.
//!  A retry resets the binding to `registered` and removes the old capture and inventories;
//!  a fallback releases the managed lock,
//!  runs Git's own checkout at the same slot,
//!  and removes the binding last.
//!  The marker written before the first destructive step lets the next add finish either settle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleThisAttemptForARetry(steps, record, reason, attempt);
//! const lines = await finishWithGitsOwnCheckout(steps, record, reason);
//! ```

use super::add_proof_fallback::{
    finish_with_gits_own_checkout,
    settle_marker_tree,
};
use super::add_proof_objects::{
    keep_a_tree_the_add_did_not_write,
    unmount_the_added_clone,
};
use super::add_proof_retry::{
    SettleNext,
    read_settle_marker,
    remove_settle_marker,
    settle_refused_line,
};
use super::add_route_report::end_step_with;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    clone_inventory_name,
    origin_inventory_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use std::path::{
    Path,
    PathBuf,
};

/// Remove one record file,
/// reading a name already gone as done.
fn remove_a_record(
    home: &Path,
    name: &str,
) -> Result<(), StepRefusal> {
    let path: PathBuf = home.join(name);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StepRefusal::refused(format!(
            "the record {} cannot be removed ({error})",
            path.display()
        ))),
    };
}

/// What:
///  Settle this attempt's clone and snapshot and leave the record ready for a new capture and snapshot.
/// Why:
///  The retry keeps the slot folder,
///  its identity and its Git registration,
///  and resets every field the new clone and snapshot prove.
///  Each write leaves a valid phase,
///  so a kill during the settle is finished by the next add through the settle marker.
///
/// # Errors
/// The marker cannot be written,
/// the clone cannot be unmounted or destroyed,
/// the snapshot cannot be destroyed,
/// or a record cannot be written or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleThisAttemptForARetry(steps, record, reason, attempt);
/// ```
pub(crate) fn settle_this_attempt_for_a_retry(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    attempt: u32,
) -> Result<(), StepRefusal> {
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        write_the_record(steps, record)?;
    }
    let tree: Option<String> =
        settle_marker_tree(steps, record, SettleNext::Retry, attempt, reason)?;
    let result: Result<(), StepRefusal> = end_step_with(
        begin_step("zfsProofRetrySettle"),
        (|| -> Result<(), StepRefusal> {
            keep_a_tree_the_add_did_not_write(steps, record, tree.as_deref())?;
            unmount_the_added_clone(steps, record)?;
            if let (Some(guid), Some(txg)) = (record.clone_guid, record.clone_createtxg) {
                steps
                    .device
                    .destroy_the_added_clone(
                        record.clone_dataset.as_str(),
                        guid,
                        txg,
                        record.origin_snapshot.as_str(),
                    )
                    .map_err(StepRefusal::refused)?;
            }
            if matches!(record.phase, Phase::Mounted | Phase::Cloned | Phase::Settling) {
                record.phase = Phase::Snapshotted;
                record.settle_reason = None;
                record.clone_guid = None;
                record.clone_createtxg = None;
                write_the_record(steps, record)?;
            }
            remove_a_record(
                steps.home_path,
                clone_inventory_name(steps.route.slot.as_str()).as_str(),
            )?;
            if let (Some(guid), Some(txg)) = (
                record.origin_snapshot_guid,
                record.origin_snapshot_createtxg,
            ) {
                steps
                    .device
                    .destroy_the_added_snapshot(
                        steps.route.pool.as_str(),
                        record.origin_snapshot.as_str(),
                        guid,
                        txg,
                    )
                    .map_err(StepRefusal::refused)?;
            }
            if record.phase != Phase::Registered || record.origin_snapshot_guid.is_some() {
                record.phase = Phase::Registered;
                record.settle_reason = None;
                record.origin_snapshot_guid = None;
                record.origin_snapshot_createtxg = None;
                record.origin_dataset = None;
                record.origin_dataset_guid = None;
                write_the_record(steps, record)?;
            }
            remove_a_record(
                steps.home_path,
                origin_inventory_name(steps.route.slot.as_str()).as_str(),
            )?;
            remove_capture(steps.home_path, steps.route.slot.as_str());
            remove_settle_marker(steps.home_path, steps.route.slot.as_str())
                .map_err(StepRefusal::refused)?;
            return Ok(());
        })(),
    );
    return result.map_err(|failure| {
        return StepRefusal {
            message: settle_refused_line(
                steps.route.slot.as_str(),
                failure.message.as_str(),
            ),
            code: failure.code,
            proof: false,
        };
    });
}

/// What:
///  Continue the settle a killed add left,
///  or nothing when no proof settle stands.
/// Why:
///  The marker names whether the killed command was retrying or falling back,
///  and a binding at `settling` with reason `proof` and no marker is a settle killed
///  between the record's write and the marker's publication.
///  A retry's cleanup leaves the record at `registered` for the usual steps to run again;
///  a fallback finishes and answers the lines the route prints.
///
/// # Errors
/// The settle marker cannot be read,
/// or the continued settle refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fellBack = await resumeAProofSettle(steps, record); // null: no proof settle stood
/// ```
pub(crate) fn resume_a_proof_settle(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<Option<Vec<String>>, StepRefusal> {
    if let Some(marker) =
        read_settle_marker(steps.home_path, steps.route.slot.as_str(), &record.nonce)
            .map_err(StepRefusal::refused)?
    {
        return match marker.next {
            SettleNext::Retry => {
                settle_this_attempt_for_a_retry(
                    steps,
                    record,
                    marker.reason.as_str(),
                    marker.attempt,
                )?;
                Ok(None)
            }
            SettleNext::Fallback => Ok(Some(finish_with_gits_own_checkout(
                steps,
                record,
                marker.reason.as_str(),
            )?)),
        };
    }
    if record.phase == Phase::Settling && record.settle_reason == Some(SettleReason::Proof) {
        let reason: String = String::from(
            "the frozen proof refused the clone and a killed command left its settle marker",
        );
        return Ok(Some(finish_with_gits_own_checkout(
            steps,
            record,
            reason.as_str(),
        )?));
    }
    return Ok(None);
}
