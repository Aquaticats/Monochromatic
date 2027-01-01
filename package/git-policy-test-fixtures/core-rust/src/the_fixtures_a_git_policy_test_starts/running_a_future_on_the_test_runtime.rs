//! What:
//!  Wait for one future on the process's shared test runtime.
//! Why:
//!  A control that calls an awaiting face hands it to this helper,
//!  and the helper names no part of the Git program,
//!  so every control of the program can call it from the test-fixtures package.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await work;
//! ```

/// What:
///  `run_on_runtime` builds the process's one test runtime and blocks this thread on the future.
/// Why:
///  The future is the caller's work and the runtime is the one the program's own awaits run on,
///  so a control proves the same runtime the program uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runOnRuntime } from 'monochromatic-parallel-work-within-a-budget';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;

/// What:
///  Run `work` to its answer on the process's shared test runtime.
/// Why:
///  A control that awaits a face needs a runtime outside an async test,
///  and this call is the one place the program's controls enter that runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const answer = runOnRuntime(work); if (answer.isErr()) throw answer.error; return answer.unwrap();
/// ```
pub fn await_it<Output>(work: impl std::future::Future<Output = Output>) -> Output {
    return run_on_runtime(work).expect("the runtime runs the work");
}
