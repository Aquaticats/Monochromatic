//! Runs independent jobs side by side, no more than a set number at once, and keeps one job's failure from ending the others.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_panic_that_ends_one_item.rs`:
//!   one item's work awaited with a panic in it kept as that item's answer,
//!   so one item's failure ends that item and not the task that ran the wave.
//! - `call_catching_panics.rs`:
//!   a call turned into a value when it panics,
//!   for the places that guard a function and its state,
//!   and the count of calls whose panic their caller reports itself.
//! - `blocking_job.rs`:
//!   a blocking call on tokio's blocking pool,
//!   with "no thread to start" as an error value instead of a panic.
//! - `call_catching_panics_awaiting.rs`:
//!   a future awaited with the panic of any one of its polls as an error value,
//!   for the places that guard work that awaits.
//! - `collected_elements_looked_at.rs`:
//!   the collected elements a pass over unbounded input has looked at,
//!   counted for the controls of the passes that must stay linear.
//! - `line_sink.rs`:
//!   where one line of progress goes,
//!   as a trait a struct can implement.
//! - `how_many_jobs_may_run_together.rs`:
//!   how many workers independent items may use together,
//!   from the CPUs allowed,
//!   the memory free and a measured ceiling.
//! - `runtime_limits.rs`:
//!   what is left of the limits a process that starts threads lives under:
//!   address space,
//!   `RLIMIT_NPROC` and `pids.max`.
//! - `runtime_plan.rs`:
//!   how many workers and blocking threads a runtime gets from the budget and the limits.
//! - `starting_a_job_on_a_helper_thread.rs`:
//!   a scoped thread,
//!   or the work done in turn where the system cannot start one.
//! - `side_by_side_on_the_current_task.rs`:
//!   futures the caller lends,
//!   run beside each other on the task that awaits them,
//!   for the items a drain knows only when it runs and whose work is awaited rather than run as a job.
//! - `side_by_side_threads.rs`:
//!   jobs on scoped threads beside each other or beside the calling thread,
//!   each a function and the state it reads.
//! - `running_jobs_side_by_side.rs`:
//!   independent items on a bounded number of threads,
//!   reported in input order with no lock.
//! - `what_a_built_runtime_is.rs`:
//!   the runtime a build made,
//!   how its build came out,
//!   the time that build took,
//!   and why a future could not be run on it.
//! - `the_build_of_the_process_runtime.rs`:
//!   the process's multi-thread runtime built on a helper thread under a deadline,
//!   and the runtime a build that missed that deadline keeps.
//! - `lazy_runtime.rs`:
//!   the process's one tokio runtime:
//!   built on the first need,
//!   sized from the budget and the limits,
//!   bounded by a deadline.
//! - `runtime_probe.rs`:
//!   the test-only entry that builds the runtime and runs a blocking job,
//!   for the controls that start the executable under limits.
//! - `the_claim_a_job_takes_before_running_it.rs`:
//!   a claim that decides,
//!   once,
//!   whether the work of a job runs or its reporter may say it never did.
//! - `the_place_of_one_blocking_job.rs`:
//!   the place one blocking job holds of the process's bound,
//!   shared between the frame that waits for it and the job itself.
//! - `blocking_jobs_within_the_budget.rs`:
//!   the most blocking jobs this process runs at once,
//!   one bound for the whole process,
//!   taken by each job and given back when it ends.
//! - `what_a_failed_run_says_to_a_person.rs`:
//!   why a run of independent items on the runtime did not finish every item,
//!   in the words a person reads for each reason.
//! - `parallel_runner_on_the_runtime.rs`:
//!   independent items as blocking jobs of the process's runtime,
//!   under the process's bound on blocking jobs,
//!   reported in the same input order.
//! - `parallel_runner_on_the_runtime_awaiting.rs`:
//!   independent items as tasks of the process's runtime,
//!   for work that awaits a Git child rather than blocking on it,
//!   reported in the same input order.
//! - `side_by_side_on_the_runtime.rs`:
//!   jobs of the blocking pool beside each other or beside the calling task's own work,
//!   each a function and the state it owns,
//!   under the process's bound on blocking jobs.
//! - `time_spent_outside_the_phases.rs`:
//!   the two costs a command pays outside the phases of its timing record,
//!   and the writer that measures what it prints.
//! - `work_awaited_within_a_ceiling.rs`:
//!   a blocking job on a thread of its own,
//!   awaited no longer than a ceiling,
//!   because a file system call can wait in the kernel with no end.
//! - `worst_delay_seen_on_this_host.rs`:
//!   the longest delay measured on this host and the owner's multiple of it,
//!   which the held-name wait and the wait before a forced stop use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_independent_jobs_side_by_side/index.ts: one `export * from './file'` per module below.
//! ```
/// The two costs a command pays outside the phases of its timing record,
/// and the writer that measures what it prints.
pub mod time_spent_outside_the_phases;

/// How many workers independent items may use together,
/// from the CPUs allowed,
/// the memory free and a measured ceiling.
pub mod how_many_jobs_may_run_together;

/// Where one line of progress goes,
/// as a trait a struct can implement.
pub mod line_sink;

/// Independent items on a bounded number of threads,
/// reported in input order with no lock.
pub mod running_jobs_side_by_side;

/// Why a run of independent items on the runtime did not finish every item,
/// in the words a person reads for each reason.
pub mod what_a_failed_run_says_to_a_person;

/// Independent items as blocking jobs of the process's runtime,
/// under the process's bound on blocking jobs,
/// reported in the same input order.
pub mod parallel_runner_on_the_runtime;

/// Independent items as tasks of the process's runtime,
/// for work that awaits a Git child rather than blocking on it,
/// reported in the same input order.
pub mod parallel_runner_on_the_runtime_awaiting;

/// A claim that decides,
/// once,
/// whether the work of a job runs or its reporter may say it never did.
pub mod the_claim_a_job_takes_before_running_it;

/// The place one blocking job holds of the process's bound,
/// shared between the frame that waits for it and the job itself.
pub mod the_place_of_one_blocking_job;

/// A call turned into a value when it panics,
/// for the places that guard a function and its state.
pub mod call_catching_panics;

/// A future awaited with the panic of any one of its polls as an error value,
/// for the places that guard work that awaits.
pub mod call_catching_panics_awaiting;

/// A scoped thread,
/// or the work done in turn where the system cannot start one.
pub mod starting_a_job_on_a_helper_thread;

/// Jobs on scoped threads beside each other or beside the calling thread,
/// each a function and the state it reads.
pub mod side_by_side_threads;

/// Jobs of the blocking pool beside each other or beside the calling task's own work,
/// each a function and the state it owns,
/// under the process's bound on blocking jobs.
pub mod side_by_side_on_the_runtime;

/// Futures the caller lends,
/// run beside each other on the task that awaits them,
/// for the items a drain knows only when it runs and whose work is awaited rather than run as a job.
pub mod side_by_side_on_the_current_task;

/// One item's work awaited with a panic in it kept as that item's answer,
/// so one item's failure ends that item and not the task that ran the wave.
pub mod a_panic_that_ends_one_item;

/// What is left of the limits a process that starts threads lives under:
/// address space,
/// `RLIMIT_NPROC` and `pids.max`.
pub mod runtime_limits;

/// How many workers and blocking threads a runtime gets from the budget and the limits.
pub mod runtime_plan;

/// What a build made of a runtime:
/// the runtime itself,
/// how its build came out,
/// the time that build took,
/// and why a future could not be run on it.
pub mod what_a_built_runtime_is;

/// The process's multi-thread runtime built on a helper thread under a deadline,
/// and the runtime a build that missed that deadline keeps.
pub mod the_build_of_the_process_runtime;

/// The process's one tokio runtime:
/// built on the first need,
/// sized from the budget and the limits,
/// bounded by a deadline.
pub mod lazy_runtime;

/// A blocking call on tokio's blocking pool,
/// with "no thread to start" as an error value instead of a panic.
pub mod blocking_job;

/// The most blocking jobs this process runs at once,
/// one bound for the whole process,
/// taken by each job and given back when it ends.
pub mod blocking_jobs_within_the_budget;

/// The test-only entry that builds the runtime and runs a blocking job,
/// for the controls that start the executable under limits.
pub mod runtime_probe;

/// The longest delay measured on this host and the owner's multiple of it,
/// which the held-name wait and the wait before a forced stop use.
pub mod worst_delay_seen_on_this_host;

/// The collected elements a pass over unbounded input has looked at,
/// counted for the controls of the passes that must stay linear.
pub mod collected_elements_looked_at;

/// A blocking job on a thread of its own,
/// awaited no longer than a ceiling,
/// because a file system call can wait in the kernel with no end.
pub mod work_awaited_within_a_ceiling;
