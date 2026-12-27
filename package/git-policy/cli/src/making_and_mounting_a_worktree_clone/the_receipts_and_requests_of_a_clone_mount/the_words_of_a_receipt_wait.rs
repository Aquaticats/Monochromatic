//! What:
//!  The words a receipt wait gives a person:
//!  what it last saw,
//!  why it ended without an answer,
//!  and the timeout report that names the request and the way to inspect the handler.
//! Why:
//!  A timeout is not cancellation,
//!  so the report names the durable request,
//!  the last observation and the journal and receipts to read
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Waiting and refusal").
//!  An absent results directory is not a refusal:
//!  the first request after a boot meets no directory at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = WaitRefusal.message();
//! ```

use std::path::PathBuf;
use std::time::Duration;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
use super::clone_mount_receipts_folder_refusals::{
    NO_DOCTOR_LINE_AND_NO_INSTALLED_UNIT,
    RESULTS_DIRECTORY,
    ReceiptsRefusal,
};
use super::the_request_a_clone_receipt_answers::{
    MountRequest,
    StaleReason,
};
use super::whether_the_pool_or_the_root_half_still_works::A_FEW_SECONDS;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;

/// The boot unit can finish long before a ZFS event reaches the handler.
/// Match the root decision to this request even when the journal has no service field.
pub(crate) const MOUNT_EVENT_JOURNAL: &str = "For event decisions run `journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0` as an administrator and match the dataset and time.";

/// What:
///  Advice shared by the caller watching a slot and the callers waiting for a receipt.
///
/// Why:
///  A request can outlive its command even if writing the local record failed.
///  Only a build that offers recorded work to the commit server can promise that trigger.
pub(crate) const NEXT_RETRY_AFTER_A_DEADLINE: &str = if cfg!(all(
    target_os = "linux",
    feature = "zfs-lost-event-nudge"
)) {
    " If the request is still in `zfs-unanswered-requests`, the next Git command in this repository that the wrapper forwards after the retry gap can ask the running commit server for another sweep. With no Git commands there is no periodic retry."
} else {
    ""
};

/// What:
///  What the wait last saw when its deadline passed,
///  where it saw anything.
/// Why:
///   "The handler filed another request's result" and "the results directory
///  is not there yet" send a person to different places,
///  and neither is an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LastObservation = { kind: 'absent-directory'; path } | { kind: 'stale'; reason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LastObservation {
    /// The results directory was not there,
    /// which on a fresh boot is what a request's first wait finds.
    AbsentDirectory {
        /// The directory's path.
        path: PathBuf,
    },
    /// A receipt was on the file and is another request's answer.
    Stale(StaleReason),
}

impl LastObservation {
    /// The observation in words.
    pub fn word(&self) -> String {
        return match self {
            LastObservation::AbsentDirectory {
                path,
            } => {
                format!(
                    "The results directory {} was not there at the deadline, so the handler had filed nothing yet.",
                    path.display()
                )
            }
            LastObservation::Stale(reason) => format!(
                "The last receipt on the file is not this request's answer: {}.",
                reason.word()
            ),
        };
    }
}

/// What:
///  Why a wait ended without an answer.
/// Why:
///   A timeout and a refused directory are different answers,
///  and the timeout must retain the request and what it last saw,
///  so a person can tell "the handler has not filed" from "the handler filed another request's result".
///  An absent results directory is not a refusal:
///  the first request after a boot meets no directory at all,
///  and a wait that refused at once would never see the handler file its first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitRefusal = { kind: 'timed-out'; last?; request } | { kind: 'receipts'; refusal } | { kind: 'unread' };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum WaitRefusal {
    /// The deadline passed with no matching receipt.
    TimedOut {
        /// The request that was waited for.
        request: Box<MountRequest>,
        /// What the wait last saw,
        /// where it saw anything.
        last: Option<LastObservation>,
        /// The deadline,
        /// in milliseconds.
        deadline_millis: u128,
        /// How long the wait actually ran,
        /// in milliseconds.
        waited_millis: u128,
        /// Why the wait ended with no matching receipt,
        /// the pool's write groups and the root half's state.
        why_the_wait_ended: String,
    },
    /// The receipts directory or a file could not be used.
    Receipts(ReceiptsRefusal),
    /// The read of one receipt could not be given to the blocking pool.
    Unread {
        /// Why the pool gave no value.
        refusal: BlockingJobError,
    },
}

impl WaitRefusal {
    /// The refusal in words,
    /// naming the request,
    /// the last observation and the way to inspect the handler.
    pub fn message(&self) -> String {
        return match self {
            WaitRefusal::Receipts(refusal) => refusal.message(),
            WaitRefusal::Unread {
                refusal,
            } => format!(
                "no receipt could be read because the read could not be given to the blocking pool ({refusal}), so the requested operation was not confirmed in the caller's view. Nothing was matched, mounted or unmounted on a receipt. Ways forward: check the process limit (`ulimit -u`) and the control group's `pids.max`, then read the receipt files under {RESULTS_DIRECTORY}. {NO_DOCTOR_LINE_AND_NO_INSTALLED_UNIT}."
            ),
            WaitRefusal::TimedOut {
                request,
                last,
                deadline_millis: _,
                waited_millis,
                why_the_wait_ended,
            } => {
                let operation: &str = request.operation.word();
                let observed: String = match last {
                    Some(observation) => observation.word(),
                    None => String::from("No receipt was on the file when the wait ended."),
                };
                format!(
                    "no result for this request was filed within {waited_millis} milliseconds, so the {operation} was not confirmed in the caller's view. The request is operation `{operation}` under nonce {} for dataset GUID {} in boot {}. {observed} {why_the_wait_ended}. A deadline is not cancellation: the durable request stays on the clone and a later sweep may still act on it, so inspect before writing another request.{NEXT_RETRY_AFTER_A_DEADLINE} Ways forward: read the receipt files under {RESULTS_DIRECTORY}, one per clone dataset and named for that dataset's GUID, and check the slot's mount state before resuming the command that requested this {operation}. {MOUNT_EVENT_JOURNAL} {NO_DOCTOR_LINE_AND_NO_INSTALLED_UNIT}; do not retry a conflicting request until the clone's intent and mount state have been verified.",
                    request.nonce.as_str(),
                    request.dataset.file_name(),
                    request.boot
                )
            }
        };
    }
}

/// What:
///  Tell the person once,
///  after a few seconds,
///  why the wait is still going.
/// Why:
///  A wait past the deadline with no word looks hung,
///  and the slow write group's seconds are what explains it.
pub(super) fn tell_once_why(
    told: &mut bool,
    elapsed: Duration,
    request: &MountRequest,
    why: &str,
) {
    if *told || elapsed < A_FEW_SECONDS {
        return;
    }
    *told = true;
    warn(
        "mountRequestWait",
        format!(
            "the wait for the {} receipt goes on after {} s: {why}; it ends when the receipt is filed or the pool's slow write group and root's pass are over",
            request.operation.word(),
            elapsed.as_secs()
        )
        .as_str(),
    );
}

/// What:
///  The deadline's report for `request`,
///  with what the wait last saw and why it ended.
pub(super) fn timeout_report(
    request: &MountRequest,
    last: Option<LastObservation>,
    deadline: Duration,
    waited: Duration,
    why_the_wait_ended: String,
) -> WaitRefusal {
    return WaitRefusal::TimedOut {
        request: Box::new(request.clone()),
        last,
        deadline_millis: deadline.as_millis(),
        waited_millis: waited.as_millis(),
        why_the_wait_ended,
    };
}

/// The log tag of every decision this module takes.
pub(super) const TAG: &str = "mountRequestWait";
