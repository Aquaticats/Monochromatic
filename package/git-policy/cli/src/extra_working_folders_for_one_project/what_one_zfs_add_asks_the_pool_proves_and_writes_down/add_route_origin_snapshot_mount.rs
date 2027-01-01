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
//!  or one that refuses sends the add back to today's order:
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
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::end_work;

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_wait;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::the_pool_of_a_clone_dataset;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::root_half_does_not_know_request;

use std::path::Path;
use std::path::PathBuf;

use super::add_route_origin_snapshot_receipts::ReceiptLook;
use super::add_route_origin_snapshot_receipts::installed_root_half_names_the_request;
use super::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use super::add_route_origin_snapshot_receipts::request_of;
use super::add_route_origin_snapshot_receipts::standing_receipt_text;
use super::add_route_origin_snapshot_receipts::wait_for_the_receipt;
use super::add_zfs::OpenedDevice;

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
    Unproved,
    /// The add goes on in the older way,
    /// with the short reason a person reads and the detail the record keeps.
    Today {
        /// What was tried,
        /// in plain words.
        reason: String,
        /// The full refusal words for the journal and the timing record.
        detail: String,
    },
}

/// What the add's ask for the origin snapshot mount ended with.
enum MountAskEnd {
    /// The mount stands at the private path.
    Mounted(PathBuf),
    /// The mount was requested and its answer proved no mount,
    /// or never came,
    /// so the clone and snapshot are left to the commit service.
    Unproved,
    /// The older way goes on,
    /// with the short reason a person reads and the detail the record keeps.
    Today {
        /// What was tried,
        /// in plain words.
        reason: String,
        /// The full refusal words for the journal and the timing record.
        detail: String,
    },
}

/// Ask the root half for the origin snapshot mount and wait for its receipt.
/// Why:
///  Every answer that is not a proved done receipt sends the add back to today's order with one line,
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
            });
        }
        Err(said) => {
            return Ok(MountAskEnd::Today {
                reason: String::from(
                    "the installed root half cannot be asked whether it mounts the origin snapshot",
                ),
                detail: root_half_does_not_know_request(said.as_str()),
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
        .set_clone_slot_and_request_the_origin_snapshot_mount(
            record.clone_dataset.as_str(),
            steps.route.slot.as_str(),
            request,
        )
    {
        return Ok(MountAskEnd::Today {
            reason: String::from(
                "the slot property and origin snapshot mount request could not be written",
            ),
            detail: format!(
                "the slot property and origin snapshot mount request on {} could not be written ({error}), so this add goes on in today's order: the capture is taken before the snapshot",
                record.clone_dataset
            ),
        });
    }
    steps.stops.after("origin-snapshot-mount-request");
    let receipt: CloneMountReceipt = match wait_for_the_receipt(
        the_pool_of_a_clone_dataset(record.clone_dataset.as_str()),
        clone_guid,
        record.nonce.as_str(),
        MountOperation::Mount,
        previous.as_deref(),
    ) {
        ReceiptLook::Answered(receipt) => *receipt,
        ReceiptLook::None => {
            return Ok(MountAskEnd::Unproved);
        }
        ReceiptLook::Foreign(_said) => {
            return Ok(MountAskEnd::Unproved);
        }
        ReceiptLook::AtTheCeiling(why) => {
            return Ok(MountAskEnd::Today {
                reason: String::from("the origin snapshot mount request reached the wait ceiling"),
                detail: format!(
                    "the origin snapshot mount request on {} reached the wait ceiling ({why}), so the mount was not confirmed; the filed request stays on the clone and a later sweep may act on it, and this add goes on in today's order: the capture is taken before the snapshot. Inspect the request and receipt with `git monochromatic-git-policy-cli doctor`.",
                    record.clone_dataset
                ),
            });
        }
    };
    match receipt.outcome {
        ReceiptOutcome::Done => {}
        _ => {
            // What: the person's line carries the root half's own reason when it gave one.
            // Why:  the act and path that failed, the system's words and AppArmor's rules are in the receipt's said text, and only the detail used to hold it.
            let reason: String = match receipt.said.as_deref() {
                Some(said) if !said.is_empty() => {
                    format!("the root half refused the origin snapshot mount request: {said}")
                }
                _ => String::from("the root half refused the origin snapshot mount request"),
            };
            return Ok(MountAskEnd::Today {
                reason,
                detail: format!(
                    "the root half answered the origin snapshot mount request for {} with `{}`{}, so this add goes on in today's order: the capture is taken before the snapshot",
                    record.origin_snapshot,
                    receipt.outcome.word(),
                    match receipt.said.as_deref() {
                        Some(said) => format!(" ({said})"),
                        None => String::new(),
                    }
                ),
            });
        }
    }
    let root: PathBuf = match receipt.mount.as_ref() {
        Some(mount) if !mount.canonical_path.is_empty() => {
            PathBuf::from(mount.canonical_path.as_str())
        }
        _ => origin_snapshot_mount_path(record.nonce.as_str()),
    };
    if !root.is_dir() {
        return Ok(MountAskEnd::Unproved);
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

/// What:
///  The origin snapshot unmount request formed before anything runs beside it.
/// Why:
///  The finish forms it on the calling thread first,
///  so a missing proof stops the add before the repair thread writes into the worktree,
///  and the scoped-thread job then asks the same helper with the same fields.
pub(crate) struct PreparedOriginSnapshotUnmount {
    /// The proved request the root half reads.
    request: OriginSnapshotMountRequest,
    /// The clone GUID the receipt is filed under.
    clone_guid: DatasetGuid,
    /// The clone dataset the request property is written on.
    clone_dataset: String,
    /// The add's nonce the answer must name.
    nonce: String,
    /// The origin snapshot's name the person's line names.
    origin_snapshot: String,
}

/// What:
///  Form the origin snapshot unmount request from the record and its proofs.
/// Why:
///  `unmount_the_origin_snapshot` and the finish both call this,
///  so a settle and a finish ask the same helper with the same proofs,
///  and a refusal here stops the add before any repair starts.
pub(crate) fn prepare_origin_snapshot_unmount(
    source_root: &Path,
    record: &BindingRecord,
) -> Result<PreparedOriginSnapshotUnmount, StepRefusal> {
    let request: OriginSnapshotMountRequest =
        request_of(source_root, record, MountOperation::Unmount)?;
    let Some(clone_guid) = record.clone_guid else {
        return Err(StepRefusal::refused(String::from(
            "the record names no clone GUID, so no origin snapshot mount request can name the clone it is written on",
        )));
    };
    return Ok(PreparedOriginSnapshotUnmount {
        request,
        clone_guid,
        clone_dataset: record.clone_dataset.clone(),
        nonce: record.nonce.as_str().to_string(),
        origin_snapshot: record.origin_snapshot.clone(),
    });
}

/// What:
///  What the unmount thread of one add reads beside the fill.
/// Why:
///  The capture read moves the prepared request and the thread borrows the opened device and stops,
///  so the scoped thread owns everything it asks with.
pub(crate) struct UnmountOnItsOwnThread<'a> {
    /// The opened ZFS device the request is written through.
    pub(crate) device: &'a OpenedDevice,
    /// The request with its proofs.
    pub(crate) prepared: PreparedOriginSnapshotUnmount,
    /// The stop switch that ends a control at the unmount request.
    pub(crate) stops: &'a Stops,
}

/// What:
///  Ask for the prepared unmount and read its answer on the thread beside the fill.
/// Why:
///  The add's timing record keeps the steps of the calling thread alone,
///  so this time is noted as work of another thread under its own name.
pub(crate) fn ask_the_unmount_on_its_own_thread(state: UnmountOnItsOwnThread<'_>) -> UnmountAskEnd {
    let began: std::time::Instant = std::time::Instant::now();
    let end: UnmountAskEnd = ask_the_prepared_unmount(state.device, &state.prepared, state.stops);
    end_work("originSnapshotUnmount", began);
    return end;
}

/// What:
///  Ask the root half to take the prepared origin snapshot mount away and read its answer.
/// Why:
///  A failed or unanswered unmount never refuses the add that already has its worktree;
///  its one line names what answered and says the mount may stay until the next sweep.
pub(crate) fn ask_the_prepared_unmount(
    device: &OpenedDevice,
    prepared: &PreparedOriginSnapshotUnmount,
    stops: &Stops,
) -> UnmountAskEnd {
    let previous: Option<String> = standing_receipt_text(prepared.clone_guid);
    if let Err(error) =
        device.request_the_origin_snapshot_mount(prepared.clone_dataset.as_str(), &prepared.request)
    {
        return UnmountAskEnd::Left(format!(
            "the origin snapshot unmount request for {} could not be written ({error}), so the mount may stay until the next sweep",
            prepared.origin_snapshot
        ));
    }
    stops.after("origin-snapshot-unmount-request");
    let answer: ReceiptLook = wait_for_the_receipt(
        the_pool_of_a_clone_dataset(prepared.clone_dataset.as_str()),
        prepared.clone_guid,
        prepared.nonce.as_str(),
        MountOperation::Unmount,
        previous.as_deref(),
    );
    return match answer {
        ReceiptLook::Answered(receipt) if receipt.outcome == ReceiptOutcome::Done => {
            UnmountAskEnd::Gone
        }
        ReceiptLook::Answered(receipt) => UnmountAskEnd::Left(format!(
            "the root half answered the origin snapshot unmount request for {} with `{}`{}, so the mount may stay until the next sweep",
            prepared.origin_snapshot,
            receipt.outcome.word(),
            match receipt.said.as_deref() {
                Some(said) => format!(" ({said})"),
                None => String::new(),
            }
        )),
        ReceiptLook::Foreign(said) => UnmountAskEnd::Left(format!(
            "the origin snapshot unmount answer for {} cannot be read ({said}), so the mount may stay until the next sweep",
            prepared.origin_snapshot
        )),
        ReceiptLook::None => UnmountAskEnd::Left(format!(
            "the root half did not answer the origin snapshot unmount request for {} within {} milliseconds, so the mount may stay until the next sweep",
            prepared.origin_snapshot,
            the_mount_wait().as_millis()
        )),
        ReceiptLook::AtTheCeiling(why) => UnmountAskEnd::Left(format!(
            "the origin snapshot unmount request for {} reached the wait ceiling ({why}), so the mount may stay until the next sweep; the filed request stays on the clone and a later sweep may act on it. Inspect it with `git monochromatic-git-policy-cli doctor`.",
            prepared.origin_snapshot
        )),
    };
}

/// Ask the root half to unmount the origin snapshot when a mount was asked for.
/// Why:
///  The snapshot mount is not needed once the capture and the proof are read,
///  and a failed or unanswered unmount never refuses the add that already has its worktree.
pub(crate) fn unmount_the_origin_snapshot(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<UnmountAskEnd, StepRefusal> {
    let prepared: PreparedOriginSnapshotUnmount =
        prepare_origin_snapshot_unmount(steps.route.source_root.as_path(), record)?;
    return Ok(ask_the_prepared_unmount(
        steps.device,
        &prepared,
        steps.stops,
    ));
}

/// Ask for the origin snapshot mount or say why today's order goes on.
/// Why:
///  One function decides between the new order and today's,
///  so a refusal or a missing answer of the root half never becomes a failed add.
pub(crate) fn ask_for_the_origin_snapshot_mount(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<OriginSnapshotAccess, StepRefusal> {
    let request: OriginSnapshotMountRequest = request_of(
        steps.route.source_root.as_path(),
        record,
        MountOperation::Mount,
    )?;
    return match ask_for_the_mount(steps, record, &request)? {
        MountAskEnd::Mounted(root) => Ok(OriginSnapshotAccess::Mounted(root)),
        MountAskEnd::Unproved => Ok(OriginSnapshotAccess::Unproved),
        MountAskEnd::Today {
            reason,
            detail,
        } => Ok(OriginSnapshotAccess::Today {
            reason,
            detail,
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_origin_snapshot_mount_tests.rs"]
mod tests;
