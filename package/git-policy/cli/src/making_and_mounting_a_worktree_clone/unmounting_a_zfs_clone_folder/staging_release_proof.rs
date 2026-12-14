//! What:
//!  The authority to remove one empty,
//!  claimed staging folder.
//! Why:
//!  A matching name cannot distinguish two removal attempts.
//!  The claim,
//!  the root record and the unmount answer must describe the same attempt.
//!  A reboot alone retires the previous boot's mounts,
//!  never this boot's.
//!  See `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What the wrapper removes and when" and "The staged-folder record".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const release = checkStagingReply(claim, record, boot, namespace, reply);
//! ```

use super::staged_folder_record::read_record_from;
use super::staged_folder_record_text::{StagedFolderRecord, record_from_text};
use super::staging_calls_the_handles::{BOOT_ID_PATH, is_boot_id, mount_namespace_pair};
use super::staging_claim::StagingClaim;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{CloneMountReceipt,ReceiptOutcome};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::fs::File;
use std::path::Path;

/// The root answer is replaced when a cancellation writes a new mount
/// request.
/// Capture the matching unmount answer before that transition.
pub(crate) fn recorded_answer(guid: DatasetGuid) -> Result<Option<CloneMountReceipt>, String> {
    return ReceiptsFolder::live()
        .read(guid)
        .map_err(|error| return error.message());
}

/// The writer and permissions are checked on the descriptor that supplies
/// the bytes.
/// UID zero belongs to the root handler.
/// A report read without this check cannot justify deletion.
fn recorded_folder(
    cache: &File,
    guid: DatasetGuid,
) -> Result<StagedFolderRecord, String> {
    let text = read_record_from(cache, guid, Some(libc::uid_t::MIN))
        .map_err(|error| return error.message())?
        .ok_or_else(||return format!("the handler left no staging record for clone {}. Keep the folder and retry the removal when the clone is free",guid.file_name()))?;
    return record_from_text(&text, guid).map_err(|error| return error.message());
}

/// The answer may have been superseded by the new mount by the time we
/// check the folder.
/// Never substitute that mount for the unmount answer.
pub(crate) type SavedAnswer = Result<Option<CloneMountReceipt>, String>;

/// A completed unmount has no mounted identity.
/// For a cancelled removal,
/// only the busy rollback records the mounted clone and restoration of the
/// slot.
/// A bind left behind will also stop the live mount-table check.
fn settled_answer(
    answer: &CloneMountReceipt,
    record: &StagedFolderRecord,
) -> bool {
    if answer.dataset != record.guid
        || answer.operation != MountOperation::Unmount
        || answer.nonce.as_str() != record.nonce
        || answer.boot != record.boot
        || answer.errno.is_some()
    {
        return false;
    }
    return match answer.outcome {
        ReceiptOutcome::Done => answer.mount.is_none() && answer.failed_step.is_none(),
        ReceiptOutcome::Cancelled => {
            matches!(
                answer.failed_step.as_deref(),
                Some("bind-gone" | "bind-present")
            ) && answer
                .mount
                .as_ref()
                .is_some_and(|mount| return mount.source == record.dataset)
        }
        ReceiptOutcome::Failed | ReceiptOutcome::Refused => false,
    };
}

/// A different boot invalidates the namespace numbers.
/// It does not excuse
/// a different folder,
/// claim or record.
/// All successful paths still require
/// a complete fresh mount table,
/// the held identity and an empty directory.
fn check_answer(
    claim: &StagingClaim,
    record: &StagedFolderRecord,
    boot: &str,
    namespace: impl FnOnce() -> std::io::Result<(u64, u64)>,
    answer: impl FnOnce() -> SavedAnswer,
) -> Result<(), String> {
    if claim.guid != record.guid || claim.identity != record.identity || claim.nonce != record.nonce
    {
        return Err(String::from(
            "the handler record and staging claim name different attempts or different folders",
        ));
    }
    if !is_boot_id(boot) || !is_boot_id(&record.boot) {
        return Err(String::from(
            "the live or recorded boot ID is unreadable, so a reboot is unproved",
        ));
    }
    if record.boot != boot {
        return Ok(());
    }
    let current = namespace()
        .map_err(|error| return format!("could not check the current mount namespace: {error}"))?;
    if current != (record.namespace_device, record.namespace_inode) {
        return Err(String::from(
            "this command and the handler see different mount namespaces. Check the folder from the handler's namespace",
        ));
    }
    let receipt = answer()?.ok_or_else(|| {
        return String::from(
            "the unmount receipt is missing. Retry the removal to get a fresh answer",
        );
    })?;
    if !settled_answer(&receipt, record) {
        return Err(format!(
            "the handler's {} receipt reports {} and does not prove this staging request was cleared or rolled back. Keep the records and check the mount before retrying",
            receipt.operation.word(),
            receipt.outcome.word()
        ));
    }
    return Ok(());
}

/// Recheck the exact record at the last destructive boundary.
/// The live
/// caller keeps the claim reserved throughout the mount read and rmdir.
pub(super) fn verify_release(
    cache: &File,
    claim: &StagingClaim,
    answer: Option<&SavedAnswer>,
) -> Result<(), String> {
    let record = recorded_folder(cache, claim.guid)?;
    let boot = read_plain_text(Path::new(BOOT_ID_PATH))
        .map_err(|error| return format!("could not read the boot ID: {error}"))?;
    return check_answer(claim, &record, boot.trim(), mount_namespace_pair, || {
        return match answer {
            Some(saved) => saved.clone(),
            None => recorded_answer(claim.guid),
        };
    });
}

/// Controls never enter a release build.
#[cfg(test)]
#[path = "staging_release_proof_tests.rs"]
mod tests;
