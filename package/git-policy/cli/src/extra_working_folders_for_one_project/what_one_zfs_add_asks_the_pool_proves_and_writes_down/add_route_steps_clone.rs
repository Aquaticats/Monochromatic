//! What:
//!  The add's clone step:
//!  make the clone when it is not there,
//!  adopt it when only its record is missing,
//!  publish its inventory,
//!  and ask for its mount.
//! Why:
//!  It stands here beside the pool answers and the record it writes,
//!  so the folder that runs the steps can use it without this folder using the runner back.
//!  A successful clone does not imply a mount,
//!  and the request is what the handler sweeps for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stepClone(steps, record); // makes or adopts the clone, publishes its inventory
//! ```

use super::add_proof_clone_written_record::record_what_the_new_clone_counts_as_written;
use super::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture;
use super::add_zfs_pool_answers::{
    CloneMade,
    ObjectIdentity,
    ObjectIdentityReading,
    the_clones_mountpoint_failure,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::InventoryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    publish_inventory,
    read_inventory,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts;

/// What:
///  Make the clone when it is not there,
///  adopt it when only its record is missing,
///  publish its inventory,
///  and ask for its mount.
/// Why:
///  A successful clone does not imply a mount,
///  and the request is what the handler sweeps for.
pub fn step_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let recorded: Option<(ObjectIdentity, CloneObjectFacts)> = match record.clone_guid {
        Some(guid) => match steps.device.identity_reading(record.clone_dataset.as_str()) {
            ObjectIdentityReading::Present(live) => {
                if live.guid != guid {
                    return Err(StepRefusal::refused(format!(
                        "the clone {} answers GUID {}, and the record names {}; Ways forward: inspect the dataset, then run the add again",
                        record.clone_dataset,
                        live.guid.file_name(),
                        guid.file_name()
                    )));
                }
                let read: CloneObjectFacts = steps
                    .device
                    .facts_of(record.clone_dataset.as_str())
                    .map_err(StepRefusal::refused)?;
                Some((live, read))
            }
            // Below phase `mounted`, the pool's ENOENT means the clone is not made yet.
            ObjectIdentityReading::Absent(_) if record.phase.order() < Phase::Mounted.order() => {
                record.clone_guid = None;
                record.clone_createtxg = None;
                None
            }
            ObjectIdentityReading::Absent(reason) | ObjectIdentityReading::Refused(reason) => {
                return Err(StepRefusal::refused(reason));
            }
        },
        None => None,
    };
    let (identity, facts): (ObjectIdentity, CloneObjectFacts) = match recorded {
        Some(pair) => pair,
        None => match steps.device.identity_reading(record.clone_dataset.as_str()) {
            ObjectIdentityReading::Present(found) => {
                if !the_clone_came_from(found, steps, record)? {
                    return Err(StepRefusal::refused(format!(
                        "the dataset {} already stands and does not come from {}, so nothing proves it is this add's; Ways forward: remove or rename it, then run the add again",
                        record.clone_dataset, record.origin_snapshot
                    )));
                }
                let read: CloneObjectFacts = steps
                    .device
                    .facts_of(record.clone_dataset.as_str())
                    .map_err(StepRefusal::refused)?;
                (found, read)
            }
            ObjectIdentityReading::Absent(_) => {
                let made: CloneMade = steps
                    .device
                    .clone_the_origin(
                        record.clone_dataset.as_str(),
                        record.origin_snapshot.as_str(),
                    )
                    .map_err(StepRefusal::refused)?;
                record.clone_guid = Some(made.identity.guid);
                record.clone_createtxg = Some(made.identity.createtxg);
                record_what_the_new_clone_counts_as_written(steps, record);
                steps.stops.after("clone");
                (made.identity, made.facts)
            }
            ObjectIdentityReading::Refused(reason) => {
                return Err(StepRefusal::refused(reason));
            }
        },
    };
    refuse_a_clone_that_is_not_legacy_from_the_container(steps, &facts)?;
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note(
        "cloneMade",
        "yes",
    );
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::remove_note(
        "whyNoClone",
    );
    // What: the slot is written here only when no origin snapshot mount request follows.
    // Why:  a new-order add sends the slot and that request in one property request after the clone's record,
    //  and an add that does not ask for the request (an older root half, or a refused one turned back) still needs the slot.
    let mount_request_follows: bool = read_capture(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?
        .is_none();
    if !mount_request_follows {
        steps
            .device
            .set_clone_slot(record.clone_dataset.as_str(), steps.route.slot.as_str())
            .map_err(StepRefusal::refused)?;
    }
    record.clone_guid = Some(identity.guid);
    record.clone_createtxg = Some(identity.createtxg);
    let inventory = steps
        .device
        .clone_inventory(record.clone_dataset.as_str(), steps.pool_guid, identity)
        .map_err(StepRefusal::refused)?;
    match read_inventory(
        steps.home_path,
        steps.route.slot.as_str(),
        InventoryKind::Clone,
    ) {
        Ok(_recorded) => {}
        Err(RecordRefusalAtTheFile::Missing) => {
            // The clone's own history is the transferred set only while it holds
            // no snapshot of its own, so a rebuild after one refuses.
            if !inventory.entries.is_empty() {
                return Err(StepRefusal::refused(format!(
                    "the clone {} holds snapshots of its own and its initial inventory is missing, so what it started from can no longer be proven; Ways forward: inspect the clone and remove it, then run the add again",
                    record.clone_dataset
                )));
            }
            if let Err(error) = publish_inventory(
                steps.home,
                steps.route.slot.as_str(),
                InventoryKind::Clone,
                &inventory,
            ) {
                return Err(StepRefusal::refused(format!(
                    "the clone's inventory cannot be published ({error}); the clone stands and its identity is recorded, and running the add again resumes it"
                )));
            }
        }
        Err(refusal) => {
            return Err(StepRefusal::refused(refusal.message(
                &steps.home_path.join(
                    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::clone_inventory_name(
                        steps.route.slot.as_str(),
                    ),
                ),
            )));
        }
    }
    // Rechecking the clone's identity cannot undo its mount. The next step
    // verifies the live mount before it accepts the recorded fill or exchange.
    if matches!(
        record.phase,
        Phase::Claimed | Phase::Slot | Phase::Registered | Phase::Snapshotted
    ) {
        record.phase = Phase::Cloned;
    }
    write_the_record(steps, record)?;
    steps.stops.after("clone-inventory");
    return Ok(());
}

/// Whether a dataset that answers the clone's name came from this add's origin.
fn the_clone_came_from(
    found: ObjectIdentity,
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    let _identity: ObjectIdentity = found;
    let origin: Option<String> = steps
        .device
        .origin_of(record.clone_dataset.as_str())
        .map_err(StepRefusal::refused)?;
    return Ok(origin.as_deref() == Some(record.origin_snapshot.as_str()));
}

/// What:
///  Report a clone whose `mountpoint` is not `legacy` inherited from the container,
///  and say what the add left.
/// Why:
///  A container root changed in the interval between the preflight and the clone request reaches the clone,
///  so the add learns it from the clone's own reply rather than from a mount wait that would time out
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
///  The add destroys nothing:
///  a wrong clone stands until the removal's settle step,
///  plan step 14.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = theClonesMountpointFailure(facts, container);
/// if (failure) throw new Error(`${failure}. ${whatTheAddLeft}`);
/// ```
fn refuse_a_clone_that_is_not_legacy_from_the_container(
    steps: &Steps<'_>,
    facts: &CloneObjectFacts,
) -> Result<(), StepRefusal> {
    let Some(failure) =
        the_clones_mountpoint_failure(facts, steps.route.container_dataset.as_str())
    else {
        return Ok(());
    };
    // What: the clone's name quoted for a shell, because the two reads the sentence prints name it as an operand.
    // Why:  a dataset name may hold a space, and a name printed bare is a word a shell splits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedName = shellQuote(facts.name);
    // ```
    let operand_name: String =
        monochromatic_quoting_a_word_for_every_shell::shell_quotes::operand_after_the_end_of_options(facts.name.as_bytes());
    // What: the container dataset the clone sits under, quoted the same way for its own read.
    // Why:  the second command takes a dataset name, and the same quoting decides its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedContainer = shellQuote(steps.route.container_dataset);
    // ```
    let operand_container: String = monochromatic_quoting_a_word_for_every_shell::shell_quotes::operand_after_the_end_of_options(
        steps.route.container_dataset.as_bytes(),
    );
    return Err(StepRefusal::refused(format!(
        "{failure}. What the add left stays as it stands: the claim, the slot, the Git registration, the origin snapshot and the clone at {}. Nothing was destroyed, and a clone this add cannot use is the removal's to settle (plan step 14). Ways forward: as root, read the container's own `mountpoint` (`zfs get mountpoint {operand_name}`) and set it to `legacy` as the design's setup does, then put the clone back under it (`zfs inherit mountpoint {operand_container}`), then run the add again",
        facts.name
    )));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_steps_clone_tests.rs"]
mod tests;
