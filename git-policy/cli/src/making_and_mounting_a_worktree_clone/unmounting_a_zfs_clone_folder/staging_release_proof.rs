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

/// The root answer is replaced when a cancellation writes a new mount request.
/// Capture the matching unmount answer before that transition.
pub(crate) fn recorded_answer(guid: DatasetGuid) -> Result<Option<CloneMountReceipt>, String> {
    return match ReceiptsFolder::live().read(guid) {
        Ok(answer) => Ok(answer),
        Err(error) => Err(error.message()),
    };
}

/// What:
///  The root handler's record of what it bound onto the folder,
///  or nothing where it bound nothing.
/// Why:
///  The handler writes its record before it binds anything,
///  so a folder without one was never touched by it.
///  A handler that unmounts a clone at its slot,
///  as every one since 2026-12-16 does,
///  writes none (issue 7227).
///  A record still being written keeps the folder too:
///  the cleanup looks for it on its own (`matching_temporary`).
///  The writer and permissions are checked on the descriptor that supplies the bytes.
///  UID zero belongs to the root handler.
///  A report read without this check cannot justify deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedFolder(cache: Handle, guid: DatasetGuid): StagedFolderRecord | undefined
/// ```
fn recorded_folder(
    cache: &File,
    guid: DatasetGuid,
) -> Result<Option<StagedFolderRecord>, String> {
    let stored_text = match read_record_from(cache, guid, Some(libc::uid_t::MIN)) {
        Ok(text) => text,
        Err(error) => return Err(error.message()),
    };
    let Some(text) = stored_text else {
        return Ok(None);
    };
    return match record_from_text(&text, guid) {
        Ok(record) => Ok(Some(record)),
        Err(error) => Err(error.message()),
    };
}

/// The answer may have been superseded by the new mount by the time we check the folder.
/// Never substitute that mount for the unmount answer.
pub(crate) type SavedAnswer = Result<Option<CloneMountReceipt>, String>;

/// A completed unmount has no mounted identity.
/// For a cancelled removal,
/// only the busy rollback records the mounted clone and restoration of the slot.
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
            let mount_matches: bool = match answer.mount.as_ref() {
                Some(mount) => mount.source == record.dataset,
                None => false,
            };
            matches!(
                answer.failed_step.as_deref(),
                Some("bind-gone" | "bind-present")
            ) && mount_matches
        }
        ReceiptOutcome::Failed | ReceiptOutcome::Refused => false,
    };
}

/// A different boot invalidates the namespace numbers.
/// It does not excuse a different folder,
/// claim or record.
/// All successful paths still require a complete fresh mount table,
/// the held identity and an empty directory.
trait AnswerSource {
    /// The saved answer,
    /// fetched at the point the checks reach it.
    fn saved_answer(
        self,
        guid: DatasetGuid,
    ) -> SavedAnswer;
}

struct SavedAnswerSource<'a>(Option<&'a SavedAnswer>);

impl AnswerSource for SavedAnswerSource<'_> {
    fn saved_answer(
        self,
        guid: DatasetGuid,
    ) -> SavedAnswer {
        return match self.0 {
            Some(saved) => saved.clone(),
            None => recorded_answer(guid),
        };
    }
}

#[cfg(test)]
struct ClosureAnswerSource<F>(F);

#[cfg(test)]
impl<F: FnOnce() -> SavedAnswer> AnswerSource for ClosureAnswerSource<F> {
    fn saved_answer(
        self,
        _guid: DatasetGuid,
    ) -> SavedAnswer {
        return (self.0)();
    }
}

fn check_answer_ready<S: AnswerSource>(
    claim: &StagingClaim,
    record: &StagedFolderRecord,
    boot: &str,
    namespace: impl FnOnce() -> std::io::Result<(u64, u64)>,
    answer: S,
) -> Result<(), String> {
    if claim.guid != record.guid
        || !claim.identity.differences(&record.identity).is_empty()
        || claim.nonce != record.nonce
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
    let current = match namespace() {
        Ok(current) => current,
        Err(error) => {
            return Err(format!(
                "could not check the current mount namespace: {error}"
            ));
        }
    };
    if current != (record.namespace_device, record.namespace_inode) {
        return Err(String::from(
            "this command and the handler see different mount namespaces. Check the folder from the handler's namespace",
        ));
    }
    let reply: SavedAnswer = answer.saved_answer(claim.guid);
    let Some(receipt) = reply? else {
        return Err(String::from(
            "the unmount receipt is missing. Retry the removal to get a fresh answer",
        ));
    };
    if !settled_answer(&receipt, record) {
        return Err(format!(
            "the handler's {} receipt reports {} and does not prove this staging request was cleared or rolled back. Keep the records and check the mount before retrying",
            receipt.operation.word(),
            receipt.outcome.word()
        ));
    }
    return Ok(());
}

#[cfg(test)]
fn check_answer(
    claim: &StagingClaim,
    record: &StagedFolderRecord,
    boot: &str,
    namespace: impl FnOnce() -> std::io::Result<(u64, u64)>,
    answer: impl FnOnce() -> SavedAnswer,
) -> Result<(), String> {
    return check_answer_ready(claim, record, boot, namespace, ClosureAnswerSource(answer));
}

/// Recheck the exact record at the last destructive boundary.
/// The live caller keeps the claim reserved throughout the mount read and rmdir.
pub(super) fn verify_release(
    cache: &File,
    claim: &StagingClaim,
    answer: Option<&SavedAnswer>,
) -> Result<(), String> {
    // What: a folder the handler never bound anything onto needs no answer of the handler's.
    // Why:  the caller still proves the claim's owner, the folder's identity, the mount table and that it is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (record === undefined) return;
    // ```
    let Some(record) = recorded_folder(cache, claim.guid)? else {
        return Ok(());
    };
    let boot = match read_plain_text(Path::new(BOOT_ID_PATH)) {
        Ok(boot) => boot,
        Err(error) => return Err(format!("could not read the boot ID: {error}")),
    };
    return check_answer_ready(
        claim,
        &record,
        boot.trim(),
        mount_namespace_pair,
        SavedAnswerSource(answer),
    );
}

/// Controls never enter a release build.
#[cfg(test)]
#[path = "staging_release_proof_tests.rs"]
mod tests;
