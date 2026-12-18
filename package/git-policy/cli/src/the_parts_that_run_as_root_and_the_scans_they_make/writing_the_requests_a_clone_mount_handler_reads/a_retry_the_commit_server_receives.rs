//! What:
//! Run the account's ZFS retry on the commit server's blocking pool.
//! Why:
//! The socket only carries a hint.
//! Derive the common directory from the git directory the instance serves,
//! re-read the private claim and compare it with the clone's local request before sending one fresh sweep nonce.
//! No release of the caller's terminal,
//! no commit and no response depends on the ZFS transaction group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const expected = parseClaim(message);
//! retryIfStillWaiting(expected, () => readAndMatchClone(expected));
//! ```

/// An account may only change the sweep nonce.
/// Leave the desired state property alone.
use super::clone_mount_intent_write::nudge_property;
/// Request and receipt formats belong to the mount protocol.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    clone_mount_intent::{IntentReading,read_intent},
    clone_mount_receipts_folder::ReceiptsFolder,
    request_nonce::RequestNonce,
    unanswered_request_entry::{RequestEntry,RequestOutcome,parse_entry},
    unanswered_request_names::EntryName,
    unanswered_requests_folder::UnansweredRequests,
    unanswered_requests_while_the_helper_runs::{NextAction,NudgeResult,retry_a_claim},
};
/// Use the same kernel object type that the sweep accepts for a mount.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::DMU_OBJECT_SET_FILESYSTEM;
/// No device request precedes the compatibility verdict.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::{BeforeRequests,LiveGate,Verdict};
/// A linked worktree names its common folder in a plain file.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::{bytes_named,common_directory_named_by};
/// The typed device keeps an errno on failed writes.
use monochromatic_zfs_request_to_openzfs_kernel_device::{CompatibilityStep, DatasetIdentity, ZfsDevice};
/// The worktree and its common directory can have distinct paths.
use std::path::{Path,PathBuf};
/// The original request starts the grace period.
use std::time::SystemTime;

/// What:
/// Read the instance's common directory,
/// distinguishing a main checkout from an unreadable link.
/// Why:
/// No message may choose a second directory containing the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return hasCommonPointer(gitDir) ? resolveCommonPointer(gitDir) : gitDir;
/// ```
fn common_directory(git_dir: &Path) -> Option<PathBuf> {
    if !git_dir.is_absolute() {
        return None;
    }
    return match bytes_named(git_dir).ok()? {
        None => Some(git_dir.to_path_buf()),
        Some(_) => common_directory_named_by(git_dir),
    };
}

/// What:
/// Decode a handoff only when its number,
/// entry and claimed state agree.
/// Why:
/// The entry on the socket is the one expected by the winner.
/// Reading whatever stands now could retry a later wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (name.guid === claim.guid && claim.outcome === "claimed") return {name, claim};
/// ```
fn expected_claim(
    attempt: &str,
    text: &str,
) -> Option<(EntryName, RequestEntry)> {
    let name = EntryName::parse(attempt).ok()?;
    let claim = parse_entry(text).ok()?;
    if name.guid != claim.guid
        || name.file_name() != attempt
        || claim.outcome != RequestOutcome::Claimed
        || claim.text() != text
    {
        return None;
    }
    return Some((name, claim));
}

/// What:
/// Check the live clone and distinguish evidence of a superseded request from a failed read.
/// Why:
/// A recycled name does not prove the old clone is gone.
/// Only an absent intent or a different nonce on the same clone can end a stale wait after its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isSameClone(found, claim)) return "unknown";
/// return localIntentMatches(found, claim) ? write : checkIfSuperseded(found, claim);
/// ```
fn compare_intent<Write>(
    claim: &RequestEntry,
    found: &DatasetIdentity,
    write: Write,
) -> NextAction<Write> {
    let stats = &found.stats;
    if stats.dds_guid != claim.guid.value()
        || stats.dds_type != DMU_OBJECT_SET_FILESYSTEM
        || stats.dds_is_snapshot != 0
        || stats.dds_redacted != 0
        || stats.dds_inconsistent != 0
        || stats.origin().is_empty()
    {
        return NextAction::RefusedDevice;
    }
    return match read_intent(Some(&found.properties), &claim.dataset) {
        IntentReading::Request(intent) if intent.nonce != claim.nonce => {
            NextAction::NoMatchingIntent
        }
        IntentReading::Request(intent) if intent.operation == claim.operation => {
            NextAction::Write(write)
        }
        IntentReading::Absent => NextAction::NoMatchingIntent,
        IntentReading::Request(_)
        | IntentReading::Inherited {
            ..
        }
        | IntentReading::Refused(_) => NextAction::RefusedDevice,
    };
}

/// What:
/// Classify the kernel answer to the write itself.
/// Why:
/// Only a write that reports a missing clone ends this retry.
/// An unknown outcome stays retryable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return writeSweepNonce() ? "nudged" : classifyWriteFailure();
/// ```
fn write_nonce(
    device: &ZfsDevice,
    clone: &str,
) -> NudgeResult {
    let Ok(nonce) = RequestNonce::fresh() else {
        return NudgeResult::Refused;
    };
    return match device.set_prop(clone, &nudge_property(&nonce)) {
        Ok(_) => NudgeResult::Written,
        Err(error) if error.errno() == Some(libc::ENOENT) => NudgeResult::CloneGone,
        Err(_) => NudgeResult::Refused,
    };
}

/// What:
/// Keeps a write that owns its device and dataset until the retry runs it.
/// Why:
/// The retry keeps this callback after the comparison returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptWrite = (write) => write;
/// ```
fn kept_write<Write: FnOnce() -> NudgeResult + 'static>(write: Write) -> Write {
    return write;
}

/// What:
/// Keeps a read callback that owns its claim through the retry call.
/// Why:
/// The retry runs the callback after its first claim check,
/// and the callback holds a copy of the claim for that duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryWithKeptRead(folder, receipts, name, claim, now, read) {
///   retryAClaim(folder, receipts, name, claim, now, read);
/// }
/// ```
fn retry_with_kept_read<
    Write: FnOnce() -> NudgeResult,
    Read: FnOnce() -> NextAction<Write> + 'static,
>(
    folder: &UnansweredRequests,
    receipts: &ReceiptsFolder,
    name: EntryName,
    claim: &RequestEntry,
    now: SystemTime,
    read: Read,
) {
    retry_a_claim(folder, receipts, name, claim, now, read);
}

/// What:
/// Keep the verified device open between the read and the conditional property write.
/// Why:
/// The missing device is reported separately from an unproved layout,
/// even when the gate found it missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const device = openIfCompatible();
/// return checkIdentity(device.read(claim.dataset), () => writeNonce(device, claim.dataset));
/// ```
fn prepare(
    gate: &dyn BeforeRequests,
    claim: &RequestEntry,
) -> NextAction<impl FnOnce() -> NudgeResult + use<>> {
    if let Verdict::Refused(reason) = gate.verdict() {
        return if reason.step == CompatibilityStep::Device {
            NextAction::RefusedDevice
        } else {
            NextAction::RefusedGate
        };
    }
    let Ok(device) = ZfsDevice::open() else {
        return NextAction::RefusedDevice;
    };
    let Ok(found) = device.objset_stats(&claim.dataset) else {
        return NextAction::RefusedDevice;
    };
    let dataset = claim.dataset.clone();
    return compare_intent(
        claim,
        &found,
        kept_write(move || return write_nonce(&device, &dataset)),
    );
}

/// What:
/// Receive the handoff only as the nonprivileged account of the command.
/// Why:
/// A service started with another identity must never turn a private request into a privileged operation.
/// The server has checked its peer and its instance before this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (isOrdinaryAccount()) retryCurrentClaim(directory, message);
/// ```
pub(crate) fn handle(
    git_dir: &Path,
    attempt: &str,
    text: &str,
) {
    let account = rustix::process::geteuid();
    if account.is_root() || account != rustix::process::getuid() {
        return;
    }
    let Some((name, claim)) = expected_claim(attempt, text) else {
        return;
    };
    let Some(directory) = common_directory(git_dir) else {
        return;
    };
    let folder = UnansweredRequests::in_the_common_dir(&directory);
    let prepared_claim: RequestEntry = claim.clone();
    retry_with_kept_read(
        &folder,
        &ReceiptsFolder::live(),
        name,
        &claim,
        SystemTime::now(),
        move || return prepare(&LiveGate, &prepared_claim),
    );
}

/// Refused gate,
/// clone identity and intent controls use no live device.
#[cfg(test)]
#[path = "a_retry_the_commit_server_receives_tests.rs"]
mod tests;
