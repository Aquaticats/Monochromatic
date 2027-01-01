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
use super::add_route_report::end_step_with;
use super::add_route_steps_waiting::{finish_mount, resume_the_mount, wait_for_the_mount};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_mount::{
    PreparedOriginSnapshotUnmount,
    prepare_origin_snapshot_unmount,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    MountedHere,
    the_mount_at,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::marker_is_ours;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::Steps;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::write_the_record;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_during_a_wait::RecordedWait;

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
    // A fill whose marker stands may have changed the clone before it stopped,
    // so a resumed add proves the tree and keeps it rather than filling over a person's edits.
    if marker_is_ours(steps.home_path, steps.route.slot.as_str(), &record.nonce)
        .map_err(StepRefusal::refused)?
    {
        return resume_the_mount(steps, record);
    }
    return finish_mount(steps, record);
}

/// What:
///  Fill the mounted clone and mark the record usable.
/// Why:
///  The phase follows the exchange and its verification,
///  so a reader never sees a usable record before the worktree it names is whole.
pub(crate) fn step_fill(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    mut start_unmount: Option<&mut dyn FnMut(PreparedOriginSnapshotUnmount)>,
) -> Result<
    Option<crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash>,
    StepRefusal,
>{
    give_way_if_asked().map_err(StepRefusal::refused)?;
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
    let snapshot_mount: std::path::PathBuf =
        crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path(record.nonce.as_str());
    // An add whose root half is older or does not answer goes on with no snapshot mounted, so the checkout is asked too.
    // The snapshot answers truly for what it holds even after the checkout changes, so it stays in inherited_from while its mount stands.
    let mut inherited_from: Vec<&std::path::Path> = Vec::new();
    if snapshot_mount.is_dir() {
        inherited_from.push(snapshot_mount.as_path());
    }
    inherited_from.push(steps.route.source_root.as_path());
    let prepared: Option<PreparedOriginSnapshotUnmount> =
        if start_unmount.is_some() && snapshot_mount.is_dir() {
            Some(prepare_origin_snapshot_unmount(
                steps.route.source_root.as_path(),
                record,
            )?)
        } else {
            None
        };
    let mut prepared_for_start: Option<PreparedOriginSnapshotUnmount> = prepared;
    let mut start_the_unmount = || {
        if let (Some(request), Some(start)) =
            (prepared_for_start.take(), start_unmount.as_deref_mut())
        {
            start(request);
        }
    };
    let filled: crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::Filled =
        match super::add_fill::fill_the_clone_telling_a_proof_refusal(
            &crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput {
                source: steps.source,
                plan: steps.plan,
                slot: steps.route.slot.as_str(),
                clone_root: steps.route.destination.as_path(),
                inherited_from: inherited_from.as_slice(),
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
            },
            Some(&mut start_the_unmount),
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
