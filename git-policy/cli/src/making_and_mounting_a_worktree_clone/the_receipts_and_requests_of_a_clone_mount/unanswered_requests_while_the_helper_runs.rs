//! What:
//! Decide whether the commit server can still retry a mount request after a command wins the next attempt.
//! Why:
//! A slow device check can outlive the wait,
//! a receipt or even the request itself.
//! Check the same private claim and receipt on both sides of that work.
//! A device refusal never retires the request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (stillWaiting()) {
//!   const action = readIntent();
//!   if (stillWaiting()) record(action());
//! }
//! ```

/// The same receipt folder a waiting command reads.
use super::clone_mount_receipts_folder::ReceiptsFolder;
/// How long a newly written request can be waiting for its property to commit.
use super::mount_request_wait::PROVISIONAL_MOUNT_REQUEST_DEADLINE;
/// The private claim and what can be reported about it.
use super::unanswered_request_entry::{RequestEntry, RequestOutcome};
/// The winning attempt number is part of the handoff.
use super::unanswered_request_names::EntryName;
/// Receipt matching has one definition for the command and the service.
use super::unanswered_requests_before_a_command::the_receipt_answers;
/// Every change is relative to a proven directory.
use super::unanswered_requests_folder::UnansweredRequests;
/// The timestamp stored with the original request,
/// independent of the retry's modification time.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
/// The instant of the initial examination,
/// before any slow device read.
use std::time::SystemTime;

/// What the compatibility check and read of the clone establish.
/// Only a matching local intent supplies a write,
/// held until the last check of the claim.
pub(crate) enum NextAction<Write> {
    /// An incompatible or unproved kernel layout prevented a read.
    RefusedGate,
    /// The device,
    /// dataset identity or intent could not be verified.
    RefusedDevice,
    /// A successful read found an absent intent or another nonce.
    NoMatchingIntent,
    /// A single use of the same open device that returned the matching intent.
    Write(Write),
}

/// What the property write established,
/// independently of the handler's eventual answer.
pub(crate) enum NudgeResult {
    /// ZFS accepted the sweep nonce.
    Written,
    /// Nothing establishes the disappearance of the clone.
    Refused,
    /// The write found no such clone.
    CloneGone,
}

/// What:
/// Skip the device or the write when the claim has changed or the receipt has arrived.
/// Why:
/// A replacement request can reuse the same file name.
/// Compare the whole entry on a fresh open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isCurrent(name, claim)) return false;
/// if (answered(claim)) { retire(claim); return false; }
/// return true;
/// ```
fn still_waiting(
    folder: &UnansweredRequests,
    receipts: &ReceiptsFolder,
    name: EntryName,
    claim: &RequestEntry,
) -> bool {
    if !folder.still_owns_the_claim(name, claim) {
        return false;
    }
    if the_receipt_answers(receipts, claim) {
        folder.remove_answered(claim);
        return false;
    }
    return true;
}

/// What:
/// An absent or replaced intent settles only an entry strictly older than the mount request deadline.
/// Why:
/// The entry goes to disk before the intent.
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
    return match now.duration_since(written) {
        Ok(age) => age > PROVISIONAL_MOUNT_REQUEST_DEADLINE,
        Err(_error) => false,
    };
}

/// What:
/// Resolve one winning claim.
/// Only the commit server supplies a real device read and write.
/// Why:
/// An unknown result has to stay retryable.
/// The successful property write itself answers no mount request.
/// Only a receipt,
/// a proved stale intent or the disappearance of the clone ends these attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!stillWaiting()) return;
/// const action = read();
/// if (stillWaiting()) settle(action);
/// ```
pub(crate) fn retry_a_claim<Write: FnOnce() -> NudgeResult>(
    folder: &UnansweredRequests,
    receipts: &ReceiptsFolder,
    name: EntryName,
    claim: &RequestEntry,
    now: SystemTime,
    read: impl FnOnce() -> NextAction<Write>,
) {
    if !still_waiting(folder, receipts, name, claim) {
        return;
    }
    let action = read();
    if !still_waiting(folder, receipts, name, claim) {
        return;
    }
    let outcome = match action {
        NextAction::RefusedGate => RequestOutcome::RefusedGate,
        NextAction::RefusedDevice => RequestOutcome::RefusedDevice,
        NextAction::NoMatchingIntent => {
            if past_the_commit_window(claim, now) {
                folder.remove_answered(claim);
            }
            return;
        }
        NextAction::Write(write) => match write() {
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
