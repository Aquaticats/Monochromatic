//! What:
//!  The capture read from the origin snapshot's mount and the fallback to today's order.
//! Why:
//!  These run after the snapshot mount is asked for,
//!  apart from the snapshot and inventory themselves.

use super::add_route_origin_snapshot_mount::OriginSnapshotAccess;
use super::add_route_origin_snapshot_mount::ask_for_the_origin_snapshot_mount;
use super::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use super::add_route_steps_facts_and_refusal::StepRefusal;
use super::add_route_steps_facts_and_refusal::Steps;
use super::add_route_steps_facts_and_refusal::say_falling_back_to_the_older_way;
use super::add_route_steps_facts_and_refusal::write_the_record;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::Capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CaptureInput;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::capture_the_source;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::publish_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::clone_inventory_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::origin_inventory_name;
use std::path::Path;
use std::path::PathBuf;
use super::add_route_steps_snapshot_and_capture::snapshot_and_inventory;
use super::add_route_steps_capture_before_the_snapshot::write_the_capture;
use super::add_route_steps_capture_before_the_snapshot::object_format_of;

/// What:
///  Read the frozen capture from the origin snapshot's read-only mount,
///  or keep the one that already stands.
/// Why:
///  The snapshot is immutable,
///  so the capture describes the very bytes the clone was made from,
///  and a commit or an edit in the live checkout no longer refuses the copy.
///  A resumed add whose snapshot stands and whose capture is missing rebuilds it here.
///  The answer says whether this call read the capture from the snapshot now.
pub(crate) fn step_capture_from_the_snapshot(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    if read_capture(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?
        .is_some()
    {
        steps.stops.hold("capture").map_err(StepRefusal::refused)?;
        return Ok(false);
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
    let relative: &Path = match steps
        .source
        .git_dir
        .strip_prefix(steps.route.source_root.as_path())
    {
        Ok(relative) => relative,
        Err(_outside) => Path::new(".git"),
    };
    let snapshot_git_dir: PathBuf = root.join(relative);
    let index: PathBuf = snapshot_git_dir.join("index");
    let bytes: Vec<u8> = match crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::read_worktree_index(index.as_path()) {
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
    return Ok(true);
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
pub(crate) fn fall_back_to_todays_order(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
    reason: &str,
    detail: &str,
    unmount_first: bool,
) -> Result<(), StepRefusal> {
    // What: after a written mount request the snapshot mount goes and its done answer is awaited
    //  before anything is destroyed, while the clone still carries the request property.
    // Why:  a handler mid-mount otherwise lands after the clone is gone and makes the snapshot destroy fail busy.
    if unmount_first {
        match super::add_route_origin_snapshot_mount::unmount_the_origin_snapshot(steps, record)? {
            super::add_route_origin_snapshot_mount::UnmountAskEnd::Gone => {}
            super::add_route_origin_snapshot_mount::UnmountAskEnd::Left(mut line) => {
                if !line.ends_with('\n') {
                    line.push('\n');
                }
                steps.out.borrow_mut().push(line);
            }
        }
    }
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
    steps.stops.after("way-back-clone-destroyed");
    // What: the record stops naming the destroyed clone at once, while the snapshot fields still stand.
    // Why:  the phase whose fields stand is the one the parser reads, and a kill in between reads a
    //  recorded clone the pool no longer has as one not made yet.
    record.clone_guid = None;
    record.clone_createtxg = None;
    if record.phase != Phase::Registered {
        record.phase = Phase::Snapshotted;
    }
    record.settle_reason = None;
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
    write_the_record(steps, record)?;
    steps.stops.after("way-back-clone-forgotten");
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
    steps.stops.after("way-back-snapshot-destroyed");
    // What: the snapshot fields go before the record drops to `registered`.
    // Why:  a registered record that still names snapshot fields is one the parser refuses.
    record.origin_snapshot_guid = None;
    record.origin_snapshot_createtxg = None;
    record.origin_dataset = None;
    record.origin_dataset_guid = None;
    record.phase = Phase::Registered;
    record.settle_reason = None;
    write_the_record(steps, record)?;
    steps.stops.after("way-back-snapshot-forgotten");
    let the_capture_stood: bool = write_the_capture(steps, record)?;
    snapshot_and_inventory(steps, record, the_capture_stood, false)?;
    return super::add_route_steps_clone::step_clone(steps, record);
}

/// Ask for the snapshot's read-only mount and read the capture from it,
/// or go back to today's order with one line.
/// Why:
///  The attempts loop calls one step for the pair,
///  so the decision between the new order and today's stays in one place.
pub(crate) enum OriginSnapshotStepEnd {
    /// The add goes on,
    /// mounted or in today's order.
    WentOn,
    /// The root half never answered and its mount was not proved gone,
    /// so the clone and snapshot are left to the commit service.
    LeavingTheClone,
}

pub(crate) fn step_origin_snapshot_mount(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<OriginSnapshotStepEnd, StepRefusal> {
    let access: OriginSnapshotAccess = ask_for_the_origin_snapshot_mount(steps, record)?;
    return match access {
        OriginSnapshotAccess::Mounted(_root) => Ok(OriginSnapshotStepEnd::WentOn),
        OriginSnapshotAccess::Unproved => Ok(OriginSnapshotStepEnd::LeavingTheClone),
        OriginSnapshotAccess::Today {
            reason,
            detail,
        } => {
            fall_back_to_todays_order(steps, record, reason.as_str(), detail.as_str(), false)?;
            Ok(OriginSnapshotStepEnd::WentOn)
        }
    };
}
