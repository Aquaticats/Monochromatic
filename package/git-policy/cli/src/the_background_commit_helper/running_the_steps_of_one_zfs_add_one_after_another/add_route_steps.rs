//! What:
//!  The add's steps after the claim,
//!  one per phase:
//!  the empty slot and its identity,
//!  Git's registration and the scan that adopts or clears it,
//!  the checkout snapshot and its inventory,
//!  the clone and its inventory,
//!  the mount request and its verification,
//!  and the fill.
//! Why:
//!  Each step reads the state a kill at the step before it leaves and writes only the facts it confirmed,
//!  so a resume continues from the phase the record names
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The add's writes in one order" and "What the writer confirms before each write").
//!  The steps live apart from the runner so each is one readable unit and the runner only chooses which one runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stepSlot(steps); await stepGit(steps); await stepSnapshot(steps); ...
//! ```

use super::add_proof_unmounted_clone::refuse_a_slot_that_holds_other_entries;
use super::add_proof_clone_written_record::record_what_the_new_clone_counts_as_written;
use super::add_route_report::end_step_with;
use super::add_route_steps_waiting::{finish_mount, resume_the_mount, wait_for_the_mount};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    MountedHere,
    the_mount_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::Steps;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::write_the_record;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::{
    CloneMade,
    ObjectIdentity,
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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;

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
    let (identity, facts): (ObjectIdentity, CloneObjectFacts) = match record.clone_guid {
        Some(guid) => {
            let live: ObjectIdentity = steps
                .device
                .identity_of(record.clone_dataset.as_str())
                .map_err(StepRefusal::refused)?;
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
            (live, read)
        }
        None => match steps.device.identity_of(record.clone_dataset.as_str()) {
            Ok(found) => {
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
            Err(_absent) => {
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
        },
    };
    refuse_a_clone_that_is_not_legacy_from_the_container(steps, &facts)?;
    steps
        .device
        .set_clone_slot(record.clone_dataset.as_str(), steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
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
    if record.phase != Phase::Mounted {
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
        crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::the_clones_mountpoint_failure(
            facts,
            steps.route.container_dataset.as_str(),
        )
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
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(facts.name.as_bytes());
    // What: the container dataset the clone sits under, quoted the same way for its own read.
    // Why:  the second command takes a dataset name, and the same quoting decides its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedContainer = shellQuote(steps.route.container_dataset);
    // ```
    let operand_container: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        steps.route.container_dataset.as_bytes(),
    );
    return Err(StepRefusal::refused(format!(
        "{failure}. What the add left stays as it stands: the claim, the slot, the Git registration, the origin snapshot and the clone at {}. Nothing was destroyed, and a clone this add cannot use is the removal's to settle (plan step 14). Ways forward: as root, read the container's own `mountpoint` (`zfs get mountpoint {operand_name}`) and set it to `legacy` as the design's setup does, then put the clone back under it (`zfs inherit mountpoint {operand_container}`), then run the add again",
        facts.name
    )));
}

/// What:
///  Ask for the mount and verify it at the slot,
///  then move to `mounted`.
/// Why:
///  The slot shows the clone only in this command's own namespace,
///  so the wait reads the mount table through the slot and not the handler's word.
pub fn step_mount(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    if let Some(mount) = the_mount_at(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
    )
    .map_err(StepRefusal::refused)?
    {
        let _verified: crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attached_mount_identity::MountIdentity = mount;
        return resume_the_mount(steps, record);
    }
    if record.phase == Phase::Mounted {
        return Err(StepRefusal::refused(format!(
            "the record says the worktree is mounted, and the slot {} shows no mount of {}; Ways forward: unmount and mount the clone again, then run the add again",
            steps.route.destination.display(),
            record.clone_dataset
        )));
    }
    let Some(guid) = record.clone_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no clone GUID, so the request cannot be filed in the folder of unanswered requests; the claim, the slot and the Git registration stand, and running the add again resumes them",
        )));
    };
    // What: refuse before the request entry or the durable intent is written,
    // so a slot a person wrote into never receives a mount request from an explicit add either.
    // Why: the mount would cover those entries while the clone stands, and the recovery's own mount path checks the same folder.
    refuse_a_slot_that_holds_other_entries(steps.route.destination.as_path(), record)
        .map_err(StepRefusal::refused)?;
    let entry: RequestEntry = RequestEntry {
        guid,
        nonce: record.nonce.clone(),
        operation: MountOperation::Mount,
        written_at: now_iso(),
        outcome: RequestOutcome::Waiting,
        dataset: record.clone_dataset.clone(),
    };
    // What: the entry is written with the request, before the durable intent, and a report that could not write
    //  it does not stop the add.
    // Why:  a wait killed before its deadline must leave the trigger a later command reads, and a `.git` this
    //       command cannot write in costs the trigger rather than the whole add, whose intent still runs the
    //       handler's own event (the design's V15, and L22's cost of the write on every add).
    let published_wait = match RecordedWait::publish(steps.route.common_dir.as_path(), entry) {
        Ok(filed) => Some(filed),
        Err(refusal) => {
            steps.out.borrow_mut().push(format!(
                "the request is not recorded in this repository's folder of unanswered requests, so the next Git command here cannot nudge it: {}",
                refusal.message()
            ));
            None
        }
    };
    steps
        .device
        .request_the_mount(record.clone_dataset.as_str(), &record.nonce)
        .map_err(StepRefusal::refused)?;
    steps.stops.after("mount-intent");
    let wait_cell = std::rc::Rc::new(std::cell::RefCell::new(published_wait));
    let mounted: MountedHere = match wait_for_the_mount(
        steps.route.destination.as_path(),
        record.clone_dataset.as_str(),
        std::rc::Rc::clone(&wait_cell),
    ) {
        Ok(mounted) => mounted,
        Err(refusal) => return Err(StepRefusal::refused(refusal)),
    };
    let recorded_wait = wait_cell.borrow_mut().take();
    let _mount = mounted;
    // What: the answered request's entry goes before the step reports the mount.
    // Why:  a repository whose request was answered returns to the one-`stat` case, and a command's receipt read
    //       would otherwise be the only thing that clears it.
    if let Some(filed) = recorded_wait {
        filed.answered();
    }
    return finish_mount(steps, record);
}

/// What:
///  Fill the mounted clone and mark the record usable.
/// Why:
///  The phase follows the exchange and its verification,
///  so a reader never sees a usable record before the worktree it names is whole.
pub fn step_fill(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<
    Option<crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash>,
    StepRefusal,
>{
    let admin_path: std::path::PathBuf = match record.registration_path() {
        Some(found) => found,
        None => {
            return Err(StepRefusal::refused(String::from(
                "the record names no registration, so the fill has no administrative directory; the claim, the slot and the registration stand, and running the add again resumes them",
            )));
        }
    };
    let Some(capture) = end_step_with(begin_step("zfsReadCapture"), crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture(steps.home_path, steps.route.slot.as_str()))
        .map_err(StepRefusal::refused)?
    else {
        return Err(StepRefusal::refused(format!("the frozen capture for {} is not among the records, so the clone cannot be proven; Ways forward: remove the records and run the add again", steps.route.slot)));
    };
    let Some(pointer) = record.pointer.clone() else {
        return Err(StepRefusal::refused(String::from(
            "the record holds no pointer, so the fill cannot exchange it",
        )));
    };
    let Some(origin_snapshot_guid) = record.origin_snapshot_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no origin snapshot GUID, so the leave-out list cannot be keyed to it",
        )));
    };
    let Some(origin_snapshot_createtxg) = record.origin_snapshot_createtxg else {
        return Err(StepRefusal::refused(String::from(
            "the record names no origin snapshot transaction group, so the leave-out list cannot be keyed to it",
        )));
    };
    let filled: crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::Filled =
        match super::add_fill::fill_the_clone_telling_a_proof_refusal(
            &crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput {
                source: steps.source,
                plan: steps.plan,
                slot: steps.route.slot.as_str(),
                clone_root: steps.route.destination.as_path(),
                common_dir: steps.route.common_dir.as_path(),
                capture: &capture,
                hash_length: steps.source.clean.hash_length,
                pointer: pointer.as_slice(),
                nonce: &record.nonce,
                home: steps.home_path,
                admin_path: admin_path.as_path(),
                context: steps.context,
                real_git: steps.real_git,
                overlay: steps.overlay,
                quiet: steps.quiet,
                stops: steps.stops,
                origin_snapshot: record.origin_snapshot.as_str(),
                origin_snapshot_guid,
                origin_snapshot_createtxg,
                checkout_dataset: steps.route.checkout_dataset.as_str(),
                device: steps.device,
            },
        ) {
            Ok(filled) => filled,
            Err(refusal) => {
                return Err(match refusal.proof {
                    true => StepRefusal::proof(refusal.message),
                    false => StepRefusal::refused(refusal.message),
                });
            }
        };
    record.phase = Phase::Filled;
    write_the_record(steps, record)?;
    steps.stops.after("filled");
    return Ok(filled.trash);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_steps_tests.rs"]
mod tests;
