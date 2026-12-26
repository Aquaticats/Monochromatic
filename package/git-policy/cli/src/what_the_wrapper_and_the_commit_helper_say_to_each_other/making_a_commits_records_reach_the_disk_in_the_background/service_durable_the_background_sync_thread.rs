//! What:
//!  The background task that makes a landing's syncs after the landing has answered:
//!  the one channel every landing hands its batch to,
//!  the task that takes each batch as one job of the blocking pool,
//!  the thread scope that syncs a batch one handle per thread,
//!  and the wait a control makes until the queue is empty.
//! Why:
//!   A sync can wait on the disk,
//!  and nobody waits for these once a commit was answered,
//!  so they run as far from the commit's own thread as the runtime allows,
//!  and a sync that the system could not give a thread still runs where it was asked for.
//!  They live beside the deferral that hands them their batches,
//!  because that file is at the line bound the repository linter enforces (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceDurableTheBackgroundSyncThread.ts
//! export const drain = (): void => { sender().send({ barrier: channel() }); };
//! export const handToTheBackground = (batch: Pending[]): Pending[] | undefined => ...;
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::{
    Started,
    start_or_run_with,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::{
    ScopeBody,
    in_thread_scope,
};
use std::fs::File;
use std::sync::OnceLock;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc::{
    Sender,
    channel,
};
use std::thread::Scope;
use std::time::{
    Duration,
    Instant,
};
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// One sync waiting for its turn:
/// a handle on the file or directory,
/// and what it is for.
pub(crate) struct Pending {
    /// A handle on the same file or directory the record lives in;
    /// a flush through it flushes the file itself.
    pub(crate) handle: File,
    /// What the sync is for,
    /// as the controls and the log name it.
    pub(crate) what: &'static str,
}

/// What the background task is asked to do.
enum Job {
    /// Sync every handle of a landing,
    /// all at once.
    Batch(Vec<Pending>),
    /// Answer on the channel when every earlier job is done.
    Barrier(Sender<()>),
}

/// The sender of the one background task,
/// started by the first landing that publishes.
static BACKGROUND: OnceLock<UnboundedSender<Job>> = OnceLock::new();

/// The share of the soft limit of open files the queue of the background syncs may hold as descriptors.
/// Why one eighth:
///  Each queued record holds a duplicate of its file's descriptor (`flush_file`,
/// `defer_file`),
///  so a background task that falls behind holds a descriptor per record it has not synced yet,
///  and the limit of open files belongs to the system and is read from it at run time.
///  Seven eighths of the process's descriptors stay for everything else a landing needs at once
///  (pipes of a Git step,
/// the index lock's marker,
/// connections,
/// index copies).
///  A pool stalled for half a minute outlasts any such share,
///  so records beyond it are handed back and reach the disk with the operating system's write-back,
/// which is the rule already applied when no task takes a batch.
const QUEUE_SHARE_OF_SOFT_OPEN_FILES: u128 = 8;

/// The share of the soft limit of open files `soft` grants the queue.
pub(crate) fn queue_record_limit_from_soft(soft: u64) -> usize {
    return usize::try_from(u128::from(soft) / QUEUE_SHARE_OF_SOFT_OPEN_FILES)
        .unwrap_or(usize::MAX);
}

/// How many records the queue may hold:
/// its share of the soft limit of open files this process has,
/// read once.
/// Why once:
///  The limit is the system's,
/// fixed for the life of the process,
/// and the read is a system call.
fn queue_record_limit() -> usize {
    static LIMIT: OnceLock<usize> = OnceLock::new();
    return *LIMIT.get_or_init(ask_the_system_for_the_queue_record_limit);
}

/// The queue's share of the soft limit of open files the system answers now.
fn ask_the_system_for_the_queue_record_limit() -> usize {
    let mut held: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the one `rlimit` this function owns.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut held) };
    if read != 0 {
        // No limit could be read: the queue takes one batch at a time and the rest reaches the disk by write-back.
        return 0;
    }
    return queue_record_limit_from_soft(held.rlim_cur);
}

/// How many records the queue to the background task may hold open at once.
#[cfg(test)]
pub(crate) fn sync_queue_record_limit() -> usize {
    return queue_record_limit();
}

/// How many records the queue holds now,
/// including a batch the background task is syncing.
static QUEUED_RECORDS: AtomicUsize = AtomicUsize::new(0);

/// Whether the line about a full queue has been written for the present full state.
/// Why:
///  A full queue would otherwise write one line per landing while it stays full;
///  one line names the state and its bound,
/// and the flag clears when the queue drains.
static QUEUE_FULL_SAID: AtomicBool = AtomicBool::new(false);

/// How many syncs the background task has made,
/// for a control that waits for them.
pub static BACKGROUND_SYNCED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Sync every handle of a batch at once,
/// one thread each,
/// and log what failed:
/// nobody waits for this,
/// so a failure cannot fail a commit that was already answered,
/// and the next landing or restart handles the record as it would after a power cut.
pub(crate) fn sync_batch(batch: Vec<Pending>) {
    let figures: Vec<(&'static str, Duration)> = sync_all_at_once(batch.as_slice(), true);
    let mut total: Duration = Duration::ZERO;
    for (_what, took) in &figures {
        total += *took;
    }
    // One line per batch, so a landing whose records were flushed after its answer still says what that cost the device.
    log(format!(
        "the background sync of {} records of a landing took {} ms",
        figures.len(),
        total.as_millis()
    )
    .as_str());
}

/// What:
///  Syncs every handle of a batch at once,
/// one thread each,
/// and says once when a sync had to be made on the calling thread.
///  A background sync is counted for the controls that wait for them and words its failures as the background's.
/// Why:
///  The background task and the landing that must wait both sync a batch this way;
/// only the wording and the count differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(batch.map(async (pending) => { try { await pending.handle.sync(); } catch (e) { warn(e); } if (background) synced++; }));
/// ```
pub(crate) fn sync_all_at_once(
    batch: &[Pending],
    background: bool,
) -> Vec<(&'static str, Duration)> {
    return in_thread_scope(SyncAll {
        batch,
        background,
    });
}

/// The syncs of one batch,
/// started together inside one thread scope.
struct SyncAll<'batch> {
    /// The handles to sync,
    /// one thread each.
    batch: &'batch [Pending],
    /// Whether the batch is the background's,
    /// which counts each sync and words its failures as the background's.
    background: bool,
}

impl<'batch> ScopeBody<'batch> for SyncAll<'batch> {
    type Output = Vec<(&'static str, Duration)>;

    /// Start one sync per pending handle,
    /// then say once when any of them had to run here,
    /// and answer how long each took.
    fn run<'scope>(
        self,
        scope: &'scope Scope<'scope, 'batch>,
    ) -> Vec<(&'static str, Duration)> {
        let mut started: Vec<Started<'scope, (&'static str, Duration)>> = Vec::new();
        for pending in self.batch {
            started.push(start_or_run_with(
                scope,
                (pending, self.background),
                sync_one_pending,
            ));
        }
        say_once_if_inline(started.as_slice());
        let mut figures: Vec<(&'static str, Duration)> = Vec::new();
        for each in started {
            if let Ok(figure) = each.join() {
                figures.push(figure);
            }
        }
        return figures;
    }
}

/// Sync one handle,
/// log a failure,
/// count a background sync,
/// and answer what it was for and how long it took.
fn sync_one_pending((pending, background): (&Pending, bool)) -> (&'static str, Duration) {
    let began: Instant = Instant::now();
    if let Err(error) = pending.handle.sync_all() {
        if background {
            warn(
                format!(
                    "the background sync of the {} failed: {error}",
                    pending.what
                )
                .as_str(),
            );
        } else {
            warn(format!("the sync of the {} failed: {error}", pending.what).as_str());
        }
    }
    let took: Duration = began.elapsed();
    if background {
        BACKGROUND_SYNCED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    return (pending.what, took);
}

/// Logs once,
/// for a batch,
/// that a sync was made on the calling thread because the system could not start a thread for it.
fn say_once_if_inline<T>(started: &[Started<'_, T>]) {
    if started.iter().any(Started::ran_inline) {
        warn(
            "the system could not start a thread for a sync of the landing's records; it was made where it was asked for",
        );
    }
}

/// What:
///  The point the background task reaches before it makes a batch of a landing's syncs,
///  which a control holds to keep that queue from emptying;
///  inert unless a control asks for it,
///  and absent from the release executable.
/// Why:
///   A service on its way out must not wait for the syncs of the landings it answered,
///  and a control of that promise needs a batch that is still waiting when the service is asked to retire:
/// a sync takes the disk's time,
///  which a control cannot state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_A_BATCHES_SYNCS = 'before-a-batches-syncs';
/// ```
#[cfg(test)]
pub(crate) const BEFORE_A_BATCHES_SYNCS: &str = "before-a-batches-syncs";

/// The second hold point before a batch's syncs,
/// so two controls of one process each hold their own point
/// without arming the same one twice (`service_fault_hooks_test_support.rs`).
#[cfg(test)]
pub(crate) const BEFORE_A_BATCHES_SYNCS_FULL: &str = "before-a-batches-syncs-full";

/// The background task:
/// takes the jobs in order until the sender is gone,
/// each batch as one job of the blocking pool
/// (a sync can wait on the disk,
/// and the pool is where tokio keeps such calls off the workers that poll tasks).
async fn background(mut jobs: UnboundedReceiver<Job>) {
    while let Some(job) = jobs.recv().await {
        match job {
            Job::Batch(batch) => {
                let records: usize = batch.len();
                // A control holds the background task here for a while, as a slow disk would; the switch is compiled out of a release build.
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::stall(
                    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::BACKGROUND_SYNCS_HELD,
                );
                // A control holds this point, so a batch of the landings' syncs is a state the service's exit can meet;
                // the release executable reaches nothing here (`service_fault_hooks_test_support.rs`).
                #[cfg(test)]
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::await_on_any_thread(BEFORE_A_BATCHES_SYNCS)
                    .await;
                #[cfg(test)]
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::await_on_any_thread(BEFORE_A_BATCHES_SYNCS_FULL)
                    .await;
                let outcome = run_blocking_job(move || {
                    sync_batch(batch);
                })
                .await;
                let left: usize = QUEUED_RECORDS
                    .fetch_sub(records, Ordering::SeqCst)
                    .saturating_sub(records);
                if left == 0 {
                    QUEUE_FULL_SAID.store(false, Ordering::SeqCst);
                }
                if let Err(error) = outcome {
                    // Nobody waits for this: the records are as a power cut leaves them, which the next landing or restart handles.
                    warn(
                        format!(
                            "the background sync of a landing's records could not run: {error}"
                        )
                        .as_str(),
                    );
                }
            }
            Job::Barrier(done) => {
                let _answered = done.send(());
            }
        }
    }
    return;
}

/// The sender of the background task,
/// started when first asked for.
fn sender() -> &'static UnboundedSender<Job> {
    return BACKGROUND.get_or_init(start_background);
}

/// What:
///  Makes the channel to the background task and starts the task on the runtime;
/// when the runtime has no worker to run it,
/// nothing waits for the syncs and they reach the disk with the operating system's write-back.
/// Why:
///  `sender` runs it once,
/// the first time a sync is handed to the background.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startBackground(): Sender<Job> { const { sender, jobs } = channel(); const task = spawn(background(jobs)); if (!task) warn('inline'); return sender; }
/// ```
fn start_background() -> UnboundedSender<Job> {
    let (sender, jobs) = unbounded_channel::<Job>();
    // The receiver goes into the task; when no task starts it is dropped, and every send then fails, which leaves each flush to the
    //  operating system rather than making it on the thread that asked for it.
    if spawn_on_runtime(background(jobs)).is_none() {
        warn(
            "the runtime has no worker for the task that makes the landing's syncs; each flush is left to the operating system's write-back",
        );
    }
    return sender;
}

/// What:
///  Waits until every sync handed to the background task so far is done.
/// Why:
///   A control uses it to see the queue empty;
/// the service does not wait for it on a commit's path,
/// and not on its way out either:
/// a batch of a landing's syncs takes the disk's time,
///  the client that asked the service to retire waits `RETIREMENT_WAIT` for it to go,
///  and a queue that still holds a batch reaches the disk with the operating system's write-back
/// (`service_server.rs`,
/// `leave`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drain() { const answered = askTheBackgroundForABarrier(); if (answered) answered.recv(); }
/// ```
pub fn drain() {
    let (done, answered) = channel::<()>();
    if sender().send(Job::Barrier(done)).is_ok() {
        let _waited = answered.recv();
    }
}

/// What:
///  Whether a queue holding `held` records takes `records` more within `limit`:
///  an empty queue always takes a batch,
///  even one larger than the whole share.
/// Why:
///  A batch larger than the share is one landing's own records;
///  refusing it on an empty queue would leave every sync of that landing to write-back even when the disk is idle.
pub(crate) fn queue_takes_the_batch(
    held: usize,
    records: usize,
    limit: usize,
) -> bool {
    return held == 0 || held.saturating_add(records) <= limit;
}

/// What:
///  Hands one batch to the background task within `limit` records,
///  or answers it back when the queue cannot take it or no task takes it.
/// Why:
///  The limit is passed so a control can bound the queue at a stated small number
///  without changing the process's own open-file limit.
///  The receiver is dropped when no task started,
///  so a rejected send is the only sign that nothing will make the syncs.
///  A barrier is never sent through here,
///  so a rejected batch is the only thing the answer holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hand = (batch, limit) => {
///   if (!reserve(batch.length, limit)) return batch;
///   try { sender().send({ batch }); return undefined; } catch { release(batch.length); return batch; }
/// };
/// ```
pub(crate) fn hand_within_limit(
    batch: Vec<Pending>,
    limit: usize,
) -> Option<Vec<Pending>> {
    let records: usize = batch.len();
    // What: the room this batch needs is taken before the send, and given back when the task has synced it.
    // Why:  a queue that cannot keep up must hand the records back instead of holding a descriptor per record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!reserve(heldRecords, batch.length, limit)) return batch;
    // ```
    let mut held: usize = QUEUED_RECORDS.load(Ordering::SeqCst);
    loop {
        if !queue_takes_the_batch(held, records, limit) {
            if !QUEUE_FULL_SAID.swap(true, Ordering::SeqCst) {
                warn(
                    format!(
                        "the queue of the background syncs holds {held} records, its whole share of the open-file limit, so further records reach the disk with the operating system's own write-back until it drains"
                    )
                    .as_str(),
                );
            }
            return Some(batch);
        }
        match QUEUED_RECORDS.compare_exchange(
            held,
            held.saturating_add(records),
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            Ok(_) => break,
            Err(found) => held = found,
        }
    }
    return match sender().send(Job::Batch(batch)) {
        Ok(()) => None,
        Err(rejected) => {
            let _released = QUEUED_RECORDS.fetch_sub(records, Ordering::SeqCst);
            match rejected.0 {
                Job::Batch(returned) => Some(returned),
                Job::Barrier(_answered) => None,
            }
        }
    };
}

/// What:
///  Hands one batch to the background task within this process's share of its open-file limit,
///  or answers it back when the queue cannot take it.
/// Why:
///  Each queued record holds a duplicate of its file's descriptor (`flush_file`,
/// `defer_file`),
///  so a queue that cannot keep up would hold a descriptor per record and exhaust the open-file limit.
pub(crate) fn hand_to_the_background(batch: Vec<Pending>) -> Option<Vec<Pending>> {
    return hand_within_limit(batch, queue_record_limit());
}
