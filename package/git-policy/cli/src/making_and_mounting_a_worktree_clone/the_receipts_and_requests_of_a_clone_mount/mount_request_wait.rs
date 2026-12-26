//! What:
//!  The wrapper's bounded wait for the receipt that answers one request:
//!  its provisional deadline,
//!  the poll loop,
//!  and the blocking-pool read of the receipt file.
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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::ReceiptsRefusal;
use super::the_request_a_clone_receipt_answers::{
    MountRequest,
    ReceiptStanding,
    StaleReason,
    standing_of,
};
use super::unanswered_requests_during_a_wait::RecordedWait;
use super::the_words_of_a_receipt_wait::{
    TAG,
    tell_once_why,
    timeout_report,
};
pub(crate) use super::whether_the_pool_or_the_root_half_still_works::{
    A_FEW_SECONDS,
    A_ROUND_IS_LONG,
    LivenessRead,
    POOL_KSTAT_ROOT,
    PROC_ROOT,
    ROOT_HALF_PROGRAM,
    TheRequestsLiveness,
    read_the_requests_liveness,
};
use std::time::Duration;

pub(crate) use super::the_words_of_a_receipt_wait::{
    LastObservation,
    MOUNT_EVENT_JOURNAL,
    NEXT_RETRY_AFTER_A_DEADLINE,
    WaitRefusal,
};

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
///  How long one poll waits between reads of the receipts directory.
/// Why:
///   The handler files a receipt once,
///  so the wait has nothing to gain from a tight loop,
///  and a fixed small interval keeps the account's CPU use bounded without a synthetic-load test.
pub const MOUNT_REQUEST_POLL_INTERVAL: Duration = Duration::from_millis(50);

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
