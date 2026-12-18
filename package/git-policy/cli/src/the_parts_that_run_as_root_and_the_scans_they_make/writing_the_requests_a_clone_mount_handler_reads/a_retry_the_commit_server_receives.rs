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
    mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE,
    request_nonce::RequestNonce,
    unanswered_request_entry::{RequestEntry,RequestOutcome,parse_entry},
    unanswered_request_names::EntryName,
    unanswered_requests_folder::UnansweredRequests,
    unanswered_requests_while_the_helper_runs::{NextAction,NudgeResult},
};
/// Use the same kernel object type that the sweep accepts for a mount.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::DMU_OBJECT_SET_FILESYSTEM;
/// No device request precedes the compatibility verdict.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::{BeforeRequests,LiveGate,Verdict};
/// A linked worktree names its common folder in a plain file.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::{bytes_named,common_directory_named_by};
/// Entry reads use the handle of the folder that was opened.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{entry_names,open_entry_for_reading,open_folder};
/// The commit window has one definition for the command and the service.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
/// The typed device keeps an errno on failed writes.
use monochromatic_zfs_request_to_openzfs_kernel_device::{CompatibilityStep, DatasetIdentity, ZfsDevice};
/// Metadata carries the owning account and the permission bits a verified empty attempt needs.
use std::os::unix::fs::MetadataExt;
/// The worktree and its common directory can have distinct paths.
use std::path::{Path,PathBuf};
/// The original request starts the grace period.
use std::time::SystemTime;

/// The bits a file of the account's own may not carry.
const OTHER_WRITERS: u32 = 0o077;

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

/// How one prepared retry can end before or after the write.
enum ReadyRetry {
    /// The gate refused the operation before any device request.
    RefusedGate,
    /// The device,
    /// dataset identity or intent could not be verified.
    RefusedDevice,
    /// A successful read found an absent intent or another nonce.
    NoMatchingIntent,
    /// The open device and dataset that matched the claim.
    Write {
        /// The device kept open for the conditional write.
        device: ZfsDevice,
        /// The dataset whose intent matched the claim.
        dataset: String,
    },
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
) -> ReadyRetry {
    if let Verdict::Refused(reason) = gate.verdict() {
        return if reason.step == CompatibilityStep::Device {
            ReadyRetry::RefusedDevice
        } else {
            ReadyRetry::RefusedGate
        };
    }
    let Ok(device) = ZfsDevice::open() else {
        return ReadyRetry::RefusedDevice;
    };
    let Ok(found) = device.objset_stats(&claim.dataset) else {
        return ReadyRetry::RefusedDevice;
    };
    return match compare_intent(claim, &found, ()) {
        NextAction::Write(()) => ReadyRetry::Write {
            device,
            dataset: claim.dataset.clone(),
        },
        NextAction::RefusedGate => ReadyRetry::RefusedGate,
        NextAction::RefusedDevice => ReadyRetry::RefusedDevice,
        NextAction::NoMatchingIntent => ReadyRetry::NoMatchingIntent,
    };
}

/// What:
/// Checks the private folder still holds the expected claimed entry.
/// Why:
/// A higher attempt must be verified empty before the lower claim counts as current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = highestReadableEntry(folder, name.guid);
/// return entry?.name === name && entry.value === expected && higherAttemptsAreEmpty();
/// ```
fn still_owns_the_claim(
    folder: &UnansweredRequests,
    name: EntryName,
    expected: &RequestEntry,
) -> bool {
    let mut held: Option<RequestEntry> = None;
    for (candidate_name, candidate_entry) in folder.the_entries() {
        if candidate_name == name {
            held = Some(candidate_entry);
            break;
        }
    }
    let Some(entry) = held else {
        return false;
    };
    if entry != *expected || entry.outcome != RequestOutcome::Claimed {
        return false;
    }
    let Ok(opened) = open_folder(folder.path()) else {
        return false;
    };
    let Ok(names) = entry_names(&opened) else {
        return false;
    };
    let account: u32 = folder.account();
    for leaf in names {
        let Some(text) = leaf.to_str() else {
            continue;
        };
        let Ok(attempt) = EntryName::parse(text) else {
            continue;
        };
        if attempt.guid != name.guid || attempt.attempt <= name.attempt {
            continue;
        }
        let Ok(file) = open_entry_for_reading(&opened, leaf.as_os_str()) else {
            return false;
        };
        let Ok(facts) = file.metadata() else {
            return false;
        };
        if facts.uid() != account || facts.mode() & OTHER_WRITERS != 0 || facts.len() != 0 {
            return false;
        }
    }
    return true;
}

/// What:
/// Checks whether a receipt already answers the named claim.
/// Why:
/// A receipt that arrived while the device read ran ends the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receipt = receipts.read(entry.guid);
/// return receipt?.nonce === entry.nonce && receipt.operation === entry.operation;
/// ```
fn the_receipt_answers(
    receipts: &ReceiptsFolder,
    entry: &RequestEntry,
) -> bool {
    let Ok(Some(receipt)) = receipts.read(entry.guid) else {
        return false;
    };
    return receipt.nonce == entry.nonce && receipt.operation == entry.operation;
}

/// What:
/// Checks whether the claim can still be acted on before or after the read.
/// Why:
/// A changed claim or an answering receipt makes the retry stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!stillOwnsClaim()) return false;
/// if (receiptAnswers()) { removeAnswered(); return false; }
/// return true;
/// ```
fn still_waiting(
    folder: &UnansweredRequests,
    receipts: &ReceiptsFolder,
    name: EntryName,
    claim: &RequestEntry,
) -> bool {
    if !still_owns_the_claim(folder, name, claim) {
        return false;
    }
    if the_receipt_answers(receipts, claim) {
        folder.remove_answered(claim);
        return false;
    }
    return true;
}

/// What:
/// Checks whether an absent or replaced intent outlasts the commit window.
/// Why:
/// A failed clock comparison cannot prove that interval has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return now - parseTime(writtenAt) > mountRequestDeadline;
/// ```
fn past_the_commit_window(
    claim: &RequestEntry,
    now: SystemTime,
) -> bool {
    let Some(written) = instant_of_iso(&claim.written_at) else {
        return false;
    };
    let Ok(age) = now.duration_since(written) else {
        return false;
    };
    return age > PROVISIONAL_MOUNT_REQUEST_DEADLINE;
}

/// What:
/// Runs one retry from the claim check through the optional write.
/// Why:
/// The device stays open between the intent read and the write,
/// and an unknown result stays retryable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!stillWaiting()) return;
/// const action = prepare();
/// if (!stillWaiting()) return;
/// settle(action);
/// ```
fn retry_the_claim(
    folder: &UnansweredRequests,
    receipts: &ReceiptsFolder,
    name: EntryName,
    claim: &RequestEntry,
    now: SystemTime,
) {
    if !still_waiting(folder, receipts, name, claim) {
        return;
    }
    let action = prepare(&LiveGate, claim);
    if !still_waiting(folder, receipts, name, claim) {
        return;
    }
    let outcome = match action {
        ReadyRetry::RefusedGate => RequestOutcome::RefusedGate,
        ReadyRetry::RefusedDevice => RequestOutcome::RefusedDevice,
        ReadyRetry::NoMatchingIntent => {
            if past_the_commit_window(claim, now) {
                folder.remove_answered(claim);
            }
            return;
        }
        ReadyRetry::Write {
            device,
            dataset,
        } => match write_nonce(&device, &dataset) {
            NudgeResult::Written => RequestOutcome::Nudged,
            NudgeResult::Refused => RequestOutcome::RefusedDevice,
            NudgeResult::CloneGone => RequestOutcome::CloneGone,
        },
    };
    if folder.record_the_nudge_result(name, claim, outcome) && outcome == RequestOutcome::CloneGone
    {
        folder.remove_answered(claim);
    }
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
    retry_the_claim(
        &folder,
        &ReceiptsFolder::live(),
        name,
        &claim,
        SystemTime::now(),
    );
}

/// Refused gate,
/// clone identity and intent controls use no live device.
#[cfg(test)]
#[path = "a_retry_the_commit_server_receives_tests.rs"]
mod tests;
