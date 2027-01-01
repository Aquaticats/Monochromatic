//! What:
//!  Runs independent jobs side by side,
//!  no more than a set number at once,
//!  and keeps one job's failure from ending the others.
//! Why:
//!  One library with many small helpers is easier to read as a folder than as a prefix,
//!  and every one of them answers a term of the same question:
//!  how much room does the process have,
//!  how does a job get a place in it,
//!  and what does a job's failure leave for the jobs beside it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `runtime_limits.rs`:
//!   the limits the system puts on a process that starts threads,
//!   and the two a runtime build reads.
//! - `the_claim_a_job_takes_before_running_it.rs`:
//!   a one-shot claim on the work of a job,
//!   so a job that started still finishes and a job that did not does nothing.
//! - `the_place_of_one_blocking_job.rs`:
//!   the place of the process's bound on blocking jobs that one job holds,
//!   and its return.
//! - `call_catching_panics.rs`:
//!   call a function with its state and get the panic it raised as a value.
//! - `call_catching_panics_awaiting.rs`:
//!   await a future and get a panic it raised during one of its polls as an error value.
//! - `what_a_built_runtime_is.rs`:
//!   a runtime as this process has it,
//!   and how its build came out.
//! - `how_many_jobs_may_run_together.rs`:
//!   how many workers a set of independent items may use together,
//!   and the number a caller may state.
//! - `runtime_plan.rs`:
//!   how many worker threads and blocking-pool threads a runtime gets.
//! - `blocking_job.rs`:
//!   run a blocking call on the blocking pool and turn "the system gave no thread" into an error value.
//! - `work_marked_as_slow.rs`:
//!   the mark that says a task does work nobody waits for.
//! - `blocking_jobs_within_the_budget.rs`:
//!   the process's bound on blocking jobs,
//!   and the one job run within its place and a ceiling.
//! - `the_build_of_the_process_runtime.rs`:
//!   the build of the process's multi-thread runtime,
//!   with its deadline and its arena cap.
//! - `lazy_runtime.rs`:
//!   the process's one tokio runtime,
//!   built on first need.
//! - `line_sink.rs`:
//!   the place one line of progress goes.
//! - `starting_a_job_on_a_helper_thread.rs`:
//!   start a job on a scoped thread and take its answer back.
//! - `side_by_side_threads.rs`:
//!   run jobs on scoped threads beside each other or beside the calling thread.
//! - `running_jobs_side_by_side.rs`:
//!   run independent items on a bounded number of threads and report what they say and what they return,
//!   in input order.
//! - `a_panic_that_ends_one_item.rs`:
//!   await one item's work and keep a panic in it as that item's answer.
//! - `side_by_side_on_the_current_task.rs`:
//!   run the futures a caller lends,
//!   side by side on the calling task.
//! - `side_by_side_on_the_runtime.rs`:
//!   run independent items as jobs of the process's blocking pool.
//! - `work_awaited_within_a_ceiling.rs`:
//!   a blocking job run on a thread of its own,
//!   awaited no longer than a ceiling.
//! - `what_a_failed_run_says_to_a_person.rs`:
//!   why a run of independent items did not finish every item,
//!   in the words a person reads.
//! - `parallel_runner_on_the_runtime.rs`:
//!   runs independent items as blocking jobs of the process's runtime.
//! - `parallel_runner_on_the_runtime_awaiting.rs`:
//!   runs independent items as tasks of the process's runtime,
//!   awaited by the caller.
//! - `runtime_probe.rs`:
//!   the entry that builds the process's runtime and runs one blocking job.
//! - `collected_elements_looked_at.rs`:
//!   the collected elements a pass over unbounded input has looked at on this thread.
//! - `time_spent_outside_the_phases.rs`:
//!   the two costs a wrapped commit pays outside its phases.
//! - `worst_delay_seen_on_this_host.rs`:
//!   the longest delay of a small file operation measured on this host.
//!
//! Five files of this folder are compiled into a test target only,
//! and no release:
//! `the_answer_a_control_states.rs`,
//! `jobs_waiting_for_a_place.rs`,
//! `process_wide_state_child_test_support.rs`,
//! `room_for_blocking_jobs_in_a_control.rs` and `parallel_test_support.rs`.
//! Each is declared here behind `cfg(any(test, feature = "test-only-switches"))`,
//! and is no file of a default build,
//! so the folder's list does not name them;
//! the paragraphs at the declarations say why the switch reaches across the crate boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_independent_jobs_side_by_side/index.ts: one `export * from './file'` per module below.
//! ```

//region The terms of a runtime and of a ceiling

/// The limits the system puts on a process that starts threads.
pub mod runtime_limits;

/// A one-shot claim on the work of a job.
pub mod the_claim_a_job_takes_before_running_it;

/// The place of the process's bound on blocking jobs that one job holds.
pub mod the_place_of_one_blocking_job;

/// Call a function with its state and get the panic it raised as a value.
pub mod call_catching_panics;

/// Await a future and get a panic it raised during one of its polls as an error value.
pub mod call_catching_panics_awaiting;

/// A runtime as this process has it,
/// and how its build came out.
pub mod what_a_built_runtime_is;

//endregion The terms of a runtime and of a ceiling

//region What a control needs, and what the bound on blocking jobs is

/// The one way a control whose state belongs to the whole process runs its body in a child of its test binary.
///
/// Compiled into a test target of either crate and into no release,
/// for the reason `room_for_blocking_jobs_in_a_control` gives.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod process_wide_state_child_test_support;

/// How much room a control gives this process for blocking jobs at once.
///
/// `cfg(test)` alone would not do:
/// the program's own test modules ask it for room,
/// and a `#[cfg(test)]` module of a dependency is not compiled when the depending crate builds its tests.
/// So the switch the program's test target turns on (`test-only-switches`,
/// on its dev-dependency line) compiles it,
/// and no release build holds it.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod room_for_blocking_jobs_in_a_control;

/// How many worker threads and blocking-pool threads a runtime gets.
pub mod runtime_plan;

/// Run a blocking call on the blocking pool and turn "the system gave no thread" into an error value.
pub mod blocking_job;

/// What:
///  The mark that says a task does work nobody waits for.
/// Why:
///  Every job such a task starts then takes a place slow work may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './work-marked-as-slow';
/// ```
pub mod work_marked_as_slow;

/// The process's bound on blocking jobs,
/// and the one job run within its place and a ceiling.
pub mod blocking_jobs_within_the_budget;

//endregion What a control needs, and what the bound on blocking jobs is

//region The process's one runtime

/// The build of the process's multi-thread runtime,
/// with its deadline and its arena cap.
pub mod the_build_of_the_process_runtime;

/// The process's one tokio runtime,
/// built on first need.
pub mod lazy_runtime;

/// The entry that builds the process's runtime and runs one blocking job.
pub mod runtime_probe;

//endregion The process's one runtime

//region A run of independent items

/// How many workers a set of independent items may use together.
pub mod how_many_jobs_may_run_together;

/// The place one line of progress goes.
pub mod line_sink;

/// Run jobs on scoped threads beside each other or beside the calling thread.
pub mod side_by_side_threads;

/// Run independent items on a bounded number of threads.
pub mod running_jobs_side_by_side;

/// Await one item's work and keep a panic in it as that item's answer.
pub mod a_panic_that_ends_one_item;

/// Run the futures a caller lends,
/// side by side on the calling task.
pub mod side_by_side_on_the_current_task;

/// Run independent items as jobs of the process's blocking pool.
pub mod side_by_side_on_the_runtime;

/// Start a job on a scoped thread and take its answer back.
pub mod starting_a_job_on_a_helper_thread;

/// A blocking job run on a thread of its own,
/// awaited no longer than a ceiling.
pub mod work_awaited_within_a_ceiling;

/// Why a run of independent items did not finish every item,
/// in the words a person reads.
pub mod what_a_failed_run_says_to_a_person;

/// Runs independent items as blocking jobs of the process's runtime.
pub mod parallel_runner_on_the_runtime;

/// Runs independent items as tasks of the process's runtime,
/// awaited by the caller.
pub mod parallel_runner_on_the_runtime_awaiting;

//endregion A run of independent items

//region What a control measures, and what a person reads

/// A point where several threads must all arrive.
///
/// Compiled into a test target of either crate and into no release,
/// for the reason `room_for_blocking_jobs_in_a_control` gives.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod parallel_test_support;

/// The collected elements a pass over unbounded input has looked at on this thread.
pub mod collected_elements_looked_at;

/// The two costs a wrapped commit pays outside its phases.
pub mod time_spent_outside_the_phases;

/// The longest delay of a small file operation measured on this host.
pub mod worst_delay_seen_on_this_host;

//endregion What a control measures, and what a person reads
