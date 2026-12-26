//! What:
//!  The frozen capture an add takes from the live checkout before it takes the snapshot.
//! Why:
//!  A root half that cannot mount the snapshot read-only leaves an add this older order,
//!  and both the snapshot step and the capture read from a mounted snapshot fall back to it,
//!  so it stands in a file both can use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const theCaptureStood = await writeTheCapture(steps, record);
//! ```

use super::add_route_steps_facts_and_refusal::StepRefusal;
use super::add_route_steps_facts_and_refusal::Steps;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::Capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CaptureInput;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::capture_the_source;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::publish_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::PathBuf;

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
