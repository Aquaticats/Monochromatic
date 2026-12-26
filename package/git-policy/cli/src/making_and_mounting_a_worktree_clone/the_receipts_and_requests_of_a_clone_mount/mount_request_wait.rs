//! What:
//!  The wrapper's wait for the receipt that answers one request:
//!  the standing of a receipt it finds,
//!  the mount-request deadline,
//!  the bounded poll,
//!  and the timeout report that shows the last observation and the request.
//! Why:
//!  The design waits on a monotonic deadline and bounded waits,
//!  requires a matching receipt to be confirmed by the caller's own mount view,
//!  and asks a timeout to show the last observation,
//!  the matching request and how to inspect the handler
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Waiting and refusal").
//!  A stale result,
//!  from another request or another boot,
//!  is never the answer and authorizes no filesystem action:
//!  the wait keeps looking until its deadline and then reports what it saw.
//!  A deadline is not cancellation:
//!  the durable request may still act later,
//!  so the report says so rather than promising nothing happened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const receipt = waitForAnswer(folder, request, PROVISIONAL_MOUNT_REQUEST_DEADLINE);
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::{
    BlockingJobError,
    run_blocking_job,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::{
    NO_DOCTOR_LINE_AND_NO_INSTALLED_UNIT,
    RESULTS_DIRECTORY,
    ReceiptsRefusal,
};
use super::the_request_a_clone_receipt_answers::{
    MountRequest,
    ReceiptStanding,
    StaleReason,
    standing_of,
};
use super::unanswered_requests_during_a_wait::RecordedWait;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
    read_plain_text_at,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The bound on one caller's wait for a matching receipt,
///  in milliseconds.
/// Why:
///   The plan makes this the route's first ZFS wait constant and leaves its size to step 22
///  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
///  "Step 7:
/// The intent property,
/// the receipts and the readiness record",
///  and step 22),
///  so this value is provisional and cites the guest rounds that exist now
///  rather than claiming to be measured for the route.
///  The guest measurement of one property event through a test zedlet and the product receipt is here:
///  `package/git-policy/cli/doc/zfs-mount-receipt-deadline-measurement-2026-11-21.md`;
///  step 22 replaces this number when it sizes the wait.
///  The number is not derived from that measurement:
///  it is a provisional ceiling chosen to leave room far above the rounds the document records,
///  and no round has yet exercised a product handler that attaches a mount,
///  which step 8 adds.
pub const PROVISIONAL_MOUNT_REQUEST_DEADLINE: Duration = Duration::from_millis(30_000);

/// What:
///  How long a pool's write round runs before the wait reads it as still writing.
/// Why:
///  The owner's report of 2026-12-26 measured normal rounds under 0.5 s on the real pool,
///  and three rounds of 18.7,
///  30.2 and 15.0 s while a removal waited.
///  Reading the pool's own `/proc/spl/kstat/zfs/<pool>/txgs` needs no privilege,
///  and a round past this normal bound keeps the wait alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_ROUND_IS_LONG = 500n;
/// ```
pub(crate) const A_ROUND_IS_LONG: Duration = Duration::from_millis(500);

/// What:
///  How long a wait runs before it tells the person once why it is still waiting.
/// Why:
///  The owner asked that while waiting longer than a few seconds the person read once why,
///  with the seconds of the open write round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FEW_SECONDS = 5000n;
/// ```
pub(crate) const A_FEW_SECONDS: Duration = Duration::from_secs(5);

/// The folder the pool keeps its kstat files under.
pub(crate) const POOL_KSTAT_ROOT: &str = "/proc/spl/kstat/zfs";

/// The tree this process reads mount namespaces and uptime from.
pub(crate) const PROC_ROOT: &str = "/proc";

/// The program root's installed copy runs at.
/// Why:
///  Copied from `attaching_a_zfs_clone_folder`'s `ROOT_COPY_PATH`,
///  which the root modes and the add name,
///  so a root pass that is running is recognised by the program it runs.
pub(crate) const ROOT_HALF_PROGRAM: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// What:
///  Where the wait reads whether its request is still alive.
/// Why:
///  A control hands in a stand-in `/proc` and kstat folder,
///  and the release reads this machine's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Liveness = { kstatRoot: string; procRoot: string; rootHalfProgram: string };
/// ```
pub(crate) struct TheRequestsLiveness<'a> {
    /// The folder holding each pool's `txgs` file.
    pub(crate) kstat_root: &'a Path,
    /// The process tree and `uptime` file.
    pub(crate) proc_root: &'a Path,
    /// The program root's installed copy runs at.
    pub(crate) root_half_program: &'a str,
}

impl TheRequestsLiveness<'static> {
    /// What:
    ///  The release's own reads:
    ///  this machine's `/proc` and kstat folder.
    /// Why:
    ///  Reading the pool's write round needs no privilege.
    pub(crate) fn live() -> TheRequestsLiveness<'static> {
        return TheRequestsLiveness {
            kstat_root: Path::new(POOL_KSTAT_ROOT),
            proc_root: Path::new(PROC_ROOT),
            root_half_program: ROOT_HALF_PROGRAM,
        };
    }

    /// What:
    ///  A probe that never finds the request alive,
    ///  so a bounded wait keeps its exact deadline.
    /// Why:
    ///  Controls of the old deadline need a wait that does not read the host they run on.
    pub(crate) fn dead() -> TheRequestsLiveness<'static> {
        return TheRequestsLiveness {
            kstat_root: Path::new("/nonexistent-kstat-root"),
            proc_root: Path::new("/nonexistent-proc-root"),
            root_half_program: ROOT_HALF_PROGRAM,
        };
    }
}

/// What:
///  What one liveness read answered.
/// Why:
///  The wait either goes on with the reason a person reads once,
///  or ends with the words that say why it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LivenessRead = { alive: true; why: string } | { alive: false; why: string };
/// ```
pub(crate) enum LivenessRead {
    /// The pool's round is still open or root's pass still runs.
    Alive {
        /// The reason a person reads.
        why: String,
    },
    /// Neither is true,
    /// or neither could be read.
    NotAlive {
        /// The words the timeout report carries.
        why: String,
    },
}

/// What:
///  What one read of the pool's `txgs` file came to.
/// Why:
///  An unreadable file is its own answer,
///  so a report says it was not read rather than that no round was open.
enum RoundRead {
    /// The open write round has run at least `A_ROUND_IS_LONG`.
    OpenFor(Duration),
    /// No write round is open long.
    Quiet,
    /// The pool's round could not be read.
    Unread(String),
}

/// What:
///  Read the pool's open write round from its own kstat file.
/// Why:
///  `/proc/spl/kstat/zfs/<pool>/txgs` prints the open transaction group with state `O`
///  and its birth in nanoseconds on the boot clock,
///  and reading it needs no privilege.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const round = readTheOpenRound('/proc/spl/kstat/zfs', '/proc');
/// ```
fn read_the_open_round(
    kstat_root: &Path,
    proc_root: &Path,
) -> RoundRead {
    let uptime_path: PathBuf = proc_root.join("uptime");
    let uptime_text: String = match read_plain_text_at(uptime_path.as_path(), SMALL_FILE_LIMIT) {
        Ok(text) => text,
        Err(error) => {
            return RoundRead::Unread(format!(
                "{} could not be read ({error})",
                uptime_path.display()
            ));
        }
    };
    let Some(seconds) = uptime_text.split_whitespace().next().and_then(|one| {
        return one.parse::<f64>().ok();
    }) else {
        return RoundRead::Unread(format!("{} held no seconds figure", uptime_path.display()));
    };
    let uptime_nanos: i128 = (seconds * 1_000_000_000.0) as i128;
    let pools = match std::fs::read_dir(kstat_root) {
        Ok(listed) => listed,
        Err(error) => {
            return RoundRead::Unread(format!(
                "{} could not be listed ({error})",
                kstat_root.display()
            ));
        }
    };
    let mut longest: Option<Duration> = None;
    let mut unread: Option<String> = None;
    for pool in pools {
        let Ok(entry) = pool else {
            continue;
        };
        let txgs_path: PathBuf = entry.path().join("txgs");
        let text: String = match read_plain_text_at(txgs_path.as_path(), SMALL_FILE_LIMIT) {
            Ok(text) => text,
            Err(error) => {
                unread = Some(format!(
                    "{} could not be read ({error})",
                    txgs_path.display()
                ));
                continue;
            }
        };
        for line in text.lines().skip(1) {
            let mut fields = line.split_whitespace();
            let _txg = fields.next();
            let Some(birth) = fields.next().and_then(|one| {
                return one.parse::<i128>().ok();
            }) else {
                continue;
            };
            let Some(state) = fields.next() else {
                continue;
            };
            if state != "O" {
                continue;
            }
            let age_nanos: i128 = uptime_nanos.saturating_sub(birth).max(0);
            let age: Duration = Duration::from_nanos(u64::try_from(age_nanos).unwrap_or(u64::MAX));
            if longest.is_none_or(|held| {
                return age > held;
            }) {
                longest = Some(age);
            }
        }
    }
    if let Some(age) = longest
        && age >= A_ROUND_IS_LONG
    {
        return RoundRead::OpenFor(age);
    }
    if let Some(said) = unread {
        return RoundRead::Unread(said);
    }
    return RoundRead::Quiet;
}

/// What:
///  Whether root's pass still runs,
///  read from the process table.
/// Why:
///  Root's handler is a short-lived process that runs one pass,
///  so a live process running that program is a pass still running,
///  and a process tree with none is a dead root half.
fn the_root_half_runs(
    proc_root: &Path,
    program: &str,
) -> Result<bool, String> {
    let listing = match std::fs::read_dir(proc_root) {
        Ok(listed) => listed,
        Err(error) => {
            return Err(format!(
                "{} could not be listed ({error})",
                proc_root.display()
            ));
        }
    };
    for listed in listing {
        let Ok(entry) = listed else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.chars().all(|character| {
            return character.is_ascii_digit();
        }) {
            continue;
        }
        let cmdline: PathBuf = entry.path().join("cmdline");
        let Ok(bytes) = read_plain_file(cmdline.as_path(), SMALL_FILE_LIMIT) else {
            continue;
        };
        let first: &[u8] = bytes
            .split(|byte| {
                return *byte == 0;
            })
            .next()
            .unwrap_or(&[]);
        if first == program.as_bytes() {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Whether the request this wait answers is still alive,
///  and the words that say so.
/// Why:
///  The wait goes on while the pool's round is open or root's pass runs,
///  and a dead root half with no open round ends it as before.
///  Where the pool's round cannot be read the report says so,
///  and the root half alone decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = readTheRequestsLiveness(liveness);
/// ```
pub(crate) fn read_the_requests_liveness(liveness: &TheRequestsLiveness<'_>) -> LivenessRead {
    let round: RoundRead = read_the_open_round(liveness.kstat_root, liveness.proc_root);
    let root_half = the_root_half_runs(liveness.proc_root, liveness.root_half_program);
    let pool_writing: Option<Duration> = match &round {
        RoundRead::OpenFor(age) => Some(*age),
        RoundRead::Quiet | RoundRead::Unread(_) => None,
    };
    let root_running: bool = matches!(root_half, Ok(true));
    if pool_writing.is_some() || root_running {
        let mut parts: Vec<String> = Vec::new();
        if let Some(age) = pool_writing {
            parts.push(format!(
                "the pool is still writing (its open write round has run {} s)",
                age.as_secs()
            ));
        }
        if root_running {
            parts.push(String::from("the root half is still running its pass"));
        }
        return LivenessRead::Alive {
            why: parts.join(", and "),
        };
    }
    let pool_word: String = match &round {
        RoundRead::Unread(said) => format!(
            "The pool's write round could not be read ({said}), so it did not keep the wait going"
        ),
        RoundRead::Quiet | RoundRead::OpenFor(_) => {
            String::from("The pool's write round is not open")
        }
    };
    let root_word: String = match root_half {
        Ok(true) => String::from("the root half is still running its pass"),
        Ok(false) => String::from("the root half is not running"),
        Err(said) => format!("the root half could not be checked ({said})"),
    };
    return LivenessRead::NotAlive {
        why: format!("{pool_word}, and {root_word}"),
    };
}

/// What:
///  How long one poll waits between reads of the receipts directory.
/// Why:
///   The handler files a receipt once,
///  so the wait has nothing to gain from a tight loop,
///  and a fixed small interval keeps the account's CPU use bounded without a synthetic-load test.
pub const MOUNT_REQUEST_POLL_INTERVAL: Duration = Duration::from_millis(50);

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
        /// Why the wait ended with no matching receipt,
        /// the pool's round and the root half's state.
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
                deadline_millis,
                why_the_wait_ended,
            } => {
                let operation: &str = request.operation.word();
                let observed: String = match last {
                    Some(observation) => observation.word(),
                    None => String::from("No receipt was on the file at the deadline."),
                };
                format!(
                    "no result for this request was filed within {deadline_millis} milliseconds, so the {operation} was not confirmed in the caller's view. The request is operation `{operation}` under nonce {} for dataset GUID {} in boot {}. {observed} {why_the_wait_ended}. A deadline is not cancellation: the durable request stays on the clone and a later sweep may still act on it, so inspect before writing another request.{NEXT_RETRY_AFTER_A_DEADLINE} Ways forward: read the receipt files under {RESULTS_DIRECTORY}, one per clone dataset and named for that dataset's GUID, and check the slot's mount state before resuming the command that requested this {operation}. {MOUNT_EVENT_JOURNAL} {NO_DOCTOR_LINE_AND_NO_INSTALLED_UNIT}; do not retry a conflicting request until the clone's intent and mount state have been verified.",
                    request.nonce.as_str(),
                    request.dataset.file_name(),
                    request.boot
                )
            }
        };
    }
}

/// What:
///  Wait for the receipt that answers `request` until `deadline` passes.
/// Why:
///   The read is a storage call,
///  so a job of the blocking pool carries it and no worker of the runtime is held by it
///  (`doc/planning/git-policy-cli-full-tokio.md`,
///  "Full on tokio.
/// Multi-thread.").
///  A results directory that is not there yet keeps the wait looking rather
///  than ending it,
///  because a boot's first request meets no directory at all.
///
/// # Errors
/// The receipts directory or a file could not be used,
/// the read could not be given to the blocking pool,
/// or the deadline passed with no matching receipt.
pub async fn wait_for_answer(
    folder: &ReceiptsFolder,
    request: &MountRequest,
    deadline: Duration,
) -> Result<CloneMountReceipt, WaitRefusal> {
    return wait_for_bounded_answer(
        folder,
        request,
        deadline,
        None,
        &TheRequestsLiveness::dead(),
    )
    .await;
}

/// What:
///  Wait for the receipt that answers `request`,
///  going on past `deadline` while the request is alive,
///  which means the pool's write round is still open or root's pass still runs.
/// Why:
///  A removal gave up at 30 s while the pool's write rounds ran 18.7,
///  30.2 and 15.0 s
///  and root's pass had started at 14:30:43 and got past its start check at 14:31:25
///  (owner's report of 2026-12-26).
///  A dead root half with no open round still ends the wait at the deadline with words that say so.
///
/// # Errors
/// The receipts directory or a file could not be used,
/// the read could not be given to the blocking pool,
/// or the wait ended with no matching receipt.
pub(crate) async fn wait_for_answer_while_alive(
    folder: &ReceiptsFolder,
    request: &MountRequest,
    deadline: Duration,
) -> Result<CloneMountReceipt, WaitRefusal> {
    return wait_for_recorded_answer_while_alive(
        folder,
        request,
        deadline,
        None,
        &TheRequestsLiveness::live(),
    )
    .await;
}

/// What:
/// Read a receipt with the opportunity to retry the request the caller already recorded.
/// Why:
/// A lost event can strand a waiting removal or its reversal.
/// A read that blocks past the deadline must not make the caller wait for the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await waitForRecordedAnswer(receipts, request, deadline, pending);
/// ```
#[cfg(test)]
pub(crate) async fn wait_for_recorded_answer(
    folder: &ReceiptsFolder,
    request: &MountRequest,
    deadline: Duration,
    pending: Option<RecordedWait>,
) -> Result<CloneMountReceipt, WaitRefusal> {
    return wait_for_bounded_answer(
        folder,
        request,
        deadline,
        pending,
        &TheRequestsLiveness::dead(),
    )
    .await;
}

/// What:
///  The recorded-answer wait that goes on while the request is alive,
///  for the removal and its reversal.
/// Why:
///  A request whose pool is writing or whose root pass runs is still answered later,
///  so the wait ends on its receipt and not on a clock alone.
///
/// # Errors
/// The receipts directory or a file could not be used,
/// the read could not be given to the blocking pool,
/// or the wait ended with no matching receipt.
pub(crate) async fn wait_for_recorded_answer_while_alive(
    folder: &ReceiptsFolder,
    request: &MountRequest,
    deadline: Duration,
    pending: Option<RecordedWait>,
    liveness: &TheRequestsLiveness<'_>,
) -> Result<CloneMountReceipt, WaitRefusal> {
    return wait_for_bounded_answer(folder, request, deadline, pending, liveness).await;
}

/// What:
///  The one poll loop,
///  bounded by `deadline` alone or extended while the request is alive.
/// Why:
///  One loop keeps the receipt reading,
///  the stale observation and the warning line the same for every caller.
async fn wait_for_bounded_answer(
    folder: &ReceiptsFolder,
    request: &MountRequest,
    deadline: Duration,
    mut pending: Option<RecordedWait>,
    liveness: &TheRequestsLiveness<'_>,
) -> Result<CloneMountReceipt, WaitRefusal> {
    let started: tokio::time::Instant = tokio::time::Instant::now();
    let mut last: Option<LastObservation> = None;
    let mut told_why: bool = false;
    loop {
        // The read is raced against what is left of the deadline, so a read the filesystem holds past its time answers the
        // report rather than the wait: a job of the blocking pool cannot be cancelled, so dropping its handle only stops this
        // wait from hearing it, which is what a deadline asks for.
        let read = read_the_receipt(folder, request);
        let answer = match remaining(started.elapsed(), deadline) {
            // A read at the deadline still wins, as it did before: an answer filed at that instant is the answer.
            None => read.await?,
            Some(left) => tokio::select! {
                biased;
                outcome = read => outcome?,
                () = tokio::time::sleep(left) => {
                    let ended: LivenessRead = read_the_requests_liveness(liveness);
                    match ended {
                        LivenessRead::Alive {
                            why,
                        } => {
                            tell_once_why(&mut told_why, started.elapsed(), request, why.as_str());
                            continue;
                        }
                        LivenessRead::NotAlive {
                            why,
                        } => return Err(timeout_report(request, last, deadline, why)),
                    }
                }
            },
        };
        if started.elapsed() >= A_FEW_SECONDS
            && !told_why
            && let LivenessRead::Alive {
                why,
            } = read_the_requests_liveness(liveness)
        {
            tell_once_why(&mut told_why, started.elapsed(), request, why.as_str());
        }
        // The recorded wait stays with this loop for the whole wait: the update runs on the blocking pool and never
        // inside the read future that a deadline sleep can drop.
        let elapsed: Duration = started.elapsed();
        let recorded: Option<RecordedWait> = pending.take();
        let kept = run_blocking_job(move || {
            let mut held: Option<RecordedWait> = recorded;
            if let Some(mut filed) = held.take() {
                match &answer {
                    Ok(Some(ReceiptStanding::Answer(_))) => filed.answered(),
                    Ok(_)
                    | Err(ReceiptsRefusal::DirectoryAbsent {
                        ..
                    }) => {
                        filed.still_waiting(elapsed);
                        held = Some(filed);
                    }
                    Err(_) => {}
                }
            }
            return (answer, held);
        })
        .await;
        let (read_outcome, pending_after) = match kept {
            Ok(outcome) => outcome,
            Err(refusal) => {
                return Err(WaitRefusal::Unread {
                    refusal,
                });
            }
        };
        pending = pending_after;
        match read_outcome {
            Ok(Some(standing)) => match standing {
                ReceiptStanding::Answer(found) => return Ok(found),
                ReceiptStanding::Stale(reason) => {
                    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                        TAG,
                        format!(
                            "the receipt for dataset {} is stale: {}",
                            request.dataset.file_name(),
                            reason.word()
                        )
                        .as_str(),
                    );
                    last = Some(LastObservation::Stale(reason));
                }
            },
            // A directory that appeared and holds no receipt yet is no longer absent, so the report stops saying it was.
            Ok(None) => last = None,
            Err(ReceiptsRefusal::DirectoryAbsent {
                path,
            }) => {
                last = Some(LastObservation::AbsentDirectory {
                    path,
                })
            }
            Err(refusal) => return Err(WaitRefusal::Receipts(refusal)),
        }
        let left: Duration = match remaining(started.elapsed(), deadline) {
            Some(left) => left,
            None => match read_the_requests_liveness(liveness) {
                LivenessRead::Alive {
                    ..
                } => MOUNT_REQUEST_POLL_INTERVAL,
                LivenessRead::NotAlive {
                    why,
                } => return Err(timeout_report(request, last, deadline, why)),
            },
        };
        tokio::time::sleep(MOUNT_REQUEST_POLL_INTERVAL.min(left)).await;
    }
}

/// What:
///  One read of one dataset's receipt,
///  on the blocking pool.
/// Why:
///   The read opens,
///  checks and reads a file,
///  and only a job of the blocking pool keeps that off the workers that poll tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = await runBlockingJob(() => folder.read(guid));
/// ```
async fn read_the_receipt(
    folder: &ReceiptsFolder,
    request: &MountRequest,
) -> Result<Result<Option<ReceiptStanding>, ReceiptsRefusal>, WaitRefusal> {
    #[cfg(test)]
    count_the_read();
    let holder: ReceiptsFolder = folder.clone();
    let expected = request.clone();
    let outcome = run_blocking_job(move || {
        return match holder.read(expected.dataset) {
            Ok(found) => match found {
                Some(receipt) => Ok(Some(standing_of(&expected, &receipt))),
                None => Ok(None),
            },
            Err(refusal) => Err(refusal),
        };
    })
    .await;
    return match outcome {
        Ok(answer) => Ok(answer),
        Err(refusal) => Err(WaitRefusal::Unread {
            refusal,
        }),
    };
}

/// What:
///  Tell the person once,
///  after a few seconds,
///  why the wait is still going.
/// Why:
///  A wait past the deadline with no word looks hung,
///  and the pool's open write round's seconds are what explains it.
fn tell_once_why(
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
            "the wait for the {} receipt goes on after {} s: {why}; it ends when the receipt is filed or the pool's round and root's pass are over",
            request.operation.word(),
            elapsed.as_secs()
        )
        .as_str(),
    );
}

/// What:
///  The deadline's report for `request`,
///  with what the wait last saw and why it ended.
fn timeout_report(
    request: &MountRequest,
    last: Option<LastObservation>,
    deadline: Duration,
    why_the_wait_ended: String,
) -> WaitRefusal {
    return WaitRefusal::TimedOut {
        request: Box::new(request.clone()),
        last,
        deadline_millis: deadline.as_millis(),
        why_the_wait_ended,
    };
}

/// The log tag of every decision this module takes.
const TAG: &str = "mountRequestWait";

/// What:
///  How long one wait may still sleep,
///  or nothing once the deadline passed.
/// Why:
///   The comparison is one place,
///  so the loop and the timeout agree on the boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = remaining(now, deadline); // null when expired
/// ```
fn remaining(
    now: Duration,
    deadline: Duration,
) -> Option<Duration> {
    if now >= deadline {
        return None;
    }
    return Some(deadline - now);
}

#[cfg(test)]
thread_local! {
    /// The reads this thread's waits have taken,
    /// for the control of the sleep between them.
    static READS_TAKEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What:
///  Count one read of the wait's loop,
///  in a control build only.
/// Why:
///   The sleep between reads is what keeps a waiting caller off the CPU for the whole deadline,
///  and a wait without it still answers every control:
///  counting the reads is the one thing a control can read that tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readsTaken += 1;
/// ```
#[cfg(test)]
fn count_the_read() {
    READS_TAKEN.with(|reads| return reads.set(reads.get() + 1));
}

/// What:
///  The reads this thread's waits have taken so far.
/// Why:
///  The control of the sleep takes the count before and after one wait of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(readsTaken()).toBeLessThanOrEqual(deadline / pollInterval + 2);
/// ```
#[cfg(test)]
pub(crate) fn reads_taken() -> u64 {
    return READS_TAKEN.with(|reads| return reads.get());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "mount_request_wait_tests.rs"]
mod tests;
