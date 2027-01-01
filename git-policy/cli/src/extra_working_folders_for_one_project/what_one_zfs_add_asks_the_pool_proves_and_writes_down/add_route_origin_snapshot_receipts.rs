//! What:
//!  The receipt wait and root half request check of an add's origin snapshot mount,
//!  and the proved request both the mount and the unmount write.
//! Why:
//!  The ask reads the installed root half's help and waits for the receipt it files,
//!  apart from the mount decision;
//!  the request fields are built once here so the unmount asks the same helper with the same proofs.

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::installed_root_copy_version::ROOT_COPY_PATH;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::POLL_INTERVAL;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_wait;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::{
    A_FEW_SECONDS,
    LivenessRead,
    TheRequestsLiveness,
    read_the_requests_liveness,
    the_ceiling_words,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::ReceiptsRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_MOUNTS_FOLDER;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_RECEIPTS_FOLDER;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::root_half_help_names_the_request;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;

/// The argument that makes a root copy print the help text naming its requests.
const HELP_ARGUMENT: &str = "--help";

/// What:
///  The origin snapshot mount or unmount request one add writes on its clone.
/// Why:
///  The root half proves every field from the pool and from the process table,
///  so the account writes the identities it already recorded and its own process.
///  Both the mount and the unmount call this,
///  so the unmount reaches the helper with the same proofs.
pub(super) fn request_of(
    source_root: &Path,
    record: &BindingRecord,
    operation: MountOperation,
) -> Result<OriginSnapshotMountRequest, StepRefusal> {
    let account: u32 = match std::fs::metadata(source_root) {
        Ok(metadata) => std::os::unix::fs::MetadataExt::uid(&metadata),
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the account that owns the checkout {} cannot be read ({error}), so no origin snapshot mount can be asked for",
                source_root.display()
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

/// Whether the installed root half's help text names the origin snapshot mount request.
/// Why:
///  An older root half knows nothing of this request and would ignore the property,
///  so the add must not wait its whole bound for a mount that never comes.
pub(crate) fn installed_root_half_names_the_request() -> Result<bool, String> {
    let mut command: Command = Command::new(Path::new(ROOT_COPY_PATH));
    command.arg(HELP_ARGUMENT);
    let output = match output_of_within_bound(&mut command, PLUMBING_STEP_CEILING) {
        Ok(output) => output,
        Err(error) => {
            return Err(format!(
                "{ROOT_COPY_PATH} {HELP_ARGUMENT} did not answer ({error})"
            ));
        }
    };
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
pub(super) fn origin_snapshot_receipts() -> ReceiptsFolder {
    return ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0);
}

/// What one receipt lookup answered about this add's request.
pub(super) enum ReceiptLook {
    /// The file is not there yet.
    None,
    /// The handler filed an answer to this add's request.
    Answered(Box<CloneMountReceipt>),
    /// Another request's,
    /// another operation's or a malformed answer stands in the folder.
    Foreign(String),
    /// The wait reached its ceiling with no answer,
    /// with the words that say what it saw.
    AtTheCeiling(String),
}

/// What one receipt read answered about this add's request.
/// Why:
///  A results folder that is not there yet is no answer yet,
///  because `/run` is empty after a boot and the first add must wait its bound for the handler;
///  every other refusal stays a foreign answer the add reports.
pub(super) fn receipt_look_of(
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
        // What: another request's or another operation's receipt is no answer to this one yet.
        // Why:  the mount receipt stands until the unmount receipt replaces it, so the first look after an unmount
        //  request must keep waiting for the unmount instead of reporting a foreign answer at once.
        return ReceiptLook::None;
    }
    return ReceiptLook::Answered(Box::new(found_receipt));
}

/// The standing receipt read before a request is written,
/// so a later look accepts only a receipt that differs from it.
pub(super) fn standing_receipt_text(
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid
) -> Option<String> {
    let path: PathBuf = origin_snapshot_receipts()
        .directory()
        .join(clone_guid.file_name());
    if let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(
        path.as_path(),
    ) {
        return Some(text);
    }
    let fallback_path: PathBuf = ReceiptsFolder::live()
        .directory()
        .join(ReceiptsFolder::origin_snapshot_entry_name(clone_guid));
    return crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(
        fallback_path.as_path(),
    )
    .ok();
}

/// Whether `look` is a matching receipt that differs from the one that stood before the request was written.
pub(super) fn fresh_answer(
    look: ReceiptLook,
    previous_text: Option<&str>,
) -> ReceiptLook {
    return match look {
        ReceiptLook::Answered(receipt) if previous_text == Some(receipt.text().as_str()) => {
            ReceiptLook::None
        }
        other => other,
    };
}

/// Read the receipt from the folder a caller names.
pub(super) fn look_at_the_receipt_in(
    folder: &ReceiptsFolder,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
) -> ReceiptLook {
    let primary: ReceiptLook =
        receipt_look_of(clone_guid, nonce, operation, folder.read(clone_guid));
    if !matches!(primary, ReceiptLook::None) {
        return primary;
    }
    return receipt_look_of(
        clone_guid,
        nonce,
        operation,
        ReceiptsFolder::live().read_origin_snapshot_answer(clone_guid),
    );
}

/// Wait until the handler files an answer to this add's request,
/// going on past the bound while the clone's pool writes slowly or root's pass runs,
/// or the bound passes with neither,
/// and ending at its ceiling with the words of what it saw.
pub(super) fn wait_for_the_receipt(
    pool: &str,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
    previous_text: Option<&str>,
) -> ReceiptLook {
    return wait_for_the_receipt_with(
        &origin_snapshot_receipts(),
        clone_guid,
        nonce,
        operation,
        previous_text,
        &TheRequestsLiveness::live(pool),
        the_mount_wait(),
    );
}

/// What:
///  The receipt wait with the liveness probe and the bound a caller hands in.
/// Why:
///  A control holds a slow write group by a stand-in kstat file and a short bound,
///  and shows a receipt filed after the bound accepted while the group writes slowly.
///
pub(super) fn wait_for_the_receipt_with(
    folder: &ReceiptsFolder,
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    nonce: &str,
    operation: MountOperation,
    previous_text: Option<&str>,
    liveness: &TheRequestsLiveness<'_>,
    bound: std::time::Duration,
) -> ReceiptLook {
    let started: Instant = Instant::now();
    let mut told_why: bool = false;
    loop {
        let found: ReceiptLook = fresh_answer(
            look_at_the_receipt_in(folder, clone_guid, nonce, operation),
            previous_text,
        );
        if !matches!(found, ReceiptLook::None) {
            return found;
        }
        let elapsed: std::time::Duration = started.elapsed();
        if elapsed >= liveness.ceiling {
            return ReceiptLook::AtTheCeiling(the_ceiling_words(liveness));
        }
        if elapsed >= A_FEW_SECONDS
            && !told_why
            && let LivenessRead::Alive {
                why,
            } = read_the_requests_liveness(liveness)
        {
            told_why = true;
            warn(
                "originSnapshotReceiptWait",
                format!(
                    "the wait for the {} receipt goes on after {} s: {why}; it ends when the receipt is filed or the pool's slow write group and root's pass are over",
                    operation.word(),
                    elapsed.as_secs()
                )
                .as_str(),
            );
        }
        let left: std::time::Duration = if elapsed < bound {
            bound.saturating_sub(elapsed)
        } else {
            match read_the_requests_liveness(liveness) {
                LivenessRead::Alive {
                    ..
                } => POLL_INTERVAL,
                LivenessRead::NotAlive {
                    ..
                } => return ReceiptLook::None,
            }
        };
        let pause: std::time::Duration = POLL_INTERVAL.min(left);
        let _paused: Result<(), _> = run_on_runtime(async move { tokio::time::sleep(pause).await });
    }
}
