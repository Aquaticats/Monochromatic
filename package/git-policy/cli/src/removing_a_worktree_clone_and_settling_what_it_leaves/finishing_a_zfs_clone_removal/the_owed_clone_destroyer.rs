//! What:
//!  The act that destroys a clone whose destruction a removal plan marked owed:
//!  its own snapshots, its head, and its origin snapshot cleanup.
//! Why:
//!  The finish pass may not write into a plan and may not open a device itself,
//!  so the act lives behind one seam a control answers and the release answers
//!  with this machine's typed ZFS device.
//!  A pool that still says the dataset is busy leaves the plan exactly as it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = destroyer.destroyTheOwedClone({ commonDir, plan, probe });
//! ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::an_existing_cleanup_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::origin_cleanup_attempt::{
    CleanupAttempt,
    CleanupOutcome,
    attempt_the_cleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_lines::{
    line_of_a_block,
    line_of_a_destruction,
    the_reason_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::now_with_offset;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;

/// What:
///  What one owed destruction came to.
/// Why:
///  A still-busy pool leaves the record unchanged, a destroyed clone carries
///  what happened to its origin snapshot, and a refusal is one line for a
///  person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwedDestruction = 'still-busy' | { kind: 'destroyed'; origin } | { kind: 'refused'; said };
/// ```
pub enum OwedDestruction {
    /// The pool still says the dataset is busy, so the record stays as it is.
    StillBusy,
    /// The clone is destroyed and its origin cleanup was attempted.
    Destroyed {
        /// What the origin cleanup attempt did.
        origin: OriginCleanupDone,
    },
    /// The destruction was refused and the record stays.
    Refused {
        /// What refused.
        said: String,
    },
}

/// What:
///  The seam one finish pass destroys an owed clone through.
/// Why:
///  A control reaches the pass's order without a ZFS device, and the live
///  answer opens the typed device only when an owed plan reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OwedCloneDestroyer { destroyTheOwedClone(request): OwedDestruction }
/// ```
pub trait OwedCloneDestroyer {
    /// Destroy the clone one owed plan names and attempt its origin cleanup.
    fn destroy_the_owed_clone(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        probe: &dyn DatasetReader,
    ) -> OwedDestruction;

    /// Watch the processes one scan saw holding the clone and take the plan up
    /// when they end, on a thread of its own that does not keep the service
    /// alive and wakes on each pidfd rather than asking in a loop.
    fn watch_the_owed_holders(
        &self,
        _common_dir: &std::path::Path,
        _plan: &DestructionPlan,
        _holder_tasks: &[std::path::PathBuf],
    ) {
    }
}

/// The release answer over this machine's ZFS device.
pub struct TheLiveOwedCloneDestroyer {
    /// Whether the service asks for a waiter on the holder processes.
    pub watch_holders: bool,
}

/// The plans one process is already watching.
/// Why:
///  Every commit while a holder runs would otherwise start another waiter on
///  the same plan, so one waiter stands for one plan at a time.
fn watched_plans() -> &'static std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>> {
    static WATCHED: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>>,
    > = std::sync::OnceLock::new();
    return WATCHED.get_or_init(|| return std::sync::Mutex::new(std::collections::HashSet::new()));
}

/// Claim the one waiter for a plan, or say one already watches it.
fn claim_the_watch(key: &std::path::Path) -> bool {
    let Ok(mut held) = watched_plans().lock() else {
        return false;
    };
    return held.insert(key.to_path_buf());
}

/// Forget the plan a waiter watched.
fn forget_the_watch(key: &std::path::Path) {
    if let Ok(mut held) = watched_plans().lock() {
        held.remove(key);
    }
}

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
        let spawned = std::thread::Builder::new()
            .name(String::from("owed-clone-watcher"))
            .spawn(move || {
                opened.wait_until_all_ended();
                // Forget before the pass runs, so a new holder the pass sees can start the next waiter.
                forget_the_watch(watched.as_path());
                let _lines = crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live(
                    owned_common.as_path(),
                );
            });
        if spawned.is_err() {
            forget_the_watch(key.as_path());
        }
    }
    fn destroy_the_owed_clone(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        probe: &dyn DatasetReader,
    ) -> OwedDestruction {
        let device: ZfsDevice = match ZfsDevice::open() {
            Ok(device) => device,
            Err(error) => {
                return OwedDestruction::Refused {
                    said: format!("the ZFS device could not be opened ({error})"),
                };
            }
        };
        match the_clone_absence(
            probe,
            plan.facts.clone_dataset.as_str(),
            plan.facts.clone_guid,
        ) {
            Ok(CloneAbsence::Gone) => {}
            Ok(CloneAbsence::There {
                ..
            }) => {
                let pool: &str = match plan.facts.clone_dataset.split_once('/') {
                    Some((pool, _rest)) => pool,
                    None => {
                        return OwedDestruction::Refused {
                            said: String::from("the clone dataset name holds no pool"),
                        };
                    }
                };
                let names: Vec<String> = plan
                    .named_snapshots()
                    .into_iter()
                    .map(|snapshot| return snapshot.name)
                    .collect();
                if !names.is_empty() {
                    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
                    match device.destroy_snaps(pool, refs.as_slice()) {
                        Ok(_) => {}
                        Err(error) if error.errno() == Some(libc::EBUSY) => {
                            return OwedDestruction::StillBusy;
                        }
                        Err(error) => {
                            return OwedDestruction::Refused {
                                said: format!("the snapshot destroy was refused ({error})"),
                            };
                        }
                    }
                }
                match device.destroy(plan.facts.clone_dataset.as_str(), false) {
                    Ok(_) => {}
                    Err(error) if error.errno() == Some(libc::EBUSY) => {
                        return OwedDestruction::StillBusy;
                    }
                    Err(error) => {
                        return OwedDestruction::Refused {
                            said: format!(
                                "the clone head destroy was refused ({error}) and its plan stays",
                            ),
                        };
                    }
                }
                match the_clone_absence(
                    probe,
                    plan.facts.clone_dataset.as_str(),
                    plan.facts.clone_guid,
                ) {
                    Ok(CloneAbsence::Gone) => {}
                    Ok(CloneAbsence::There {
                        name,
                        ..
                    }) => {
                        return OwedDestruction::Refused {
                            said: format!("`{name}` still answers after its head destroy"),
                        };
                    }
                    Ok(CloneAbsence::Reused {
                        ..
                    })
                    | Err(_) => {
                        return OwedDestruction::Refused {
                            said: String::from(
                                "the clone's absence could not be proved after its head destroy",
                            ),
                        };
                    }
                }
            }
            Ok(CloneAbsence::Reused {
                ..
            })
            | Err(_) => {
                return OwedDestruction::Refused {
                    said: String::from("the clone's identity could not be proved before its destroy"),
                };
            }
        }
        let now: String = now_with_offset();
        let origin: OriginCleanupDone = attempt_the_origin_cleanup_now(
            common_dir,
            plan,
            &device,
            now.as_str(),
        );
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
    let Some(own_name) = plan
        .facts
        .origin_snapshot
        .rsplit_once('@')
        .map(|pair| return pair.1)
    else {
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
    let reads: LiveRemovalReads = match LiveRemovalReads::open() {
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
                .map(|name| return line_of_a_destruction(name.as_str()));
            OriginCleanupDone::Finished {
                snapshot: destroyed,
                line,
            }
        }
        CleanupOutcome::Blocked {
            record: next,
            detail,
        } => {
            let reason: BlockReason = next
                .block
                .map_or(BlockReason::Refused, |block| return block.reason);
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
