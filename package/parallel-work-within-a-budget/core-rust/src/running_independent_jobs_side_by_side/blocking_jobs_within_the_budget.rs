//! What:
//!  The most blocking jobs this process runs at once:
//! one bound for the whole process,
//! sized from the budget for parallel work and the limits on threads,
//! taken by each job that goes to the blocking pool and given back when that job ends.
//! Why:
//!  The owner's ruling is a runtime "sized to budget" with "Build size + job limit" (`doc/planning/git-policy-cli-full-tokio.md`,
//! "The owner's answers at 2026-11-07",
//! choice 2):
//! tokio cannot resize a runtime's workers after `build()`,
//! so the size at the build is the size for the life of the process,
//! and what can still follow "as many threads as the computer can spare at
//!  that moment" is how much work runs at once.
//! One object of the process holds that bound,
//! shared by the rounds,
//! the parallel runner and the durable syncs,
//! so the work of one of them cannot take the places the others need.
//! A permit is owned by the job itself,
//! so it is given back when the job ends,
//! never when the task that waits for it stops waiting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Node's libuv pool has a size, not a permit per job; here the place is taken before the job and held by it:
//! const value = await runBlockingJobWithinTheBudget(() => copyTree(source, target)); // Ok(value) | Err(NoThreadToStart)
//! ```

use super::blocking_job::{
    BlockingJobError,
    run_blocking_job,
};
use super::how_many_jobs_may_run_together::HostResources;
use super::runtime_limits::RuntimeLimits;
use super::the_claim_a_job_takes_before_running_it::TheClaimOnAJobsWork;
use super::the_place_of_one_blocking_job::{
    APlaceGivenBackWhenItEnds,
    ThePlaceOfOneJob,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::{
    Arc,
    OnceLock,
};
use std::time::Duration;
use tokio::sync::Semaphore;

/// The places of the process,
/// made by the first call that needs one.
static BUDGET: OnceLock<TheBudget> = OnceLock::new();

/// The most places a process may hold itself to,
/// where the process asked for a cap before the budget was made;
/// `usize::MAX` for no cap.
static HELD_TO: AtomicUsize = AtomicUsize::new(usize::MAX);

/// How many blocking jobs may run at once,
/// and the places that bound them.
struct TheBudget {
    /// The places a job takes and gives back.
    places: Arc<Semaphore>,
    /// How many places there are,
    /// kept so that a caller can be told the bound without taking one.
    allowed: usize,
}

/// What:
///  The budget of this process:
/// as many places as the budget for parallel work and the limits on threads leave,
/// and no more than the cap the process asked for.
/// Why:
///  Made once,
/// so every part of the process draws on one bound (`doc/planning/git-policy-cli-full-tokio.md`,
/// "How the worker count is chosen":
/// "the semaphore is one object of the process (not one per round)").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const budget = makeTheBudget(); // { places: new Semaphore(n), allowed: n }
/// ```
fn budget() -> &'static TheBudget {
    return BUDGET.get_or_init(decide_the_budget);
}

/// The budget this process makes on its first need:
/// the places the budget for parallel work and the limits leave,
/// and no more than the cap the process asked
///  for.
fn decide_the_budget() -> TheBudget {
    let host: HostResources = HostResources::read();
    let limits: RuntimeLimits = RuntimeLimits::read();
    // What:     the places this process may hold: the workers this process gets (a control's room when it gave one),
    //           no more than the cap it asked for, and at least one.
    // Why:      the bound and the runtime's own width are one figure, taken from the one function that applies this
    //           process's room to the host and limits it read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowed = Math.max(1, Math.min(workersForThisProcess(host, limits), heldTo));
    // ```
    let allowed: usize = super::runtime_plan::workers_for_this_process(&host, &limits)
        .min(HELD_TO.load(Ordering::SeqCst))
        .max(1);
    return TheBudget {
        places: Arc::new(Semaphore::new(allowed)),
        allowed,
    };
}

/// What:
///  How many blocking jobs this process runs at once.
/// Why:
///  A control,
/// a log line and the shipped callers need the figure that is in force,
/// which is not the number of free places while jobs run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// print(`at most ${budgetedBlockingJobs()} blocking jobs at once`);
/// ```
pub fn budgeted_blocking_jobs() -> usize {
    return budget().allowed;
}

/// What:
///  How many of the process's places a round's own long work may take:
/// every place but one,
/// and at least one.
/// Why:
///   A round of the after-commit work removes trash entries side by side,
/// and each removal is a job of the blocking pool,
/// so a round that takes every place holds the steps that answer a client behind it:
/// the check of which instance a commit belongs to,
/// a withdrawal's decision,
/// and the note of a beat all run there,
/// and the measurement of 2026-11-10 shows what that cost (`clients_keep_a_place_of_the_pool`,
/// `doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// The one place kept back is small (a read of one directory's name or of a few journal files)
/// and never idle while a client waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const places = Math.max(1, budgetedBlockingJobs() - 1);
/// ```
pub fn places_a_round_may_take() -> usize {
    return budget().allowed.saturating_sub(1).max(1);
}

/// What:
///  Holds every blocking job of this process to at most `cap` at once.
/// Why:
///  A process that runs many of its kind at once bounds its own parallel work the way it bounds its runtime
/// (`service/service_main.rs`,
/// `SERVICE_WORKER_CAP`),
/// and a control needs a bound small enough to see.
/// A budget that is already made is not resized,
/// so a call after the first job changes nothing,
/// and a control that means its cap needs a process whose bound is not yet made.
///  The bound belongs to the whole process,
/// so a control sets it in a child of its own
/// (`testing/process_wide_state_child_test_support.rs`),
/// and this refuses in any other process (issue 6477).
///  The one shipped caller sets the service's own cap,
/// and the refusal is a test build's alone,
/// so the release pays nothing for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdBlockingJobsTo(2) // in a child of the control's own, the only process that may
/// ```
pub fn hold_blocking_jobs_to(cap: usize) {
    // What: the refusal, in a build of this crate's own tests: the bound is made once for the process, so a hold taken
    //  beside other tests decides what every one of them gets.
    // Why: a control that forgot its child fails at its own first line, every time it runs, instead of changing the
    //  rest of the run and failing in another control's wait (issue 6477).
    // Why `cfg(test)` alone, and not the switch: the service program sets this bound at its start, which is release
    //  code (`service/service_main.rs`), and a build of that program for its own tests carries the switch.
    //  A control of another crate that sets the bound calls `hold_the_blocking_jobs_to`, which refuses first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseOutsideTheChild('the bound on blocking jobs');
    // ```
    #[cfg(test)]
    super::process_wide_state_child_test_support::refuse_outside_the_child(
        "the bound on blocking jobs",
    );
    HELD_TO.store(cap, Ordering::SeqCst);
}

/// What:
///  Runs `job` on the blocking pool while one of the process's places is held.
/// Why:
///  The bound of the owner's "job limit" is this call:
/// a job that cannot take a place waits for one,
/// and a job that ends gives its place back.
/// The place is taken before the pool is asked for a thread,
/// so a burst of work queues here and never starts threads the budget did not count.
/// The place is held by this frame and not moved into the job,
/// and that is measured,
/// not a preference:
/// when the system refuses a thread,
/// `spawn_blocking` panics after it has queued the job,
/// and the queued job keeps everything it captured for the
///  life of the process (`tokio-1.54.1/src/runtime/blocking/pool.rs`,
/// `spawn_task`:
/// the task is pushed before the thread is asked for,
/// and `Err(NoThreads)` leaves it queued with no thread to run it).
/// A place that travelled inside the job would therefore be lost for good,
/// and a later job would wait for it with nothing to end that wait
/// ("nothing should ever wait forever").
/// The cost of holding it here is that a caller
///  who stops waiting gives its place back while the job it started may still run;
/// no caller of the shipped code stops waiting for one of these jobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const place = await budget.places.acquire(); try { return await runBlockingJob(job); } finally { place.release(); }
/// ```
pub async fn run_blocking_job_within_the_budget<T, J>(job: J) -> Result<T, BlockingJobError>
where
    T: Send + 'static,
    J: FnOnce() -> T + Send + 'static,
{
    if is_slow_work() {
        return run_a_slow_job_within_the_budget(job).await;
    }
    return run_a_job_on_a_place_of_the_bound(job).await;
}

/// A job of the ordinary bound with its place taken,
/// counting its wait for that place for a control.
async fn run_a_job_on_a_place_of_the_bound<T, J>(job: J) -> Result<T, BlockingJobError>
where
    T: Send + 'static,
    J: FnOnce() -> T + Send + 'static,
{
    // A control can wait on this ask instead of on a clock, so work that bypasses the bound cannot pass it.
    #[cfg(any(test, feature = "test-only-switches"))]
    let _asking: jobs_waiting_for_a_place::AJobWaits =
        jobs_waiting_for_a_place::note_that_a_job_waits();
    let place: tokio::sync::OwnedSemaphorePermit =
        match Arc::clone(&budget().places).acquire_owned().await {
            Ok(taken) => taken,
            // The semaphore lives as long as the process, so a closed one is a defect rather than a state: nothing is run.
            Err(_closed) => return Err(BlockingJobError::Cancelled),
        };
    // The place is this job's, so it is no longer one of the jobs waiting for one.
    #[cfg(any(test, feature = "test-only-switches"))]
    drop(_asking);
    return run_a_job_holding_the_places(vec![place], job).await;
}

/// What:
///  `run_blocking_job_within_the_budget`'s work,
/// once its place of the bound is taken.
/// Why:
///   A caller that may not wait without an end takes the place under a ceiling of its own
/// (`run_a_job_once_awaited_no_longer_than`),
/// and the rest of the job is the same for both:
///  the claim,
/// the pool's thread and the place that goes back when the work ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = await runTheJobHoldingThePlace(place, job);
/// ```
async fn run_a_job_holding_the_places<T, J>(
    places: Vec<tokio::sync::OwnedSemaphorePermit>,
    job: J,
) -> Result<T, BlockingJobError>
where
    T: Send + 'static,
    J: FnOnce() -> T + Send + 'static,
{
    // The places and the claim travel together: a job the pool queued can run after this frame stops waiting, and then
    //  it must still hold its places, while a job this frame gives up on must do nothing at all.
    let claimed: Arc<TheClaimOnAJobsWork> = TheClaimOnAJobsWork::new();
    let held: Arc<ThePlaceOfOneJob> = ThePlaceOfOneJob::holding_all(places);
    // A caller that stops waiting drops this, and the job the pool still holds queued must then do nothing.
    let mut call: TheCallOnAJob = TheCallOnAJob {
        claimed: Arc::clone(&claimed),
        held: Arc::clone(&held),
        settled: false,
    };
    let (jobs_claim, jobs_place) = (Arc::clone(&claimed), Arc::clone(&held));
    let outcome = run_blocking_job(move || {
        // The claim comes first, before anything of the job's own work.
        if !jobs_claim.the_job_takes_it() {
            return None;
        }
        let _place: APlaceGivenBackWhenItEnds = APlaceGivenBackWhenItEnds::covering(jobs_place);
        return Some(job());
    })
    .await;
    return match outcome {
        Ok(Some(value)) => {
            // The job ran and gave its place back as its work ended.
            call.settled = true;
            Ok(value)
        }
        // The job found the claim taken, which only this frame's reporter does, and only after this call returned.
        Ok(None) => panic!(
            "a blocking job found its own work given up on while the caller still waited for it"
        ),
        Err(failed) => {
            // The place goes back here only when the job will never run: a job that took the claim holds it until its
            //  work ends, so the process's bound keeps covering every running job.
            let answered: BlockingJobError = a_refused_thread_start(failed, &claimed, &held);
            call.settled = true;
            Err(answered)
        }
    };
}

tokio::task_local! {
    // Whether this task is slow work, so every blocking job it asks for takes a slow place.
    static SLOW_WORK: ();
}

/// What:
///  Runs `future` as slow work:
///  every blocking job it asks for takes a place slow work may take.
/// Why:
///   The lane's storage looks and its handlers ask through the same blocking pool,
///   so one place kept free of them must hold for every job the lane starts and not only the ones that name the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await slowWork.run(() => future);
/// ```
pub async fn run_as_slow_work<F: std::future::Future>(future: F) -> F::Output {
    return SLOW_WORK.scope((), future).await;
}

/// Whether the current task is slow work.
fn is_slow_work() -> bool {
    return SLOW_WORK.try_with(|_| ()).is_ok();
}

/// The places slow work may take of the process's bound,
/// made by the first slow job that needs one.
static SLOW_PLACES: OnceLock<Arc<Semaphore>> = OnceLock::new();

/// How many of the process's places stay free of slow work:
/// 1.
/// Why:
///  A job queues in the process's bound in the order it asked,
/// so a queue of slow jobs stands between the work a person waits for and the place it needs:
/// measured `2026-11-11T23:05:00-05:00` on this host,
/// with the service's own four places,
/// a push written behind four worktrees' trashes of 500 entries each started 4.3 s after it was asked for and took
/// another 4.3 s,
/// while the same push with no slow work beside it lands in about 0.1 s
/// (`landing/service_work_items_side_by_side_tests.rs`,
/// the measurement for the record).
/// The pushes of a repository are never claimed by the slow lane,
/// so what held them was the pool and not the work:
/// one place kept free of slow work is what makes the lane's own promise true
/// (`landing/service_work_slow_lane.rs`).
/// One is the owner's rule about waits,
/// "nothing should ever wait forever or indefinitely",
/// read as the smallest number that finishes the round's own steps while slow work runs;
/// the coordinator's pick under the owner's delegation,
/// open to the owner's veto.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_WORK_RESERVE = 1;
/// ```
pub const SLOW_WORK_RESERVE: usize = 1;

/// What:
///  The places slow work may take at once:
/// the process's places less `SLOW_WORK_RESERVE`,
/// and at least one.
/// Why:
///   Slow work is the work nobody waits for,
/// so it takes what the work a person waits for does not need.
/// A process held to one place offers slow work that one place,
/// because a lane of no places would never finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slowPlaces = () => slowPlacesOf(budget()); // a semaphore of allowed - 1
/// ```
fn slow_places() -> &'static Arc<Semaphore> {
    return SLOW_PLACES.get_or_init(the_places_slow_work_may_take);
}

/// The places slow work may take,
/// made by the first slow job that asks for one.
fn the_places_slow_work_may_take() -> Arc<Semaphore> {
    return Arc::new(Semaphore::new(
        budget().allowed.saturating_sub(SLOW_WORK_RESERVE).max(1),
    ));
}

/// What:
///  Runs `job` on the blocking pool while one of the places for slow work is held,
/// so the places the work a person waits for needs stay free of it.
/// Why:
///   A step nobody waits for may take minutes,
/// and every place it holds is a place a push or a landing waits for:
/// this is where the lane's work asks,
/// and the reserve is what keeps its queue out of the round's way.
/// The place for slow work is this frame's and is given back when this call returns;
/// a job the pool queued and this frame stopped waiting for therefore runs with no place for slow work,
/// which is one slow job more than the lane offers and never more blocking work than the process allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slow = await slowPlaces.acquire(); try { return await runBlockingJobWithinTheBudget(job); } finally { slow.release(); }
/// ```
pub async fn run_a_slow_job_within_the_budget<T, J>(job: J) -> Result<T, BlockingJobError>
where
    T: Send + 'static,
    J: FnOnce() -> T + Send + 'static,
{
    let slow: tokio::sync::OwnedSemaphorePermit = match take_a_slow_place().await {
        Ok(taken) => taken,
        Err(refused) => return Err(refused),
    };
    let answer: Result<T, BlockingJobError> = run_a_job_on_a_place_of_the_bound(job).await;
    drop(slow);
    return answer;
}

/// One place slow work may take,
/// or the error a closed semaphore answers.
async fn take_a_slow_place() -> Result<tokio::sync::OwnedSemaphorePermit, BlockingJobError> {
    return match Arc::clone(slow_places()).acquire_owned().await {
        Ok(taken) => Ok(taken),
        // The semaphore lives as long as the process, so a closed one is a defect rather than a state: nothing is run.
        Err(_closed) => Err(BlockingJobError::Cancelled),
    };
}

/// What:
///  Run `work(state)` as a job of the blocking pool with a place for slow work held,
/// or run it in turn here where the system refused a thread.
/// Why:
///   The slow kinds' steps are the same two cases `run_a_job_or_in_turn` covers,
/// and the reserve is what the places of both take.
/// The work in turn is this frame's,
/// so the place for slow work stays held for as long as it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await runASlowJobWithinTheBudget(() => work(state)); } catch (refused) { if (!refused.noThreadToStart) raise(refused); return work(state); }
/// ```
pub async fn run_a_slow_job_or_in_turn<S: Clone + Send + 'static, T: Send + 'static>(
    state: S,
    work: fn(S) -> T,
) -> Result<T, BlockingJobError> {
    let slow: tokio::sync::OwnedSemaphorePermit = match take_a_slow_place().await {
        Ok(taken) => taken,
        Err(refused) => return Err(refused),
    };
    // The place for slow work is held on this frame, so the work done in turn below it is covered too.
    let answer: Result<T, BlockingJobError> =
        run_a_job_or_in_turn_on_a_place_of_the_bound(state, work).await;
    drop(slow);
    return answer;
}

/// What:
///  Run `work(state)` as a job of the blocking pool,
/// or run it in turn here where the system refused a thread,
/// with a place of the process's bound held for as long as that work runs.
/// Why:
///   The owner's rule is that a thread is only a way to do the work sooner
/// (`scoped_start.rs`),
/// so the work is done on this task where no thread can start and the command loses nothing.
/// Only a refusal falls back:
/// `NoThreadToStart` is the one answer
///  that promises the step will not run and changed nothing
/// (`a_refused_thread_start`),
/// while a busy pool queues the job and the wait for it is the caller's.
/// The work is the same blocking work the job would have done,
/// so it takes a place again before it starts:
/// the job gave its place back before this call learned it would never run,
/// and a fallback without a place would let a second job take the free one and run beside it,
/// so the process would run more blocking work at once than its bound allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await runBlockingJobWithinTheBudget(() => work(state)); } catch (refused) { if (!refused.noThreadToStart) raise(refused); const place = await budget.places.acquire(); try { return work(state); } finally { place.release(); } }
/// ```
pub async fn run_a_job_or_in_turn<S: Clone + Send + 'static, T: Send + 'static>(
    state: S,
    work: fn(S) -> T,
) -> Result<T, BlockingJobError> {
    if is_slow_work() {
        return run_a_slow_job_or_in_turn(state, work).await;
    }
    return run_a_job_or_in_turn_on_a_place_of_the_bound(state, work).await;
}

/// `run_a_job_or_in_turn` once its slow place,
/// when there is one,
/// is held.
async fn run_a_job_or_in_turn_on_a_place_of_the_bound<
    S: Clone + Send + 'static,
    T: Send + 'static,
>(
    state: S,
    work: fn(S) -> T,
) -> Result<T, BlockingJobError> {
    let theirs: S = state.clone();
    let outcome: Result<T, BlockingJobError> = run_a_job_on_a_place_of_the_bound(move || {
        return work(theirs);
    })
    .await;
    return match outcome {
        Ok(value) => Ok(value),
        // The job will not run and changed nothing, so the same work runs here, and its place is held until it ends.
        Err(BlockingJobError::NoThreadToStart) => {
            match Arc::clone(&budget().places).acquire_owned().await {
                // The place is this frame's and it is dropped after the work, never before it.
                Ok(_place) => Ok(work(state)),
                // The semaphore lives as long as the process, so a closed one is a defect: nothing is run.
                Err(_closed) => Err(BlockingJobError::Cancelled),
            }
        }
        Err(another) => Err(another),
    };
}

/// What:
///  The error a refused start is,
///  from what the claim on the job's work decided.
/// Why:
///  This is the only place that knows which of two things happened,
/// because it takes the claim:
///  a reporter's claim proves the queued closure will do nothing,
/// and a claim the job took first proves the job started on another thread
/// (`tokio-1.54.1/src/runtime/blocking/pool.rs`,
/// `spawn_task`,
///  which queues the job before it asks for a thread).
/// A message that says the step had not started is false in the second case,
///  and for a conversion the worktree may already have been changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = aRefusedThreadStart(failed, claim, place); // NeverRuns | StartedAnyway
/// ```
fn a_refused_thread_start(
    failed: BlockingJobError,
    claimed: &TheClaimOnAJobsWork,
    held: &ThePlaceOfOneJob,
) -> BlockingJobError {
    if claimed.the_reporter_takes_it() {
        held.give_it_back();
        return match failed {
            // The runner's own refusal promises nothing about the closure the pool queued; the claim this call has just
            //  taken is what makes this answer sure.
            BlockingJobError::MayStillRunAfterItsThreadWasRefused => {
                BlockingJobError::NoThreadToStart
            }
            other => other,
        };
    }
    // The job took the claim, so it runs or has run, and this answer says only what is known.
    return match failed {
        BlockingJobError::NoThreadToStart
        | BlockingJobError::MayStillRunAfterItsThreadWasRefused => {
            BlockingJobError::StartedAfterItsThreadWasRefused
        }
        other => other,
    };
}

/// What:
///  What a job of the pool answered,
///  when the caller may not wait for it without an end:
/// the value it gave,
/// nothing at all,
/// or nothing this caller can read.
/// Why:
///   A step whose answer is a value of the caller's own state can be asked again when nothing ran,
/// and must be treated as possibly done when the job started on another thread or outlasted its ceiling;
/// a caller that took `StartedAfterItsThreadWasRefused` for "nothing ran" left a promised retry with no wake
/// (finding 1 of the review of `b3d00b3be4`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerOfAJob<T> = { ran: T } | 'notRun' | 'noAnswer';
/// ```
pub enum TheAnswerOfAJobAwaited<T> {
    /// The job ran and gave this.
    Ran(T),
    /// The system gave no thread,
    /// so the job will do nothing and nothing changed.
    NotRun,
    /// The job started on another thread and its value cannot be read here,
    /// or it outlasted its ceiling:
    ///  it may have done its work.
    NoAnswer,
}

/// What:
///  Run `work(state)` as a job of the blocking pool,
/// with a place of the process's bound held while it runs,
/// and await it no longer than `ceiling`.
/// Why:
///   A caller that polls the runtime may not run a step that can wait on storage itself:
/// a filesystem that stopped answering would hold a worker the runtime needs,
/// and a timer around work on that worker cannot end it.
/// The ceiling bounds the caller's wait,
/// not the job:
/// a job that outlasts it is left behind with its place held until its work ends,
/// as `blocking_jobs_within_the_budget.rs` holds every place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runAJobAwaitedNoLongerThan(ceiling, state, work);
/// ```
pub async fn run_a_job_awaited_no_longer_than<S: Send + 'static, T: Send + 'static>(
    ceiling: Duration,
    state: S,
    work: fn(S) -> T,
) -> TheAnswerOfAJobAwaited<T> {
    #[cfg(any(test, feature = "test-only-switches"))]
    if let Some(answering) = a_controls_answer::the_answer_a_control_states() {
        // The work runs, as it does on the pool, so a control sees the step's own changes; only the answer is the control's.
        let _ran: T = work(state);
        return match answering {
            a_controls_answer::AStatesAnswer::NotRun => TheAnswerOfAJobAwaited::NotRun,
            a_controls_answer::AStatesAnswer::NoAnswer => TheAnswerOfAJobAwaited::NoAnswer,
        };
    }
    return run_a_job_once_awaited_no_longer_than(ceiling, move || {
        return work(state);
    })
    .await;
}

/// What:
///  Run `job` as a job of the blocking pool,
/// with a place of the process's bound held while it runs,
/// awaiting the place no longer than `ceiling` and then the job no longer than another `ceiling`.
/// Why:
///   A place is held by the job that took it until that job ends,
/// so a job whose read outlasted its own ceiling leaves the place held with no end in sight
/// (`blocking_jobs_within_the_budget.rs`).
/// A caller that waited for a place without one would then wait for a place nothing gives back,
/// which is the unbounded wait the owner forbids:
///  a service that never leaves its round runs no later push,
/// no upkeep round and never exits idle
/// (finding 4 of the review of `5686c7bb29`).
/// The two waits are told apart because they mean different things:
/// no place within the ceiling proves the job never started and changed nothing,
/// while a job that outlasted its own ceiling may have done its work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runAJobOnceAwaitedNoLongerThan(ceiling, job);
/// ```
pub async fn run_a_job_once_awaited_no_longer_than<
    T: Send + 'static,
    J: FnOnce() -> T + Send + 'static,
>(
    ceiling: Duration,
    job: J,
) -> TheAnswerOfAJobAwaited<T> {
    let slow: Option<tokio::sync::OwnedSemaphorePermit> = if is_slow_work() {
        match tokio::time::timeout(ceiling, Arc::clone(slow_places()).acquire_owned()).await {
            Ok(Ok(taken)) => Some(taken),
            // No slow place came within the ceiling, so the job never started and changed nothing.
            Ok(Err(_)) | Err(_) => return TheAnswerOfAJobAwaited::NotRun,
        }
    } else {
        None
    };
    // A control can wait on this ask instead of on a clock, so work that bypasses the bound cannot pass it.
    #[cfg(any(test, feature = "test-only-switches"))]
    let _asking: jobs_waiting_for_a_place::AJobWaits =
        jobs_waiting_for_a_place::note_that_a_job_waits();
    let place: tokio::sync::OwnedSemaphorePermit =
        match tokio::time::timeout(ceiling, Arc::clone(&budget().places).acquire_owned()).await {
            Ok(Ok(taken)) => taken,
            // No place came within the ceiling, so the job never started and nothing it would have changed was changed.
            Ok(Err(_)) | Err(_) => return TheAnswerOfAJobAwaited::NotRun,
        };
    #[cfg(any(test, feature = "test-only-switches"))]
    drop(_asking);
    let mut places: Vec<tokio::sync::OwnedSemaphorePermit> = Vec::with_capacity(2);
    if let Some(slow_place) = slow {
        places.push(slow_place);
    }
    places.push(place);
    return match tokio::time::timeout(ceiling, run_a_job_holding_the_places(places, job)).await {
        Ok(Ok(value)) => TheAnswerOfAJobAwaited::Ran(value),
        // Only a refusal that promised the job will not run leaves the state as it was.
        Ok(Err(BlockingJobError::NoThreadToStart)) => TheAnswerOfAJobAwaited::NotRun,
        Ok(Err(_started_anyway)) => TheAnswerOfAJobAwaited::NoAnswer,
        Err(_outlasted_its_ceiling) => TheAnswerOfAJobAwaited::NoAnswer,
    };
}

/// What:
///  The claim and the place of one job,
///  until the call that made them settles them.
/// Why:
///  A caller that stops waiting drops this value,
/// and the pool may still hold the job's closure queued
/// (`tokio-1.54.1/src/runtime/blocking/pool.rs`,
/// `spawn_task`),
///  so the claim is taken here to make that closure do nothing;
/// the place goes back only then,
///  because a job that took the claim first holds it until its work ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // on drop, before the call settled: if (claim.theReporterTakesIt()) place.giveItBack();
/// ```
struct TheCallOnAJob {
    /// The claim on the job's work.
    claimed: Arc<TheClaimOnAJobsWork>,
    /// The place the job holds.
    held: Arc<ThePlaceOfOneJob>,
    /// Whether this call has already decided who gives the place back.
    settled: bool,
}

impl Drop for TheCallOnAJob {
    fn drop(&mut self) {
        if self.settled {
            return;
        }
        // The caller stopped waiting: a job the pool has not started must do nothing, and its place goes back here
        //  unless that job took the claim, in which case it gives the place back when its work ends.
        if self.claimed.the_reporter_takes_it() {
            self.held.give_it_back();
        }
    }
}

/// How many jobs wait for a place right now,
/// and a way to wait until one does.
///
/// `pub` for the reason `a_controls_answer` gives:
/// the program's own test modules wait on it.
#[cfg(any(test, feature = "test-only-switches"))]
#[path = "jobs_waiting_for_a_place.rs"]
pub mod jobs_waiting_for_a_place;

/// The answer a control states for the jobs its own thread asks for stays out of the release executable.
///
/// `pub` because the program's own test modules state an answer,
/// and `test-only-switches` is what a release build leaves out (see `mod.rs`).
#[cfg(any(test, feature = "test-only-switches"))]
#[path = "the_answer_a_control_states.rs"]
pub mod a_controls_answer;

/// Blocking-budget controls stay out of the release executable.
#[cfg(test)]
#[path = "blocking_jobs_within_the_budget_tests.rs"]
mod tests;
