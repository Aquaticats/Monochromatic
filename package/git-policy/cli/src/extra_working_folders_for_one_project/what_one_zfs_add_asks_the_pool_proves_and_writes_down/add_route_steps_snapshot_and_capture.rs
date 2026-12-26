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
//!  or refuses
//!  sends the add back to today's order:
//!  the capture first,
//!  then the snapshot,
//!  with one line saying so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await stepSnapshot(steps);           // snapshot first, or today's order with an old root half
//! await stepCaptureFromTheSnapshot(steps); // the capture read from the mounted snapshot
//! ```

use super::add_route_origin_snapshot_mount::{
    OriginSnapshotAccess,
    ask_for_the_origin_snapshot_mount,
    installed_root_half_names_the_request,
    origin_snapshot_mount_path,
};
use super::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    say_falling_back_to_the_older_way,
    write_the_record,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    Capture,
    CaptureInput,
    capture_the_source,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    publish_capture,
    read_capture,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::InventoryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    publish_inventory,
    read_inventory,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    clone_inventory_name,
    origin_inventory_name,
};
use std::path::{
    Path,
    PathBuf,
};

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
    return snapshot_and_inventory(steps, record, the_capture_stood);
}

/// Take or verify the checkout snapshot,
/// publish its origin inventory,
/// and move to `snapshotted`.
fn snapshot_and_inventory(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    the_capture_stood: bool,
) -> Result<(), StepRefusal> {
    let origin: ObjectIdentity = match record.origin_snapshot_guid {
        Some(guid) => {
            let live: ObjectIdentity = steps
                .device
                .identity_of(record.origin_snapshot.as_str())
                .map_err(StepRefusal::refused)?;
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
            live
        }
        None => {
            let live: ObjectIdentity = steps
                .device
                .snapshot_the_checkout(
                    steps.route.pool.as_str(),
                    record.origin_snapshot.as_str(),
                    the_capture_stood,
                )
                .map_err(StepRefusal::refused)?;
            record.origin_snapshot_guid = Some(live.guid);
            record.origin_snapshot_createtxg = Some(live.createtxg);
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
        Ok(_recorded) => {}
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
    if !matches!(record.phase, Phase::Cloned | Phase::Mounted) {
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
fn write_the_capture(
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

/// The object name length's format word.
fn object_format_of(
    hash_length: usize,
) -> crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat
{
    return if hash_length == 20 {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1
    } else {
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256
    };
}

/// What:
///  Read the frozen capture from the origin snapshot's read-only mount,
///  or keep the one that already stands.
/// Why:
///  The snapshot is immutable,
///  so the capture describes the very bytes the clone was made from,
///  and a commit or an edit in the live checkout no longer refuses the copy.
///  A resumed add whose snapshot stands and whose capture is missing rebuilds it here.
pub fn step_capture_from_the_snapshot(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    if read_capture(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?
        .is_some()
    {
        steps.stops.hold("capture").map_err(StepRefusal::refused)?;
        return Ok(());
    }
    let root: PathBuf = origin_snapshot_mount_path(record.nonce.as_str());
    if !root.is_dir() {
        return Err(StepRefusal::refused(format!(
            "the origin snapshot mount {} is not there, so the capture cannot be read from the snapshot {}; Ways forward: run the add again so the root half mounts the snapshot, or remove the records and the snapshot and run it again",
            root.display(),
            record.origin_snapshot
        )));
    }
    let Some(admin) = record.registration_path() else {
        return Err(StepRefusal::refused(String::from(
            "the record names no registration, so the capture has no worktree to read its HEAD from",
        )));
    };
    // The snapshot mount is the checkout dataset's root, and the checkout root is where that dataset
    // is mounted, so the copied Git directory keeps the same place below both.
    let relative: &Path = steps
        .source
        .git_dir
        .strip_prefix(steps.route.source_root.as_path())
        .unwrap_or_else(|_| return Path::new(".git"));
    let snapshot_git_dir: PathBuf = root.join(relative);
    let index: PathBuf = snapshot_git_dir.join("index");
    let bytes: Vec<u8> = match std::fs::read(index.as_path()) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the snapshot's index {} cannot be read for the capture ({error})",
                index.display()
            )));
        }
    };
    let metadata: std::fs::Metadata = match std::fs::metadata(index.as_path()) {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the snapshot's index {} cannot be examined ({error})",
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
    let source_head: String = match crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::head_commit(snapshot_git_dir.as_path(), snapshot_git_dir.as_path(), format) {
        Some(found) => found,
        None => steps.source.clean.head_commit.clone(),
    };
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root.as_path(),
        repository: snapshot_git_dir.as_path(),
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
            "the frozen capture cannot be published ({error}); the snapshot stands and its name is recorded, and running the add again resumes it"
        )));
    }
    steps.stops.hold("capture").map_err(StepRefusal::refused)?;
    return Ok(());
}

/// What:
///  Go back to today's order after the root half did not mount the origin snapshot:
///  take the capture from the live checkout first,
///  then take the snapshot and the clone again,
///  and print the one line that says so.
/// Why:
///  A root half older than this request,
///  one that does not answer in its time,
///  or one that refuses must never make the add fail or run slower than today,
///  so the add clears what this attempt made and takes today's order.
pub fn fall_back_to_todays_order(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    detail: &str,
) -> Result<(), StepRefusal> {
    say_falling_back_to_the_older_way(steps, reason, detail);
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
    record.clone_guid = None;
    record.clone_createtxg = None;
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
    record.origin_snapshot_guid = None;
    record.origin_snapshot_createtxg = None;
    record.origin_dataset = None;
    record.origin_dataset_guid = None;
    if record.phase == Phase::Cloned {
        record.phase = Phase::Registered;
    }
    write_the_record(steps, record)?;
    for name in [
        origin_inventory_name(steps.route.slot.as_str()),
        clone_inventory_name(steps.route.slot.as_str()),
    ] {
        let path: PathBuf = steps.home_path.join(name.as_str());
        match std::fs::remove_file(path.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(StepRefusal::refused(format!(
                    "the inventory {} cannot be cleared for today's order ({error})",
                    path.display()
                )));
            }
        }
    }
    let the_capture_stood: bool = write_the_capture(steps, record)?;
    snapshot_and_inventory(steps, record, the_capture_stood)?;
    return crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_route_steps::step_clone(steps, record);
}

/// Ask for the snapshot's read-only mount and read the capture from it,
/// or go back to today's order with one line.
/// Why:
///  The attempts loop calls one step for the pair,
///  so the decision between the new order and today's stays in one place.
pub fn step_origin_snapshot_mount(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let access: OriginSnapshotAccess = ask_for_the_origin_snapshot_mount(steps, record)?;
    return match access {
        OriginSnapshotAccess::Mounted(_root) => Ok(()),
        OriginSnapshotAccess::Today {
            reason,
            detail,
        } => fall_back_to_todays_order(steps, record, reason.as_str(), detail.as_str()),
    };
}
