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

use super::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::installed_root_copy_version::ROOT_COPY_PATH;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    POLL_INTERVAL,
    the_mount_wait,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::ReceiptsRefusal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_handler::{
    ORIGIN_SNAPSHOT_MOUNTS_FOLDER,
    ORIGIN_SNAPSHOT_RECEIPTS_FOLDER,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::{
    OriginSnapshotMountRequest,
    root_half_does_not_know_request,
    root_half_help_names_the_request,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Instant;

/// The argument that makes a root copy print the help text naming its requests.
const HELP_ARGUMENT: &str = "--help";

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

/// Whether the installed root half's help text names the origin snapshot mount request.
/// Why:
///  An older root half knows nothing of this request and would ignore the property,
///  so the add must not wait its whole bound for a mount that never comes.
pub(crate) fn installed_root_half_names_the_request() -> Result<bool, String> {
    let mut command: Command = Command::new(Path::new(ROOT_COPY_PATH));
    command.arg(HELP_ARGUMENT);
    let output = output_of_within_bound(&mut command, PLUMBING_STEP_CEILING).map_err(|error| {
        return format!("{ROOT_COPY_PATH} {HELP_ARGUMENT} did not answer ({error})");
    })?;
    let text: String = format!(
        "{}\n{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    if !output.status.success() {
        return Err(format!(
            "{ROOT_COPY_PATH} {HELP_ARGUMENT} ended {}",
            output.status
        ));
    }
    return Ok(root_half_help_names_the_request(text.as_str()));
}

/// The private path the root half mounts one request's snapshot at.
pub(crate) fn origin_snapshot_mount_path(nonce: &str) -> PathBuf {
    return PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER)
        .join(nonce)
        .join("snapshot");
}

/// The receipts folder the root half files origin snapshot mount answers in.
fn origin_snapshot_receipts() -> ReceiptsFolder {
    return ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0);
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

/// What one receipt lookup answered about this add's request.
enum ReceiptLook {
    /// The file is not there yet.
    None,
    /// The handler filed an answer to this add's request.
    Answered(Box<CloneMountReceipt>),
    /// Another request's,
    /// another operation's or a malformed answer stands in the folder.
    Foreign(String),
}

/// What one receipt read answered about this add's request.
/// Why:
///  A results folder that is not there yet is no answer yet,
///  because `/run` is empty after a boot and the first add must wait its bound for the handler;
///  every other refusal stays a foreign answer the add reports.
fn receipt_look_of(
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
    read: Result<Option<CloneMountReceipt>, ReceiptsRefusal>,
) -> ReceiptLook {
    let receipt: Option<CloneMountReceipt> = match read {
        Ok(found) => found,
        Err(ReceiptsRefusal::DirectoryAbsent {
            ..
        }) => return ReceiptLook::None,
        Err(refusal) => return ReceiptLook::Foreign(refusal.message()),
    };
    let Some(found_receipt) = receipt else {
        return ReceiptLook::None;
    };
    if found_receipt.nonce.as_str() != nonce
        || found_receipt.operation != operation
        || found_receipt.dataset != clone_guid
    {
        return ReceiptLook::Foreign(format!(
            "the receipt in {ORIGIN_SNAPSHOT_RECEIPTS_FOLDER} answers nonce {} and operation {}, and this add asked nonce {nonce} and operation {}",
            found_receipt.nonce.as_str(),
            found_receipt.operation.word(),
            operation.word()
        ));
    }
    return ReceiptLook::Answered(Box::new(found_receipt));
}

/// Read the receipt for this add's request.
fn look_at_the_receipt(
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
) -> ReceiptLook {
    return receipt_look_of(
        clone_guid,
        nonce,
        operation,
        origin_snapshot_receipts().read(clone_guid),
    );
}

/// Wait until the handler files an answer to this add's request,
/// or the bound passes.
fn wait_for_the_receipt(
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
) -> ReceiptLook {
    let bound: std::time::Duration = the_mount_wait();
    let started: Instant = Instant::now();
    let mut last: ReceiptLook = ReceiptLook::None;
    while started.elapsed() < bound {
        last = look_at_the_receipt(clone_guid, nonce, operation);
        if !matches!(last, ReceiptLook::None) {
            return last;
        }
        let elapsed: std::time::Duration = started.elapsed();
        if elapsed < bound {
            std::thread::sleep(POLL_INTERVAL.min(bound.saturating_sub(elapsed)));
        }
    }
    return last;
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
        });
    }
    steps.stops.after("origin-snapshot-mount-request");
    let receipt: CloneMountReceipt = match wait_for_the_receipt(
        clone_guid,
        record.nonce.as_str(),
        MountOperation::Mount,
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
            });
        }
        ReceiptLook::Foreign(said) => {
            return Ok(MountAskEnd::Today {
                reason: String::from("the origin snapshot mount answer could not be read"),
                detail: format!(
                    "the origin snapshot mount answer for {} cannot be read ({said}), so this add goes on in today's order: the capture is taken before the snapshot",
                    record.origin_snapshot
                ),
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
    if let Err(error) = steps
        .device
        .request_the_origin_snapshot_mount(record.clone_dataset.as_str(), &request)
    {
        return Ok(UnmountAskEnd::Left(format!(
            "the origin snapshot unmount request for {} could not be written ({error}), so the mount may stay until the next sweep",
            record.origin_snapshot
        )));
    }
    let answer: ReceiptLook =
        wait_for_the_receipt(clone_guid, record.nonce.as_str(), MountOperation::Unmount);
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
