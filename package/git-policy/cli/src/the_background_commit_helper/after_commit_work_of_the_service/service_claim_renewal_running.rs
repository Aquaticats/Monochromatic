//! What:
//!  A running renewal of the claims one drain holds:
//! the task that renames them every third of the lease,
//! the way a control drives it,
//! and its stop.
//! Why:
//!  `service_claim_renewal.rs` holds what a renewal changes (the held claims and the renewer that renames them);
//! this file holds the task that runs it on the runtime,
//! which depends on that file and not the other way round.
//! The task waits on its channel and its timer with `.await`,
//! the renames run on the blocking pool,
//! and a renewal is stopped by a wait of the runtime,
//! bounded by `RENEWAL_STOP_CEILING`;
//! dropping one only tells its task to stop,
//!  because a synchronous wait on a task holds the worker the task needs to end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const renewal = ClaimRenewal.start(renewer, every); renewal.stop();
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::Renewer;
use std::sync::OnceLock;
use std::sync::mpsc::{
    SyncSender,
    sync_channel,
};
use std::time::Duration;
use tokio::sync::mpsc::{
    UnboundedReceiver,
    UnboundedSender,
    unbounded_channel,
};
use tokio::sync::oneshot::{
    Receiver,
    channel as oneshot_channel,
};
use tokio::time::Instant;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// How long dropping a renewal waits for its task to end:
/// the wrapper's worst case with the owner's margin
/// (`foundation/worst_delay_seen_on_this_host.rs`,
/// "3x worst case":
/// three times the longest delay of a check and a rename seen in any measurement,
/// and a renewal is one rename of a claim file).
/// A task still inside a rename after it is left behind;
/// the claim then expires by its lease,
/// and the rename it finishes later finds the claim moved on and changes nothing (a renewal renames only from the name it last
/// wrote).
/// Its own time is measured in `service_claim_renewal_tests.rs`.
pub const RENEWAL_STOP_CEILING: Duration =
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::worst_delay_seen_on_this_host::WORST_CASE_WITH_MARGIN;

/// What a controller tells the renewal task.
pub(crate) enum Control {
    /// Renew every claim held now at this reading,
    /// and say so on the channel when done,
    /// if one is given.
    Renew(ClaimTime, Option<SyncSender<()>>),
    /// Stop the task.
    Stop,
}

/// How the claims of one drain are kept fresh.
#[derive(Clone, Copy, Debug)]
pub enum Renewal<'a> {
    /// A thread of the drain renews every third of the lease by the real clock.
    Timed,
    /// Nothing renews until the driver is told to,
    /// with the reading it is given;
    /// a control uses this to be independent of how
    /// the host schedules threads,
    /// and to let any number of leases pass without waiting.
    Driven(&'a DrivenRenewal),
}

/// What:
///  The way a control renews the claims of a drain it started,
/// at the reading it chooses.
/// Why:
///   The renewal thread's timing is real time,
/// and a control of what a renewal protects cannot be told apart from a slow host by waiting.
/// A driven renewal does the same renaming at moments the control chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const driver = new DrivenRenewal(); drain(..., { driven: driver }); driver.renew(clockAfterTwoLeases);
/// ```
#[derive(Debug, Default)]
pub struct DrivenRenewal {
    /// The way to the renewal thread of the drain that registered,
    /// once it has.
    /// A driver serves one drain.
    ticks: OnceLock<UnboundedSender<Control>>,
}

/// Methods over a driver.
impl DrivenRenewal {
    /// Register the renewal thread of a drain;
    /// the first drain to register is the one the driver serves.
    fn attach(
        &self,
        control: UnboundedSender<Control>,
    ) {
        let _first: Result<(), UnboundedSender<Control>> = self.ticks.set(control);
    }

    /// Renew every claim the registered drain holds at the reading `now`,
    /// and return once that is done;
    /// false when no drain has registered or its thread is gone.
    pub fn renew(
        &self,
        now: &ClaimTime,
    ) -> bool {
        let Some(control) = self.ticks.get() else {
            return false;
        };
        let (done, finished) = sync_channel::<()>(1);
        return control
            .send(Control::Renew(now.clone(), Some(done)))
            .is_ok()
            && finished.recv().is_ok();
    }
}

/// How many times a running renewal has renewed its claims,
/// for the controls;
/// nothing in the release executable.
/// Why:
///   A control of "the claims this drain does not hold are left alone"
/// otherwise sleeps for a few intervals and cannot tell a renewal thread that left them alone
/// from one that never ran.
#[cfg(test)]
pub static RENEWALS_MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///  `TaskEndings` is the count of the endings of one renewal's task:
/// a counter the renewal makes for the task it starts,
/// and a share of that counter for the control that started the renewal.
///  Its siblings a reader might expect are one counter for the whole process,
/// which a task another control started moves under this control's read,
/// and the one-shot the stop waits on,
/// which the stop takes and a control that only counts cannot keep.
/// Why:
///  A control of "the task ended before the stop did" otherwise reads a count every renewal of the test process
/// counts on,
/// and `cargo test` runs a module's tests as threads of one process (issue 6526).
/// The count is made for this task alone,
/// so what a control reads is that task's own endings and nothing else.
///  Nothing here is in the release executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TaskEndings { #count = 0; counted(): void; count(): number }
/// ```
#[cfg(test)]
#[derive(Clone, Debug, Default)]
pub struct TaskEndings(
    /// The shared count:
    /// the task adds one as it ends,
    /// and the control that started the renewal reads it.
    std::sync::Arc<std::sync::atomic::AtomicUsize>,
);

/// Methods over the count of one renewal task's endings.
#[cfg(test)]
impl TaskEndings {
    /// What:
    ///  `counted` adds one ending to this count,
    ///  which the task of the renewal calls as it returns.
    /// Why:
    ///  The task is the only one that knows it ended,
    ///  and an ending is what the control of that renewal waits to see.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.#count += 1;
    /// ```
    fn counted(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    /// What:
    ///  `count` is how many times the task of this renewal has ended.
    /// Why:
    ///  A control compares the count before and after what it does,
    ///  so it needs the number the task wrote as one value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get count(): number { return this.#count; }
    /// ```
    pub fn count(&self) -> usize {
        return self.0.load(std::sync::atomic::Ordering::SeqCst);
    }
}

/// How many renewal tasks have begun,
/// for the controls;
/// nothing in the release executable.
/// Why:
///   A task is spawned when its renewal is started and picked up by the runtime's workers after that,
/// so a control that counts the threads a
///  renewal adds otherwise reads a process whose renewals have not begun yet and passes.
#[cfg(test)]
pub static TASKS_STARTED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///  A running renewal:
/// a thread that stamps every held claim again each interval until this value is dropped.
/// Why:
///   Dropping stops and joins the thread,
/// so a drain that returns or unwinds leaves no thread behind,
/// and a drain that ended
///  renews nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renewal = ClaimRenewal.start(renewer, every); renewal.stop();
/// ```
pub struct ClaimRenewal {
    /// The way to tell the task to stop.
    pub(crate) control: UnboundedSender<Control>,
    /// What the task sends when it has ended,
    /// taken by the face that waits for it;
    /// nothing when no task could be started.
    ended: Option<Receiver<()>>,
    /// How long a stop waits for the task to end.
    stop_ceiling: Duration,
    /// What the endings of this renewal's own task are counted on,
    /// which the control that started it reads;
    /// nothing in the release executable.
    #[cfg(test)]
    endings: TaskEndings,
}

/// Does what a controller asked of the renewal task;
/// the renewer after it,
/// or nothing when the task ends (a stop,
/// or a renewal that could not run).
/// The renaming is files of the work directory,
/// which can wait on storage,
/// so it runs on the blocking pool and the renewer goes there and back.
async fn obey(
    renewer: Renewer,
    control: Control,
) -> Option<Renewer> {
    return match control {
        Control::Renew(now, done) => {
            let renewed: Option<Renewer> = renew_off_the_workers(renewer, now).await;
            if let Some(finished) = done {
                let _told = finished.send(());
            }
            renewed
        }
        Control::Stop => None,
    };
}

/// Renews every claim the renewer holds at the reading `now` on the blocking pool;
/// nothing back when the pool could not run it,
/// which ends the renewal:
/// the claims then expire with their lease,
/// as for a service that died.
async fn renew_off_the_workers(
    mut renewer: Renewer,
    now: ClaimTime,
) -> Option<Renewer> {
    return match run_blocking_job(move || {
        renewer.renew(&now);
        return renewer;
    })
    .await
    {
        Ok(renewed) => {
            // A pass of the renewals has ended, which a control waits for instead of guessing at the host's speed.
            #[cfg(test)]
            RENEWALS_MADE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(renewed)
        }
        Err(error) => {
            service_error_line(
                format!("claims could not be renewed, so they expire with their lease: {error}")
                    .as_str(),
            );
            None
        }
    };
}

/// What:
///  The task of one renewal:
/// obeys what the controller sends,
/// and,
/// for a timed renewal,
/// renews by the real clock every `every`.
/// Why:
///  The task waits on the channel and on the timer with `.await`,
/// so a renewal holds no thread while it waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) { const request = await Promise.race([requests.next(), timer(every)]); if (request === STOP) return; renew(request ?? clockNow()); }
/// ```
async fn renew_until_stopped(
    mut renewer: Renewer,
    mut requests: UnboundedReceiver<Control>,
    every: Option<Duration>,
) {
    // The task says it began, which a control waits for before it reads what the renewal costs the process.
    #[cfg(test)]
    TASKS_STARTED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let mut due: Option<Instant> = every.map(due_after);
    loop {
        // What the task woke for: `Some(request)` when a controller asked (nothing when every controller is gone), `None` when the
        //  interval of a timed renewal passed.
        let woke_for: Option<Option<Control>> = match due {
            Some(at) => tokio::select! {
                request = requests.recv() => Some(request),
                () = tokio::time::sleep_until(at) => None,
            },
            None => Some(requests.recv().await),
        };
        let renewed: Option<Renewer> = match woke_for {
            // Every controller is gone: nothing asks for anything any more.
            Some(None) => return,
            Some(Some(request)) => obey(renewer, request).await,
            // A claim that was settled is no longer held; one that was taken over is found gone and marked.
            None => {
                let after: Option<Renewer> =
                    renew_off_the_workers(renewer, ClaimTime::read()).await;
                due = every.map(due_after);
                after
            }
        };
        let Some(kept) = renewed else { return };
        renewer = kept;
    }
}

/// The moment a renewal that began now is due again after `interval`.
fn due_after(interval: Duration) -> Instant {
    return Instant::now() + interval;
}

/// What:
///  Start the task of one renewal and give back the renewal that controls it,
///  stops it and waits for it.
/// Why:
///  The signal the stop waits on and the count of that same task's ending belong to one task,
/// so one call makes both and hands them back together,
/// and nothing a second renewal counts on is involved.
///  A renewal whose task could not start says nothing when it is stopped,
/// where the claims expire with their lease,
/// as for a service that died.
fn start_task(
    renewer: Renewer,
    requests: UnboundedReceiver<Control>,
    control: UnboundedSender<Control>,
    every: Option<Duration>,
) -> ClaimRenewal {
    let (ended_sender, ended) = oneshot_channel::<()>();
    // The count of this one task's endings, which the control that started the renewal reads.
    #[cfg(test)]
    let endings: TaskEndings = TaskEndings::default();
    // The same count, which the task adds to as it returns.
    #[cfg(test)]
    let counted: TaskEndings = endings.clone();
    let started = spawn_on_runtime(async move {
        renew_until_stopped(renewer, requests, every).await;
        // The task says it returned before it says so on the channel the drop waits on, so a control can read that it ended.
        #[cfg(test)]
        counted.counted();
        let _told = ended_sender.send(());
    });
    if started.is_none() {
        service_error_line("no worker to renew claims on, so they expire with their lease");
    }
    return ClaimRenewal {
        control,
        ended: if started.is_some() { Some(ended) } else { None },
        stop_ceiling: RENEWAL_STOP_CEILING,
        #[cfg(test)]
        endings,
    };
}

/// Methods over a renewal.
impl ClaimRenewal {
    /// Start renewing the claims the drain tells `renewer` of,
    /// every `every`,
    /// by the real clock.
    pub fn start(
        renewer: Renewer,
        every: Duration,
    ) -> ClaimRenewal {
        let (control, requests) = unbounded_channel::<Control>();
        return start_task(renewer, requests, control, Some(every));
    }

    /// Start the task of a driven renewal:
    /// it renews only when `driver` is told to,
    /// and registers with it.
    pub fn driven(
        renewer: Renewer,
        driver: &DrivenRenewal,
    ) -> ClaimRenewal {
        let (control, requests) = unbounded_channel::<Control>();
        driver.attach(control.clone());
        return start_task(renewer, requests, control, None);
    }

    /// `driven` with the wait of the stop set by the control,
    /// so a control shows the wait is bounded in a moment.
    #[cfg(test)]
    pub(crate) fn driven_with_stop_ceiling(
        renewer: Renewer,
        driver: &DrivenRenewal,
        stop_ceiling: Duration,
    ) -> ClaimRenewal {
        let mut renewal: ClaimRenewal = ClaimRenewal::driven(renewer, driver);
        renewal.stop_ceiling = stop_ceiling;
        return renewal;
    }

    /// What:
    ///  The count of the endings of this renewal's own task.
    /// Why:
    ///  A control proves the task ended without reading a count the rest of the test process moves:
    ///  this one is made for this task alone (issue 6526).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const endings = renewal.endings; // this renewal's task only
    /// ```
    #[cfg(test)]
    pub fn endings(&self) -> TaskEndings {
        return self.endings.clone();
    }

    /// What:
    ///  Stop the renewal and wait for its task,
    ///  for at most the stop ceiling,
    /// awaited by a caller that is itself a task of the runtime.
    /// Why:
    ///   A renewal in the middle of its renames finishes them first,
    /// as the thread it replaced was joined,
    ///  and a wait that does not end is never kept
    /// ("nothing should ever wait forever").
    /// The wait is the runtime's timer,
    /// so the worker that waits holds nothing while the task it waits for runs:
    /// a synchronous wait on a task from inside the runtime would hold the very worker the task needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await renewal.stopAwaiting();
    /// ```
    pub async fn stop_awaiting(mut self) {
        let _told = self.control.send(Control::Stop);
        let Some(ended) = self.ended.take() else {
            return;
        };
        match tokio::time::timeout(self.stop_ceiling, ended).await {
            // A task that panicked has nothing left to report (its sender is dropped, which ends this wait): the claims it held
            //  expire with the lease.
            Ok(_answered) => {}
            Err(_elapsed) => {
                warn(format!(
                    "the renewal of claims did not stop within {:?}; it is left behind and the claims expire with their lease",
                    self.stop_ceiling
                ).as_str());
            }
        }
    }

    /// Stop the renewal and wait for its task from a caller outside the runtime,
    /// entering the runtime once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// renewal.stopOnTheCallingThread();
    /// ```
    pub fn stop_on_the_calling_thread(self) {
        match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(self.stop_awaiting()) {
            Ok(()) => {}
            // A caller inside the runtime cannot enter it, and its wait would hold the worker the task needs to end: the task is
            //  told to stop and ends on its own, and a rename it finishes later finds the claim moved on and changes nothing. That
            //  caller is a job of the blocking pool today (`the_background_commit_helper/after_commit_work_of_the_service/service_round.rs`, `DrainEachDirectory::run`), and the round
            //  that awaits this stop is the landing round's own piece, so the line is the log's and not the journal's.
            Err(refusal) => crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "claimRenewal",
                format!("the renewal of claims was not waited for: {refusal}").as_str(),
            ),
        }
    }
}

/// Tells the task to stop when the renewal goes out of scope,
/// and waits for nothing.
/// Why:
///   A synchronous wait on a task holds the thread that waits,
/// and a drain that is a task would hold a worker the task it waits for needs to end;
/// so the ending is waited for by `stop_awaiting` or `stop_on_the_calling_thread`,
/// and a renewal nobody stopped leaves a task that reads its stop and ends on its own,
/// whose claims expire by their lease if it cannot.
impl Drop for ClaimRenewal {
    fn drop(&mut self) {
        let _told = self.control.send(Control::Stop);
    }
}
