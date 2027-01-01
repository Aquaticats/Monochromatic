//! What:
//! Runs one read per other folder side by side on the process's bounded blocking pool,
//! and gives their answers back in the order the folders were given.
//! Why:
//! The lock and manager record files of other folders live on file systems that may stall,
//! so a run that has to ask many of them asks them together.
//! Idle installs never get here,
//! because the caller asks no other folder until it has a candidate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-reads-of-other-folders-side-by-side.ts
//! export async function readSideBySide<S, T>(states: S[], job: (state: S) => T): Promise<T[]>
//! ```

/// Imports the process's runtime entry point,
/// which is built only when a run first asks for it.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Imports the blocking-pool fan-out that keeps each item's place within the process budget.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_on_the_runtime::run_all_side_by_side_on_the_runtime;

/// What:
/// Runs `job` on every state side by side and returns the answers in state order.
/// Why:
/// Each read is independent and waits on storage,
/// so running them together shortens the wait without changing the order the caller reads the answers in.
/// A runtime the system refuses or an item the pool refuses falls back to the same work on the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSideBySide(states, job) {
///   const run = runOnRuntime(runAllSideBySideOnTheRuntime(states, job));
///   if (run.isErr()) return states.map(job);
///   return run.value.map((answer, index) => answer.ok ? answer.value : job(states[index]));
/// }
/// ```
pub(in crate::toolchain) fn read_side_by_side<S, T>(
    states: Vec<S>,
    job: fn(S) -> T,
) -> Vec<T>
where
    S: Clone + Send + 'static,
    T: Send + 'static,
{
    if states.len() <= 1 {
        let mut answers: Vec<T> = Vec::with_capacity(states.len());
        for state in states {
            answers.push(job(state));
        }
        return answers;
    }
    // What: a copy of the states for the turn-by-turn fallback, since the runtime job owns the originals.
    // Why: a refused runtime or job must still answer with the same work, done here in input order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallback = [...states];
    // ```
    let fallback: Vec<S> = states.clone();
    // What: the pool's answers in input order, or the reason no runtime could run them.
    // Why: the caller needs each answer at its folder's place and has a serial fallback for a refused runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = runOnRuntime(runAllSideBySideOnTheRuntime(states, job));
    // ```
    let run = run_on_runtime(run_all_side_by_side_on_the_runtime(states, job));
    let Ok(outcomes) = run else {
        let mut answers: Vec<T> = Vec::with_capacity(fallback.len());
        for state in fallback {
            answers.push(job(state));
        }
        return answers;
    };
    let mut answers: Vec<T> = Vec::with_capacity(fallback.len());
    for (state, outcome) in fallback.into_iter().zip(outcomes) {
        match outcome {
            Ok(answer) => answers.push(answer),
            Err(_) => answers.push(job(state)),
        }
    }
    return answers;
}
