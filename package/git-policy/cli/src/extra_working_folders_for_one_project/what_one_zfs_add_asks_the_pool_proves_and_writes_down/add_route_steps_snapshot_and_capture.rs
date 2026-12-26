//! What:
//!  The add's third step:
//!  the checkout snapshot,
//!  the frozen capture the clone is proved against,
//!  and the origin inventory published beside them.
//! Why:
//!  The owner chose on 2026-12-25 that the capture is read from the snapshot itself
//!  (`doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md`),
//!  so a commit or an edit in the live checkout no longer refuses the copy.
//!  The snapshot comes first,
//!  the root half mounts it read-only,
//!  and the capture is read from that mount.
//!  A root half that does not know this request,
//!  does not answer in its time,
//!  or refuses sends the add back to today's order:
//!  the capture first,
//!  then the snapshot,
//!  with one line saying so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stepSnapshot(steps);           // snapshot first, or today's order with an old root half
//! await stepCaptureFromTheSnapshot(steps); // the capture read from the mounted snapshot
//! ```

use super::add_route_origin_snapshot_receipts::installed_root_half_names_the_request;

use super::add_route_steps_facts_and_refusal::StepRefusal;
use super::add_route_steps_facts_and_refusal::Steps;
use super::add_route_steps_facts_and_refusal::say_falling_back_to_the_older_way;
use super::add_route_steps_facts_and_refusal::the_way_to_finish_a_whole_worktree;
use super::add_route_steps_facts_and_refusal::write_the_record;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::Capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CaptureInput;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::capture_the_source;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::publish_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::the_publication_ran;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::InventoryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::RecordRefusalAtTheFile;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::publish_inventory;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_inventory;

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::origin_inventory_name;

use std::path::PathBuf;

/// Take the checkout snapshot,
/// publish its inventory,
/// and move to `snapshotted`.
/// Why:
///  A fresh attempt takes the snapshot first when the root half can mount it read-only,
///  and in today's order when it cannot,
///  with one line saying which.
pub fn step_snapshot(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let capture_stands: bool = read_capture(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?
        .is_some();
    let snapshot_stands: bool = record.origin_snapshot_guid.is_some();
    // What: an add whose exchange already happened refuses when its capture is gone.
    // Why:  the clone may hold work a person wrote, and the new order's fallback would destroy it;
    //  this is the base release's refusal, before any mount request or destroy.
    let publication_ran: bool = match record.registration_path() {
        Some(admin) => the_publication_ran(admin.as_path()),
        None => false,
    };
    if !capture_stands
        && snapshot_stands
        && (record.phase.order() >= Phase::Mounted.order() || publication_ran)
    {
        if publication_ran {
            // A mount that cannot be read counts as none: the mount command the refusal names then says that it already is.
            let mounted: bool = matches!(
                the_mount_at(
                    steps.route.destination.as_path(),
                    record.clone_dataset.as_str()
                ),
                Ok(Some(_))
            );
            return Err(StepRefusal::refused(the_way_to_finish_a_whole_worktree(
                steps, record, mounted,
            )));
        }
        return Err(StepRefusal::refused(format!(
            "the snapshot {} stands and the frozen capture that proves it is gone, so nothing can compare the clone with the source; Ways forward: inspect the snapshot, remove it and the records, then run the add again",
            record.origin_snapshot
        )));
    }
    let todays_order: bool = if capture_stands || snapshot_stands {
        // A standing capture was taken before its snapshot, and a standing snapshot
        // without a capture is the new order's own resume.
        capture_stands
    } else {
        match installed_root_half_names_the_request() {
            Ok(true) => false,
            Ok(false) => {
                say_falling_back_to_the_older_way(
                    steps,
                    "the installed root half does not know the origin snapshot mount request",
                    "the installed root half does not know the origin snapshot mount request, so this add takes the capture before the snapshot as earlier releases did",
                );
                true
            }
            Err(said) => {
                say_falling_back_to_the_older_way(
                    steps,
                    "the installed root half cannot be asked whether it mounts the origin snapshot",
                    format!(
                        "the installed root half cannot be asked whether it mounts an origin snapshot ({said}), so this add takes the capture before the snapshot as earlier releases did"
                    )
                    .as_str(),
                );
                true
            }
        }
    };
    let the_capture_stood: bool = if todays_order {
        write_the_capture(steps, record)?
    } else {
        false
    };
    return snapshot_and_inventory(steps, record, the_capture_stood, !todays_order);
}

/// Take or verify the checkout snapshot,
/// publish its origin inventory,
/// and move to `snapshotted`.
pub(super) fn snapshot_and_inventory(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    the_capture_stood: bool,
    adopt_standing_snapshot: bool,
) -> Result<(), StepRefusal> {
    steps
        .stops
        .hold("before-snapshot")
        .map_err(StepRefusal::refused)?;
    let recorded: Option<ObjectIdentity> = match record.origin_snapshot_guid {
        Some(guid) => match steps
            .device
            .identity_reading(record.origin_snapshot.as_str())
        {
            ObjectIdentityReading::Present(live) => {
                if live.guid != guid || Some(live.createtxg) != record.origin_snapshot_createtxg {
                    return Err(StepRefusal::refused(format!(
                        "the snapshot {} answers GUID {} at transaction group {}, and the record names {} at {}; Ways forward: inspect the snapshot, then run the add again or remove the records by hand",
                        record.origin_snapshot,
                        live.guid.file_name(),
                        live.createtxg,
                        guid.file_name(),
                        match record.origin_snapshot_createtxg {
                            Some(txg) => txg.to_string(),
                            None => String::from("none"),
                        }
                    )));
                }
                Some(live)
            }
            // Below phase `mounted`, the pool's ENOENT means the snapshot is not made yet.
            ObjectIdentityReading::Absent(_) if record.phase.order() < Phase::Mounted.order() => {
                // What: the origin inventory of a snapshot the pool no longer holds goes before a new snapshot is taken.
                // Why:  a new snapshot must never stand beside the old snapshot's inventory,
                //  because the removal proof compares that inventory with the record's new snapshot GUID.
                clear_the_origin_inventory(steps)?;
                record.origin_snapshot_guid = None;
                record.origin_snapshot_createtxg = None;
                record.origin_dataset = None;
                record.origin_dataset_guid = None;
                None
            }
            ObjectIdentityReading::Absent(reason) | ObjectIdentityReading::Refused(reason) => {
                return Err(StepRefusal::refused(reason));
            }
        },
        None => None,
    };
    let origin: ObjectIdentity = match recorded {
        Some(live) => live,
        None => {
            let live: ObjectIdentity = steps
                .device
                .snapshot_the_checkout(
                    steps.route.pool.as_str(),
                    record.origin_snapshot.as_str(),
                    the_capture_stood || adopt_standing_snapshot,
                )
                .map_err(StepRefusal::refused)?;
            record.origin_snapshot_guid = Some(live.guid);
            record.origin_snapshot_createtxg = Some(live.createtxg);
            steps.stops.after("snapshot-taken");
            live
        }
    };
    let inventory = steps
        .device
        .origin_inventory(
            steps.route.checkout_dataset.as_str(),
            steps.pool_guid,
            steps.checkout_guid,
            record.origin_snapshot.as_str(),
            origin,
        )
        .map_err(StepRefusal::refused)?;
    match read_inventory(
        steps.home_path,
        steps.route.slot.as_str(),
        InventoryKind::Origin,
    ) {
        Ok(published) => {
            // What: an inventory whose bound is another snapshot is replaced for this add's current snapshot.
            // Why:  records left by an earlier release can hold the old snapshot's inventory,
            //  and a removal later refuses while the inventory names another GUID.
            let names_another_snapshot: bool = published.bounds_guid != origin.guid
                || published.bounds_createtxg != origin.createtxg;
            if names_another_snapshot {
                clear_the_origin_inventory(steps)?;
                if let Err(error) = publish_inventory(
                    steps.home,
                    steps.route.slot.as_str(),
                    InventoryKind::Origin,
                    &inventory,
                ) {
                    return Err(StepRefusal::refused(format!(
                        "the origin inventory cannot be published ({error}); the snapshot stands and its name is recorded, and running the add again resumes it"
                    )));
                }
            }
        }
        Err(RecordRefusalAtTheFile::Missing) => {
            if let Err(error) = publish_inventory(
                steps.home,
                steps.route.slot.as_str(),
                InventoryKind::Origin,
                &inventory,
            ) {
                return Err(StepRefusal::refused(format!(
                    "the origin inventory cannot be published ({error}); the snapshot stands and its name is recorded, and running the add again resumes it"
                )));
            }
        }
        Err(refusal) => {
            return Err(StepRefusal::refused(
                refusal.message(
                    &steps
                        .home_path
                        .join(origin_inventory_name(steps.route.slot.as_str())),
                ),
            ));
        }
    }
    record.origin_dataset = Some(steps.route.checkout_dataset.clone());
    record.origin_dataset_guid = Some(steps.checkout_guid);
    // Rechecking a snapshot after a kill must not move the record back
    // behind an existing clone or a mount whose exchange is already prepared.
    if matches!(
        record.phase,
        Phase::Claimed | Phase::Slot | Phase::Registered | Phase::Snapshotted
    ) {
        record.phase = Phase::Snapshotted;
    }
    write_the_record(steps, record)?;
    steps.stops.after("snapshot");
    steps.stops.after("origin-inventory");
    return Ok(());
}

/// What:
///  Take and publish the frozen capture before the snapshot,
///  or use the one an earlier run published.
///  The answer says whether one stood before this run.
/// Why:
///  Today's order must keep the capture before the snapshot,
///  so a run that finds a snapshot but no capture has lost the only proof its clone can be compared with.
pub(super) fn write_the_capture(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    let standing: Option<Capture> =
        read_capture(steps.home_path, steps.route.slot.as_str()).map_err(StepRefusal::refused)?;
    if standing.is_some() {
        steps.stops.hold("capture").map_err(StepRefusal::refused)?;
        return Ok(true);
    }
    if record.origin_snapshot_guid.is_some() {
        return Err(StepRefusal::refused(format!(
            "the snapshot {} stands and the frozen capture that proves it is gone, so nothing can compare the clone with the source; Ways forward: inspect the snapshot, remove it and the records, then run the add again",
            record.origin_snapshot
        )));
    }
    let Some(admin) = record.registration_path() else {
        return Err(StepRefusal::refused(String::from(
            "the record names no registration, so the capture has no worktree to read its HEAD from",
        )));
    };
    let index: PathBuf = steps.source.git_dir.join("index");
    let bytes: Vec<u8> = match std::fs::read(index.as_path()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the source's index {} cannot be read for the capture ({error})",
                index.display()
            )));
        }
    };
    let metadata: std::fs::Metadata = match std::fs::metadata(index.as_path()) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the source's index {} cannot be examined ({error})",
                index.display()
            )));
        }
    };
    let format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat =
        object_format_of(steps.source.clean.hash_length);
    let Some(head) = crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::head_commit(admin.as_path(), steps.route.common_dir.as_path(), format) else {
        return Err(StepRefusal::refused(String::from(
            "the new worktree's HEAD names no commit, so the capture cannot record what the add checks out",
        )));
    };
    let source_head: String = steps.source.clean.head_commit.clone();
    let input: CaptureInput<'_> = CaptureInput {
        source_root: steps.route.source_root.as_path(),
        repository: steps.route.common_dir.as_path(),
        index_bytes: bytes.as_slice(),
        index_mtime: (
            std::os::unix::fs::MetadataExt::mtime(&metadata),
            std::os::unix::fs::MetadataExt::mtime_nsec(&metadata) as u32,
        ),
        hash_length: steps.source.clean.hash_length,
        nonce: &record.nonce,
        head,
        source_head,
        checkout_guid: steps.checkout_guid,
    };
    let capture: Capture = capture_the_source(&input).map_err(StepRefusal::refused)?;
    if let Err(error) = publish_capture(steps.home, steps.route.slot.as_str(), &capture) {
        return Err(StepRefusal::refused(format!(
            "the frozen capture cannot be published ({error}); nothing was mutated beyond the registration, and running the add again resumes it"
        )));
    }
    steps.stops.hold("capture").map_err(StepRefusal::refused)?;
    return Ok(false);
}

/// What:
///  Remove the origin inventory an earlier snapshot left for this slot,
///  when one stands.
/// Why:
///  A new snapshot must never stand beside the old snapshot's inventory,
///  so the stale file goes before the pool writes the new snapshot.
fn clear_the_origin_inventory(steps: &Steps<'_>) -> Result<(), StepRefusal> {
    let path: PathBuf = steps
        .home_path
        .join(origin_inventory_name(steps.route.slot.as_str()));
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StepRefusal::refused(format!(
            "the old origin inventory {} cannot be removed ({error}), so a new snapshot was not taken",
            path.display()
        ))),
    };
}

/// The object name length's format word.
pub(super) fn object_format_of(
    hash_length: usize,
) -> crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat
{
    return if hash_length == 20 {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1
    } else {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256
    };
}
