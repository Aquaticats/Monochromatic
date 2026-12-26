//! What:
//!  The add's request that the root half mount its origin snapshot read-only,
//!  the wait for that mount's receipt,
//!  and the request that takes the mount away again.
//! Why:
//!  The owner chose on 2026-12-25 that the frozen capture is read from the snapshot itself
//!  (`doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md`,
//!  "A new worktree is checked against the frozen copy"),
//!  so a commit or an edit in the live checkout can no longer refuse the copy.
//!  The checkout's snapshot directory is closed to this account,
//!  so the root half mounts the origin snapshot read-only at a private path
//!  and answers with a receipt,
//!  exactly as it does for a clone mount.
//!  A root half older than this request,
//!  one that does not answer in its time,
//!  or one that refuses
//!  sends the add back to today's order:
//!  the capture first,
//!  then the snapshot,
//!  and one line says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mounted = askForTheOriginSnapshotMount(steps, record);
//! if (mounted.kind === 'mounted') { captureFrom(mounted.root); unmountOriginSnapshot(steps, record); }
//! ```

use super::add_route_steps_facts_and_refusal::StepRefusal;
use super::add_route_steps_facts_and_refusal::Steps;

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_wait;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::root_half_does_not_know_request;

use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;

use std::path::PathBuf;

use super::add_route_origin_snapshot_receipts::ReceiptLook;
use super::add_route_origin_snapshot_receipts::installed_root_half_names_the_request;
use super::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use super::add_route_origin_snapshot_receipts::standing_receipt_text;
use super::add_route_origin_snapshot_receipts::wait_for_the_receipt;

/// What the add does about the origin snapshot mount.
/// Why:
///  The add either has a private read-only path to its snapshot
///  or goes back to today's order,
///  and the line a person reads says which and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OriginSnapshotAccess = { kind: 'mounted'; root: string } | { kind: 'today'; line: string };
/// ```
pub(crate) enum OriginSnapshotAccess {
    /// The root half mounted the snapshot read-only at this private path.
    Mounted(PathBuf),
    /// The root half never answered and its mount could not be proved gone,
    /// so the clone and snapshot are left to the commit service and Git's own checkout makes the worktree.
    Unproved {
        /// What was tried,
        /// in plain words.
        reason: String,
        /// The full words for the record.
        detail: String,
    },
    /// The add goes on in the older way,
    /// with the short reason a person reads and the detail the record keeps.
    Today {
        /// What was tried,
        /// in plain words.
        reason: String,
        /// The full refusal words for the journal and the timing record.
        detail: String,
        /// Whether a mount request was written and its unmount must be awaited before destroying the snapshot.
        unmount_first: bool,
    },
}

/// The origin snapshot mount request one add writes on its clone.
/// Why:
///  The root half proves every field from the pool and from the process table,
///  so the account writes the identities it already recorded and its own process.
fn request_of(
    steps: &Steps<'_>,
    record: &BindingRecord,
    operation: MountOperation,
) -> Result<OriginSnapshotMountRequest, StepRefusal> {
    let account: u32 = match std::fs::metadata(steps.route.source_root.as_path()) {
        Ok(metadata) => std::os::unix::fs::MetadataExt::uid(&metadata),
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the account that owns the checkout {} cannot be read ({error}), so no origin snapshot mount can be asked for",
                steps.route.source_root.display()
            )));
        }
    };
    let pid: i64 = i64::from(std::process::id());
    let birth: String = match process_birth_identity(pid) {
        Ok(Some(birth)) => birth,
        Ok(None) => {
            return Err(StepRefusal::refused(format!(
                "the process {pid} has no birth identity the root half can prove, so it cannot ask for its origin snapshot to be mounted"
            )));
        }
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the birth identity of process {pid} cannot be read ({error}), so it cannot ask for its origin snapshot to be mounted"
            )));
        }
    };
    let Some(clone_guid) = record.clone_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no clone GUID, so no origin snapshot mount request can name the clone it is written on",
        )));
    };
    let Some(snapshot_guid) = record.origin_snapshot_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no origin snapshot GUID, so no origin snapshot mount request can name the snapshot it asks for",
        )));
    };
    let Some(snapshot_createtxg) = record.origin_snapshot_createtxg else {
        return Err(StepRefusal::refused(String::from(
            "the record names no creation transaction group of the origin snapshot, so no origin snapshot mount request can name it",
        )));
    };
    return Ok(OriginSnapshotMountRequest {
        operation,
        nonce: record.nonce.clone(),
        dataset_guid: clone_guid,
        snapshot_guid,
        snapshot_createtxg,
        account,
        owner_pid: pid,
        owner_birth: birth,
    });
}

/// What the add's ask for the origin snapshot mount ended with.
enum MountAskEnd {
    /// The mount stands at the private path.
    Mounted(PathBuf),
    /// The older way goes on,
    /// with the short reason a person reads and the detail the record keeps.
    Today {
        /// What was tried,
        /// in plain words.
        reason: String,
        /// The full refusal words for the journal and the timing record.
        detail: String,
        /// Whether a mount request was written and its unmount must be awaited before destroying the snapshot.
        unmount_first: bool,
    },
}

/// Ask the root half for the origin snapshot mount and wait for its receipt.
/// Why:
///  Every answer that is not a proved done receipt sends the add back to today's order
///  with one line,
///  never a refusal and never a longer wait than today's.
fn ask_for_the_mount(
    steps: &Steps<'_>,
    record: &BindingRecord,
    request: &OriginSnapshotMountRequest,
) -> Result<MountAskEnd, StepRefusal> {
    match installed_root_half_names_the_request() {
        Ok(true) => {}
        Ok(false) => {
            return Ok(MountAskEnd::Today {
                reason: String::from(
                    "the installed root half does not know the origin snapshot mount request",
                ),
                detail: root_half_does_not_know_request(
                    "its help text carries no origin-snapshot-mount-request",
                ),
                unmount_first: false,
            });
        }
        Err(said) => {
            return Ok(MountAskEnd::Today {
                reason: String::from(
                    "the installed root half cannot be asked whether it mounts the origin snapshot",
                ),
                detail: root_half_does_not_know_request(said.as_str()),
                unmount_first: false,
            });
        }
    }
    let Some(clone_guid) = record.clone_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no clone GUID, so no origin snapshot mount request can be written",
        )));
    };
    let previous: Option<String> = standing_receipt_text(clone_guid);
    if let Err(error) = steps
        .device
        .request_the_origin_snapshot_mount(record.clone_dataset.as_str(), request)
    {
        return Ok(MountAskEnd::Today {
            reason: String::from("the origin snapshot mount request could not be written"),
            detail: format!(
                "the origin snapshot mount request on {} could not be written ({error}), so this add goes on in today's order: the capture is taken before the snapshot",
                record.clone_dataset
            ),
            unmount_first: false,
        });
    }
    steps.stops.after("origin-snapshot-mount-request");
    let receipt: CloneMountReceipt = match wait_for_the_receipt(
        clone_guid,
        record.nonce.as_str(),
        MountOperation::Mount,
        previous.as_deref(),
    ) {
        ReceiptLook::Answered(receipt) => *receipt,
        ReceiptLook::None => {
            return Ok(MountAskEnd::Today {
                reason: String::from(
                    "the root half did not answer the origin snapshot mount request in time",
                ),
                detail: format!(
                    "the root half did not answer the origin snapshot mount request for {} within {} milliseconds, so this add goes on in today's order: the capture is taken before the snapshot",
                    record.origin_snapshot,
                    the_mount_wait().as_millis()
                ),
                unmount_first: true,
            });
        }
        ReceiptLook::Foreign(said) => {
            return Ok(MountAskEnd::Today {
                reason: String::from("the origin snapshot mount answer could not be read"),
                detail: format!(
                    "the origin snapshot mount answer for {} cannot be read ({said}), so this add goes on in today's order: the capture is taken before the snapshot",
                    record.origin_snapshot
                ),
                unmount_first: true,
            });
        }
    };
    match receipt.outcome {
        ReceiptOutcome::Done => {}
        _ => {
            return Ok(MountAskEnd::Today {
                reason: String::from("the root half refused the origin snapshot mount request"),
                detail: format!(
                    "the root half answered the origin snapshot mount request for {} with `{}`{}, so this add goes on in today's order: the capture is taken before the snapshot",
                    record.origin_snapshot,
                    receipt.outcome.word(),
                    match receipt.said.as_deref() {
                        Some(said) => format!(" ({said})"),
                        None => String::new(),
                    }
                ),
                unmount_first: false,
            });
        }
    }
    let root: PathBuf = match receipt
        .mount
        .as_ref()
        .map(|mount| return mount.canonical_path.as_str())
    {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => origin_snapshot_mount_path(record.nonce.as_str()),
    };
    if !root.is_dir() {
        return Ok(MountAskEnd::Today {
            reason: String::from("the origin snapshot mount shows no folder"),
            detail: format!(
                "the root half answered the origin snapshot mount request for {} as done, and the private path {} shows no folder, so this add goes on in today's order: the capture is taken before the snapshot",
                record.origin_snapshot,
                root.display()
            ),
            unmount_first: true,
        });
    }
    steps.stops.after("origin-snapshot-mounted");
    return Ok(MountAskEnd::Mounted(root));
}

/// What the add's ask that the origin snapshot mount goes away ended with.
/// Why:
///  A mount that stays is the sweep's and the doctor's to name;
///  the add goes on and prints the one line.
pub(crate) enum UnmountAskEnd {
    /// The handler answered the unmount request as done,
    /// or no mount was asked for.
    Gone,
    /// The mount may still stand;
    /// the line names what answered.
    Left(String),
}

/// Ask the root half to unmount the origin snapshot when a mount was asked for.
/// Why:
///  The snapshot mount is not needed once the capture and the proof are read,
///  and a failed or unanswered unmount never refuses the add that already has its worktree.
pub(crate) fn unmount_the_origin_snapshot(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<UnmountAskEnd, StepRefusal> {
    let request: OriginSnapshotMountRequest = request_of(steps, record, MountOperation::Unmount)?;
    let Some(clone_guid) = record.clone_guid else {
        return Ok(UnmountAskEnd::Gone);
    };
    let previous: Option<String> = standing_receipt_text(clone_guid);
    if let Err(error) = steps
        .device
        .request_the_origin_snapshot_mount(record.clone_dataset.as_str(), &request)
    {
        return Ok(UnmountAskEnd::Left(format!(
            "the origin snapshot unmount request for {} could not be written ({error}), so the mount may stay until the next sweep",
            record.origin_snapshot
        )));
    }
    let answer: ReceiptLook = wait_for_the_receipt(
        clone_guid,
        record.nonce.as_str(),
        MountOperation::Unmount,
        previous.as_deref(),
    );
    return match answer {
        ReceiptLook::Answered(receipt) if receipt.outcome == ReceiptOutcome::Done => {
            Ok(UnmountAskEnd::Gone)
        }
        ReceiptLook::Answered(receipt) => Ok(UnmountAskEnd::Left(format!(
            "the root half answered the origin snapshot unmount request for {} with `{}`{}, so the mount may stay until the next sweep",
            record.origin_snapshot,
            receipt.outcome.word(),
            match receipt.said.as_deref() {
                Some(said) => format!(" ({said})"),
                None => String::new(),
            }
        ))),
        ReceiptLook::Foreign(said) => Ok(UnmountAskEnd::Left(format!(
            "the origin snapshot unmount answer for {} cannot be read ({said}), so the mount may stay until the next sweep",
            record.origin_snapshot
        ))),
        ReceiptLook::None => Ok(UnmountAskEnd::Left(format!(
            "the root half did not answer the origin snapshot unmount request for {} within {} milliseconds, so the mount may stay until the next sweep",
            record.origin_snapshot,
            the_mount_wait().as_millis()
        ))),
    };
}

/// Ask for the origin snapshot mount or say why today's order goes on.
/// Why:
///  One function decides between the new order and today's,
///  so a refusal or a missing answer of the root half never becomes a failed add.
pub(crate) fn ask_for_the_origin_snapshot_mount(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<OriginSnapshotAccess, StepRefusal> {
    let request: OriginSnapshotMountRequest = request_of(steps, record, MountOperation::Mount)?;
    return match ask_for_the_mount(steps, record, &request)? {
        MountAskEnd::Mounted(root) => Ok(OriginSnapshotAccess::Mounted(root)),
        MountAskEnd::Today {
            reason,
            detail,
            unmount_first: true,
        } => Ok(OriginSnapshotAccess::Unproved {
            reason,
            detail,
        }),
        MountAskEnd::Today {
            reason,
            detail,
            unmount_first: false,
        } => Ok(OriginSnapshotAccess::Today {
            reason,
            detail,
            unmount_first: false,
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_origin_snapshot_mount_tests.rs"]
mod tests;
