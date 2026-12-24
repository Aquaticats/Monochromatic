//! What:
//!  The act that destroys a clone whose destruction a removal plan marked owed:
//!  its own snapshots,
//!  its head,
//!  and its origin snapshot cleanup.
//! Why:
//!  The finish pass may not write into a plan and may not open a device itself,
//!  so the act lives behind one seam a control answers and the release answers with this machine's typed ZFS device.
//!  A pool that still says the dataset is busy leaves the plan exactly as it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = destroyer.destroyTheOwedClone({ commonDir, plan, probe });
//! ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::the_removals_request_budget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::plan_requests;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::{
    RequestResult,
    SnapshotDestroyDevice,
    send_request,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_name_outcome::{
    NameOutcome,
    SubmittedName,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    ZfsDevice,
};

/// What:
///  What one owed destruction came to.
/// Why:
///  A still-busy pool leaves the record unchanged,
///  a process that cannot see the pool leaves it to the commit service,
///  a destroyed clone carries what happened to its origin snapshot,
///  and a refusal is one line for a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwedDestruction =
///   | 'still-busy'
///   | 'clone-not-visible'
///   | { kind: 'destroyed'; origin }
///   | { kind: 'refused'; said };
/// ```
pub(crate) enum OwedDestruction {
    /// The pool still says the dataset is busy,
    /// so the record stays as it is.
    StillBusy,
    /// This process cannot see the clone's pool,
    /// so it says nothing and leaves the record to the commit service.
    CloneNotVisible,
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
///  A control reaches the pass's order without a ZFS device,
///  and the live answer opens the typed device only when an owed plan reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OwedCloneDestroyer { destroyTheOwedClone(request): OwedDestruction }
/// ```
pub(crate) trait OwedCloneDestroyer {
    /// Destroy the clone one owed plan names and attempt its origin cleanup.
    fn destroy_the_owed_clone(
        &self,
        common_dir: &std::path::Path,
        plan: &DestructionPlan,
        probe: &dyn DatasetReader,
    ) -> OwedDestruction;

    /// Watch the processes one scan saw holding the clone and take the plan up
    /// when they end,
    /// on a thread of its own that does not keep the service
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
pub(crate) struct TheLiveOwedCloneDestroyer {
    /// Whether the service asks for a waiter on the holder processes.
    pub(crate) watch_holders: bool,
    /// The finish pass a waiter runs once its holder processes end.
    pub(super) finish_pass: fn(&std::path::Path) -> Vec<String>,
}

/// What:
///  The live ZFS calls one owed destruction makes,
///  as a seam a control answers without opening the device.
/// Why:
///  A control proves the snapshot names come from the clone's live own snapshots rather than the plan's list,
///  which hourly snapshots can replace while an owed clone waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OwedCloneDevice {
///   listedSnapshots(clone): Array<[string, number]>;
///   destroySnaps(pool, names): void;
///   destroy(name, defer): void;
/// }
/// ```
pub(super) trait OwedCloneDevice: SnapshotDestroyDevice {
    /// Every live snapshot of the clone as its name and creation transaction group.
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError>;

    /// Destroy the clone's head.
    fn destroy(
        &self,
        name: &str,
        defer: bool,
    ) -> Result<(), DeviceError>;
}

impl OwedCloneDevice for ZfsDevice {
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError> {
        let mut listed_snapshots: Vec<(String, u64)> = Vec::new();
        let mut cursor: u64 = 0;
        loop {
            let Some(listed) = self.snapshot_list_next(clone, cursor)? else {
                break;
            };
            cursor = listed.cursor;
            listed_snapshots.push((listed.name, listed.stats.dds_creation_txg));
        }
        return Ok(listed_snapshots);
    }

    fn destroy(
        &self,
        name: &str,
        defer: bool,
    ) -> Result<(), DeviceError> {
        let _reply = ZfsDevice::destroy(self, name, defer)?;
        return Ok(());
    }
}

/// What:
///  Whether `name` answers the plan's clone GUID,
///  refusing with both names and GUIDs when it does not.
/// Why:
///  A plan is filed under its GUID,
///  and a rename leaves another dataset at the recorded name;
///  every listing and destroy reads the name it acts on before touching it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertNameHoldsThePlansGuid(probe, plan, name);
/// ```
fn the_name_holds_the_plans_guid(
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
    name: &str,
) -> Result<(), OwedDestruction> {
    let recorded: &str = plan.facts.clone_dataset.as_str();
    let planned_guid: String = plan.facts.clone_guid.file_name();
    match probe.identity(name) {
        Ok(identity) => {
            let live_guid: String = identity.stats.dds_guid.to_string();
            if DatasetGuid::parse(live_guid.as_str()).ok() == Some(plan.facts.clone_guid) {
                return Ok(());
            }
            return Err(OwedDestruction::Refused {
                said: format!(
                    "the plan records `{recorded}` with GUID `{planned_guid}`, and the name `{name}` answers GUID `{live_guid}`, so the clone's identity could not be proved before its destroy"
                ),
            });
        }
        Err(failure) => {
            return Err(OwedDestruction::Refused {
                said: format!(
                    "the plan records `{recorded}` with GUID `{planned_guid}`, and the name `{name}` could not be read before its destroy ({}), so the clone's identity could not be proved",
                    failure.message()
                ),
            });
        }
    }
}

/// Why one submitted snapshot did not answer destroyed,
/// as words for the refusal.
fn an_undestroyed_snapshot_answer(submitted: &SubmittedName) -> Option<String> {
    return match &submitted.outcome {
        NameOutcome::Destroyed => None,
        NameOutcome::Refused {
            errno,
        } => Some(format!(
            "`{}` was refused with errno {errno}",
            submitted.name
        )),
        NameOutcome::Unknown {
            said,
        } => Some(format!("`{}` answered unknown ({said})", submitted.name)),
    };
}

/// The pool component of the plan's clone dataset name.
fn the_owed_clone_pool(plan: &DestructionPlan) -> Result<&str, OwedDestruction> {
    return match plan.facts.clone_dataset.split_once('/') {
        Some((pool, _rest)) => Ok(pool),
        None => Err(OwedDestruction::Refused {
            said: String::from("the clone dataset name holds no pool"),
        }),
    };
}

/// Whether this process cannot see the plan's pool because the read answers `ENOENT`.
pub(super) fn the_owed_clone_is_unseen(
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
) -> Result<bool, OwedDestruction> {
    let pool: &str = the_owed_clone_pool(plan)?;
    return match probe.identity(pool) {
        Err(failure) if failure.errno == Some(libc::ENOENT) => Ok(true),
        _ => Ok(false),
    };
}

/// Whether the pinned parent still answers the pool.
fn the_parent_answers(
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
) -> Result<(), OwedDestruction> {
    let parent: &str = match plan.facts.clone_dataset.rsplit_once('/') {
        Some((parent, _child)) => parent,
        None => plan.facts.clone_dataset.as_str(),
    };
    return match probe.identity(parent) {
        Ok(_) => Ok(()),
        Err(failure) => Err(OwedDestruction::Refused {
            said: format!(
                "the clone's identity could not be proved before its destroy (the parent `{parent}` could not be read: {})",
                failure.message()
            ),
        }),
    };
}

/// What:
///  The destruction steps over the device seam,
///  leaving the origin cleanup to the caller.
/// Why:
///  The clone's live own snapshots are read from the pool rather than the plan's list,
///  which hourly snapshots can rotate away while the clone waits for its holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try {
///   destroyOwedCloneWith(device, probe, plan);
/// } catch (refusal) {
///   return refusal;
/// }
/// ```
#[cfg(test)]
pub(super) fn destroy_an_owed_clone_with(
    device: &dyn OwedCloneDevice,
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
) -> Result<(), OwedDestruction> {
    if the_owed_clone_is_unseen(probe, plan)? {
        return Err(OwedDestruction::CloneNotVisible);
    }
    return destroy_a_visible_owed_clone_with(device, probe, plan);
}

/// The destruction steps for a process that can see the plan's pool.
pub(super) fn destroy_a_visible_owed_clone_with(
    device: &dyn OwedCloneDevice,
    probe: &dyn DatasetReader,
    plan: &DestructionPlan,
) -> Result<(), OwedDestruction> {
    match the_clone_absence(
        probe,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
    ) {
        Ok(CloneAbsence::Gone) => the_parent_answers(probe, plan)?,
        Ok(CloneAbsence::There {
            name: found_name,
            ..
        }) => {
            let clone_name: String = found_name;
            let pool: &str = the_owed_clone_pool(plan)?;
            the_name_holds_the_plans_guid(probe, plan, clone_name.as_str())?;
            let listed: Vec<(String, u64)> = match device.listed_snapshots(clone_name.as_str()) {
                Ok(listed) => listed,
                Err(error) => {
                    return Err(OwedDestruction::Refused {
                        said: format!(
                            "the clone's own snapshots could not be listed before its destroy ({error})"
                        ),
                    });
                }
            };
            let mut names: Vec<String> = Vec::new();
            for (name, createtxg) in listed {
                if createtxg > plan.facts.clone_createtxg {
                    names.push(name);
                }
            }
            names.sort();
            if !names.is_empty() {
                let requested =
                    match plan_requests(pool, names.as_slice(), the_removals_request_budget()) {
                        Ok(requested) => requested,
                        Err(refusal) => {
                            return Err(OwedDestruction::Refused {
                                said: format!(
                                    "the snapshot destroy could not be planned ({refusal})"
                                ),
                            });
                        }
                    };
                for chunk in requested.chunks() {
                    the_name_holds_the_plans_guid(probe, plan, clone_name.as_str())?;
                    let answer: RequestResult = match send_request(device, pool, chunk.as_slice()) {
                        Ok(answer) => answer,
                        Err(refusal) => {
                            return Err(OwedDestruction::Refused {
                                said: format!(
                                    "the snapshot destroy request could not be built ({refusal})"
                                ),
                            });
                        }
                    };
                    // What: the answer when a non-empty planned chunk was sent.
                    // Why: `plan_requests` never makes an empty chunk, so this arm cannot be reached.
                    let RequestResult::Answered(outcome) = answer else {
                        unreachable!("a planned chunk is never empty, so send_request submits it");
                    };
                    if outcome.errno() == Some(libc::EBUSY) {
                        return Err(OwedDestruction::StillBusy);
                    }
                    let not_destroyed: Option<String> = outcome
                        .names()
                        .iter()
                        .find_map(an_undestroyed_snapshot_answer);
                    if let Some(said) = not_destroyed {
                        return Err(OwedDestruction::Refused {
                            said: format!("the snapshot destroy was refused ({said})"),
                        });
                    }
                }
            }
            the_name_holds_the_plans_guid(probe, plan, clone_name.as_str())?;
            match device.destroy(clone_name.as_str(), false) {
                Ok(()) => {}
                Err(error) if error.errno() == Some(libc::EBUSY) => {
                    return Err(OwedDestruction::StillBusy);
                }
                Err(error) => {
                    return Err(OwedDestruction::Refused {
                        said: format!(
                            "the clone head destroy was refused ({error}) and its plan stays",
                        ),
                    });
                }
            }
            match the_clone_absence(
                probe,
                plan.facts.clone_dataset.as_str(),
                plan.facts.clone_guid,
            ) {
                Ok(CloneAbsence::Gone) => the_parent_answers(probe, plan)?,
                Ok(CloneAbsence::There {
                    name,
                    ..
                }) => {
                    return Err(OwedDestruction::Refused {
                        said: format!("`{name}` still answers after its head destroy"),
                    });
                }
                Ok(CloneAbsence::Reused {
                    ..
                })
                | Err(_) => {
                    return Err(OwedDestruction::Refused {
                        said: String::from(
                            "the clone's absence could not be proved after its head destroy",
                        ),
                    });
                }
            }
        }
        Ok(CloneAbsence::Reused {
            guid,
        }) => {
            return Err(OwedDestruction::Refused {
                said: format!(
                    "the plan records `{}` with GUID `{}`, and the name `{}` now answers another dataset (GUID `{}`), so the clone's identity could not be proved before its destroy",
                    plan.facts.clone_dataset,
                    plan.facts.clone_guid.file_name(),
                    plan.facts.clone_dataset,
                    guid.file_name(),
                ),
            });
        }
        Err(stop) => {
            return Err(OwedDestruction::Refused {
                said: format!(
                    "the clone's identity could not be proved before its destroy ({})",
                    stop.message(),
                ),
            });
        }
    }
    return Ok(());
}
