//! What:
//!  The live answer to the owed-destruction seam:
//!  the typed ZFS device,
//!  its snapshots,
//!  its head and its origin cleanup,
//!  and the pidfd waiter that takes an owed plan up when its holders end.
//! Why:
//!  The seam's trait and value live in `the_owed_clone_destroyer.rs`,
//!  and this file holds the release implementation alone,
//!  so the finish pass and the live pass keep one direction of use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = destroyer.destroyTheOwedClone({ commonDir, plan, probe });
//! ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_oweds_watched_plans::{
    claim_the_watch,
    forget_the_watch,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::{
    OwedCloneDestroyer,
    OwedDestruction,
    TheLiveOwedCloneDestroyer,
    destroy_a_visible_owed_clone_with,
    the_owed_clone_is_unseen,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::{
    LiveRemovalReads,
    RemovalPoolReads,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_destruction,
    the_reason_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::an_existing_cleanup_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;

impl OwedCloneDestroyer for TheLiveOwedCloneDestroyer {
    fn watch_the_owed_holders(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        holder_tasks: &[std::path::PathBuf],
    ) {
        if !self.watch_holders {
            return;
        }
        let Some(opened) =
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_pidfd::open_the_holder_pidfds(
                holder_tasks,
            )
        else {
            return;
        };
        let key: std::path::PathBuf =
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(
                common_dir,
            )
            .join(plan.facts.clone_guid.file_name());
        if !claim_the_watch(key.as_path()) {
            return;
        }
        let owned_common: std::path::PathBuf = common_dir.to_path_buf();
        let watched: std::path::PathBuf = key.clone();
        let finish_pass = self.finish_pass;
        let started = spawn_on_runtime(run_blocking_job(move || {
            opened.wait_until_all_ended();
            // Forget before the pass runs, so a new holder the pass sees can start the next waiter.
            forget_the_watch(watched.as_path());
            let _lines = finish_pass(owned_common.as_path());
        }));
        if started.is_none() {
            forget_the_watch(key.as_path());
        }
    }
    fn destroy_the_owed_clone(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        probe: &dyn DatasetReader,
    ) -> OwedDestruction {
        match the_owed_clone_is_unseen(probe, plan) {
            Ok(true) => return OwedDestruction::CloneNotVisible,
            Err(outcome) => return outcome,
            Ok(false) => {}
        }
        let device: ZfsDevice = match ZfsDevice::open() {
            Ok(device) => device,
            Err(error) => {
                return OwedDestruction::Refused {
                    said: format!("the ZFS device could not be opened ({error})"),
                };
            }
        };
        if let Err(outcome) = destroy_a_visible_owed_clone_with(&device, probe, plan) {
            return outcome;
        }
        let now: String = now_with_offset();
        let origin: OriginCleanupDone =
            attempt_the_origin_cleanup_now(common_dir, plan, &device, now.as_str());
        return OwedDestruction::Destroyed {
            origin,
        };
    }
}

/// Publish the origin cleanup record if absent and attempt it after the clone went.
fn attempt_the_origin_cleanup_now(
    common_dir: &std::path::Path,
    plan: &DestructionPlan,
    device: &ZfsDevice,
    now: &str,
) -> OriginCleanupDone {
    return attempt_the_origin_cleanup_now_with(
        common_dir,
        plan,
        LiveRemovalReads::open,
        device,
        now,
    );
}

/// The same deferred origin attempt over the reader opener and destroy device a control supplies.
fn attempt_the_origin_cleanup_now_with<F, R>(
    common_dir: &std::path::Path,
    plan: &DestructionPlan,
    open_reads: F,
    device: &dyn SnapshotDestroyDevice,
    now: &str,
) -> OriginCleanupDone
where
    F: FnOnce() -> Result<R, String>,
    R: RemovalPoolReads,
{
    let Some((_dataset, own_name)) = plan.facts.origin_snapshot.rsplit_once('@') else {
        return OriginCleanupDone::NoRecord {
            said: String::from("the plan's origin snapshot names no own name"),
        };
    };
    let folder: CleanupFolder = match CleanupFolder::open_or_create(common_dir) {
        Ok(folder) => folder,
        Err(refusal) => {
            return OriginCleanupDone::Unreadable {
                path: common_dir.to_path_buf(),
                said: format!("{refusal:?}"),
            };
        }
    };
    let wanted: OriginCleanupRecord = OriginCleanupRecord::owed(
        plan.facts.origin_dataset.as_str(),
        plan.facts.origin_dataset_guid,
        own_name,
        plan.facts.origin_snapshot_guid,
        plan.facts.origin_snapshot_createtxg,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
        plan.facts.target.as_path(),
        now,
    );
    let previous: Option<OriginCleanupRecord> =
        match an_existing_cleanup_record(common_dir, own_name) {
            Ok(Some(standing)) => Some(standing),
            Ok(None) => match folder.publish(&wanted) {
                Ok(_path) => None,
                Err(refusal) => {
                    return OriginCleanupDone::Unreadable {
                        path: folder.path().join(own_name),
                        said: format!("{refusal:?}"),
                    };
                }
            },
            Err(refusal) => {
                return OriginCleanupDone::Unreadable {
                    path: folder.path().join(own_name),
                    said: format!("{refusal:?}"),
                };
            }
        };
    let record: OriginCleanupRecord = previous.unwrap_or(wanted);
    let reads: R = match open_reads() {
        Ok(reads) => reads,
        Err(said) => {
            return OriginCleanupDone::Unreadable {
                path: folder.path().join(own_name),
                said,
            };
        }
    };
    let outcome: CleanupOutcome = attempt_the_cleanup(&CleanupAttempt {
        record: &record,
        reads: &reads,
        device,
        attempted_at: now,
    });
    return match outcome {
        CleanupOutcome::Finished {
            destroyed,
        } => {
            let _removed = folder.remove(own_name);
            let line: Option<String> = destroyed
                .as_ref()
                .map(String::as_str)
                .map(line_of_a_destruction);
            OriginCleanupDone::Finished {
                snapshot: destroyed,
                line,
            }
        }
        CleanupOutcome::Blocked {
            record: next,
            detail,
        } => {
            let reason: BlockReason = match next.block {
                Some(block) => block.reason,
                None => BlockReason::Refused,
            };
            let changed: bool = the_reason_changed(Some(&record), next.as_ref());
            let line: Option<String> = match changed {
                true => Some(line_of_a_block(
                    next.as_ref(),
                    folder.path().join(own_name).as_path(),
                    detail.as_str(),
                )),
                false => None,
            };
            let _published = folder.publish(next.as_ref());
            OriginCleanupDone::Blocked {
                snapshot: record.full_snapshot_name(),
                reason,
                detail,
                line,
            }
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "destroying_an_owed_clone_tests.rs"]
mod tests;
