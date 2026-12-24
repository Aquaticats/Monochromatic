//! What:
//!  Disjoint worker plans,
//!  file rewrites and sequential or concurrent commit workers.
//! Why:
//!  Scenarios commit disjoint files with seeded jitter,
//!  and the Rust port preserves the TypeScript plan labels,
//!  rewrite bytes,
//!  worker order and finish semantics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-helper-fixture.ts':
//! // WorkerPlan, workerPaths, disjointPlans, rewritePaths,
//! // startWorkers, finishAll, runDisjointWorkers, runSequentialWorkers
//! ```

/// Import the mutable scenario ledger shared by workers and observation.
/// What:
///     `WorkloadLedger` records worktree writes and finished attempts.
/// Why:
///     Rewrites and settlement update the caller's ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import attempt records and their selection mode.
/// What:
///     `AttemptMode` selects explicit-path commits and `AttemptRecord` is the finished record.
/// Why:
///     Every worker plan commits explicit paths and returns attempt records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptMode, AttemptRecord } from './ledger-fixture';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};
/// Import worker launch and the started attempt handle.
/// What:
///     `start_attempt` captures paths and head before launching the wrapper commit,
///     and `StartedAttempt` exposes its token,
///     running process and settlement.
/// Why:
///     This module starts and finishes attempts through the existing worker boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StartedAttempt, startAttempt } from './worker-fixture';
/// ```
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    start_attempt,
};
/// Import the process trait injected by scenario tests and runtime.
/// What:
///     `ConcurrentWorkerProcess` starts processes and runs checked reads.
/// Why:
///     This module never starts the wrapper daemon directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the repository metadata trait injected by scenario tests and runtime.
/// What:
///     `ConcurrentWorkerRepository` exposes worktree,
///     branch,
///     Git program and environment maps.
/// Why:
///     The live scenario repository adapter is supplied by its own module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerRepository } from './worker-repository';
/// ```
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the worktree writer that records harness intent.
/// What:
///     `write_worktree` writes bytes and records the last written content in the ledger.
/// Why:
///     Rewrites must be visible to later observation through the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './worker-fixture';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the seed file size used for every rewritten path.
/// What:
///     `SEED_TEXT_BYTES` is the 1,200-byte target size shared with seed files.
/// Why:
///     Rewrites use the same size the TypeScript helper uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SEED_TEXT_BYTES } from './scenario-helper-fixture';
/// ```
use crate::scenario_worker_plans_repository_options::SEED_TEXT_BYTES;
/// Import the seeded source and its error type.
/// What:
///     `SeededRandom` forks per path and `SeededRandomError` reports invalid ranges.
/// Why:
///     Rewrites and start offsets must draw the same decisions as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// import { SeededRandomError } from './seeded-random-fixture';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import the JavaScript safe-integer bound for array-length coercion.
/// What:
///     `MAX_SAFE_INTEGER` caps JavaScript `ToLength`.
/// Why:
///     `workerPaths` and `disjointPlans` mirror `Array.from({ length: count })`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_SAFE_INTEGER } from './seeded-random-number-text';
/// ```
use crate::seeded_random_number_text::MAX_SAFE_INTEGER;
/// Import the seeded start offset planner.
/// What:
///     `plan_start_offsets` draws one bounded jitter offset per worker.
/// Why:
///     `startWorkers` sleeps each worker's drawn offset before starting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planStartOffsets } from './seeded-schedule-fixture';
/// ```
use crate::seeded_schedule::plan_start_offsets;
/// Import deterministic synthetic text generation.
/// What:
///     `synthesize_text` produces rewritten file bytes from a forked source.
/// Why:
///     Each worker path gets fresh seeded text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the ordered map type for empty worker environments.
/// What:
///     `BTreeMap` stores complete child environment maps with stable key order.
/// Why:
///     Explicit worker attempts add no extra environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import the future and pinning types for concurrent worker waits.
/// What:
///     `Future`,
/// `Pin` and `Context` let one task poll several worker futures fairly.
/// Why:
///     No third-party join combinator is a direct dependency of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise.all(values);
/// ```
use std::future::Future;
/// Import the pinned pointer type for boxed futures.
/// What:
///     `Pin` keeps boxed futures address-stable while polled.
/// Why:
///     A collection of boxed futures is polled in place by one join helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const futures = values.map(fn => pin(fn()));
/// ```
use std::pin::Pin;
/// Import the polling context and result types.
/// What:
///     `Context` carries the waker and `Poll` reports readiness or pending.
/// Why:
///     The join helper polls each future and stops when every one completes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await Promise.all
/// ```
use std::task::{
    Context,
    Poll,
};
/// Import the duration type for millisecond start delays.
/// What:
///     `Duration` represents the seeded start offset as a sleep interval.
/// Why:
///     `startWorkers` waits the planned delay before starting its attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await sleep(offset);
/// ```
use std::time::Duration;
/// Import the asynchronous mutex used only to share ledger recording.
/// What:
///     `tokio::sync::Mutex` guards the ledger while multiple finish futures settle.
/// Why:
///     Each settled attempt must append one record without blocking process waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded event loop ledger mutation
/// ```
use tokio::sync::Mutex;

/// What:
///  Failure from a worker-plan helper.
/// Why:
///  Seeded decisions and rejected worker or filesystem operations keep distinct kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SeededRandomError | Error
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScenarioWorkerPlansError {
    /// A seeded range or random draw was rejected.
    SeededRandom(
        /// The seeded-source failure:
        /// its message and the `SeededRandomError` class name it reports.
        SeededRandomError,
    ),
    /// A worker,
    /// filesystem or settlement step was rejected with a message.
    Rejected(
        /// The rejection sentence one refused worker,
        /// filesystem or settlement step carried.
        String,
    ),
}

/// What:
///  Implementation used by tests and callers that need a plain message.
/// Why:
///  Rendered diagnostics keep the message of either failure kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message
/// ```
impl ScenarioWorkerPlansError {
    /// What:
    ///  Return the human-readable failure message.
    /// Why:
    ///  Tests and callers compare the message for both error kinds.
    pub fn message(&self) -> &str {
        // What: Match each variant to its stored message.
        // Why: Seeded errors keep their own message text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return match self {
            Self::SeededRandom(error) => error.message(),
            Self::Rejected(message) => message.as_str(),
        };
    }

    /// What:
    ///  Return the TypeScript error class name of this failure.
    /// Why:
    ///  Capture tests distinguish seeded random rejections from runtime rejections.
    pub fn name(&self) -> &'static str {
        return match self {
            Self::SeededRandom(_) => "SeededRandomError",
            Self::Rejected(_) => "Error",
        };
    }
}

/// What:
///  Render a worker-plan failure for diagnostics.
/// Why:
///  Standard error support lets callers print or wrap the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error)
/// ```
impl std::fmt::Display for ScenarioWorkerPlansError {
    /// What:
    ///  `fmt` writes this failure's message through `formatter.write_str`,
    ///  which answers a formatting result.
    /// Why:
    ///  standard error support lets a caller print or wrap the failure with `{}`,
    ///  and the rendered text is the same message `message` answers.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// What:
///  Declare the failure as a standard error.
/// Why:
///  Callers can use the `?` operator across error types.
impl std::error::Error for ScenarioWorkerPlansError {}

/// What:
///  One worker's label and explicit paths.
/// Why:
///  Start and finish functions carry plans into worker launches and record labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerPlan = Readonly<{ label: string; paths: readonly string[] }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkerPlan {
    /// Unique worker label.
    pub label: String,
    /// Tracked paths the worker commits.
    pub paths: Vec<String>,
}

/// What:
///  Coerce a JavaScript number to a loop length like `Array.from({ length })`.
/// Why:
///  Fractional and negative counts truncate or clamp exactly as the TypeScript reference does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (Number.isNaN(value) || value <= 0) return 0;
/// if (!Number.isFinite(value)) return Number.MAX_SAFE_INTEGER;
/// return Math.min(Math.trunc(value), Number.MAX_SAFE_INTEGER);
/// ```
fn javascript_array_length(value: f64) -> usize {
    // What: Non-positive and not-a-number counts produce zero entries.
    // Why: ECMAScript ToLength clamps the lower end to zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(value) || value <= 0) return 0;
    // ```
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    // What: Clamp infinite and finite counts to the safe integer bound.
    // Why: The reference never returns a length above MAX_SAFE_INTEGER.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = Number.isFinite(value) ? Math.min(Math.trunc(value), MAX_SAFE_INTEGER) : MAX_SAFE_INTEGER;
    // ```
    let clamped: f64 = if value.is_infinite() {
        MAX_SAFE_INTEGER
    } else {
        // What: Truncate a finite count toward zero before clamping.
        // Why: A count of 2.5 yields two entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Math.trunc(value)
        // ```
        let truncated: f64 = value.trunc();
        if truncated > MAX_SAFE_INTEGER {
            MAX_SAFE_INTEGER
        } else {
            truncated
        }
    };
    // What: Convert the non-negative safe length to usize.
    // Why: Loop counts and capacities use usize.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clamped;
    // ```
    let length: usize = clamped as usize;
    return length;
}

/// What:
///  Name count worker files with one prefix.
/// Why:
///  Disjoint worker scenarios use `w-<index>.txt` paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Array.from({ length: count }, (_, index) => `${prefix}-${String(index)}.txt`);
/// ```
pub fn worker_paths(
    prefix: &str,
    count: f64,
) -> Vec<String> {
    // What: Coerce the count with JavaScript array-length rules.
    // Why: Captured cases include negative and fractional counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = toLength(count);
    // ```
    let length: usize = javascript_array_length(count);
    // What: Collect one generated path per index.
    // Why: Worker labels and repository seed files share these paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [];
    // ```
    let mut paths: Vec<String> = Vec::with_capacity(length);
    for index in 0..length {
        // What: Join the prefix and decimal index with the fixed suffix.
        // Why: The reference spells String(index) in decimal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push(`${prefix}-${String(index)}.txt`);
        // ```
        paths.push(format!("{prefix}-{index}.txt"));
    }
    return paths;
}

/// What:
///  Build one plan per disjoint worker file.
/// Why:
///  Plans are labelled `w<index>` and each owns one `w-<index>.txt` path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workerPaths({ prefix: 'w', count }).map((path, index) => ({
///   label: `w${String(index)}`, paths: [path],
/// }));
/// ```
pub fn disjoint_plans(count: f64) -> Vec<WorkerPlan> {
    // What: Generate the worker paths in index order.
    // Why: Each plan takes exactly one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = workerPaths({ prefix: 'w', count });
    // ```
    let paths: Vec<String> = worker_paths("w", count);
    // What: Collect one labelled plan per path.
    // Why: Starters receive labels and path lists together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = [];
    // ```
    let mut plans: Vec<WorkerPlan> = Vec::with_capacity(paths.len());
    for (index, path) in paths.into_iter().enumerate() {
        // What: Record the plan label and its single owned path.
        // Why: Worker labels use the same decimal index as the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plans.push({ label: `w${index}`, paths: [path] });
        // ```
        plans.push(WorkerPlan {
            label: format!("w{index}"),
            paths: vec![path],
        });
    }
    return plans;
}

/// What:
///  Poll several same-type futures on one task and return results in input order.
/// Why:
///  `Promise.all` starts all worker futures together and keeps the input order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(futures);
/// ```
async fn join_in_order<F, T>(futures: Vec<F>) -> Vec<T>
where
    F: Future<Output = T>,
{
    // What: Remember how many results the join must collect.
    // Why: The polling loop stops once every future has produced a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = futures.length;
    // ```
    let count: usize = futures.len();
    // What: Pin every future in a box so it can be polled repeatedly.
    // Why: `Pin<Box<F>>` gives stable addresses without unsafe code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pinned = futures.map((future) => boxPin(future));
    // ```
    let mut pinned: Vec<Pin<Box<F>>> = Vec::with_capacity(count);
    for future in futures {
        pinned.push(Box::pin(future));
    }
    // What: Prepare one absent result slot per future.
    // Why: Values fill their original input index as each future finishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results = new Array(count);
    // ```
    let mut results: Vec<Option<T>> = Vec::with_capacity(count);
    for _ in 0..count {
        results.push(None);
    }
    // What: Track how many futures are still pending.
    // Why: The join completes only when no pending future remains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = count;
    // ```
    let mut remaining: usize = count;
    // What: Poll every unfinished future whenever the task is woken.
    // Why: This is a minimal `join_all` with no extra dependency.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await new Promise((resolve) => pollEach(resolve));
    // ```
    let _: () = std::future::poll_fn(|context: &mut Context<'_>| {
        for index in 0..count {
            if results[index].is_some() {
                continue;
            }
            match pinned[index].as_mut().poll(context) {
                Poll::Ready(value) => {
                    results[index] = Some(value);
                    remaining -= 1;
                }
                Poll::Pending => {}
            }
        }
        if remaining == 0 {
            return Poll::Ready(());
        }
        return Poll::Pending;
    })
    .await;
    // What: Unwrap the populated slots into input order.
    // Why: Callers see results in the same order as `Promise.all`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return results;
    // ```
    let mut ordered: Vec<T> = Vec::with_capacity(count);
    for slot in results {
        if let Some(value) = slot {
            ordered.push(value);
        }
    }
    return ordered;
}

/// What:
///  Rewrite each plan path with fresh seeded text and record it in the ledger.
/// Why:
///  Workers commit freshly written bytes and observation compares the worktree to the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(plans.flatMap((plan) => plan.paths.map(async (path) => {
///   await writeWorktree({ ...context, path, bytes: synthesizeText({
///     random: context.random.fork(`${plan.label}:${path}`), size: SEED_TEXT_BYTES,
///   }) });
/// })));
/// ```
pub async fn rewrite_paths(
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    plans: &[WorkerPlan],
) -> Result<(), ScenarioWorkerPlansError> {
    // What: Remember the first failure while every write is still attempted.
    // Why: `Promise.all` starts every write rather than stopping at the first path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstError = undefined;
    // ```
    let mut first_error: Option<ScenarioWorkerPlansError> = None;
    for plan in plans {
        for path in &plan.paths {
            // What: Build the fork label from the plan label and path.
            // Why: The TypeScript spread uses `${plan.label}:${path}`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const label = `${plan.label}:${path}`;
            // ```
            let label: String = format!("{}:{path}", plan.label);
            // What: Fork an independent seeded source for this path.
            // Why: Parent random state is unchanged by rewrite paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = random.fork(label);
            // ```
            let mut child: SeededRandom = random.fork(label.as_str());
            // What: Synthesize the new file bytes from the child source.
            // Why: The same target size as seed files is used.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = synthesizeText({ random: child, size: SEED_TEXT_BYTES });
            // ```
            let bytes: Vec<u8> = match synthesize_text(&mut child, SEED_TEXT_BYTES) {
                Ok(value) => value,
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(ScenarioWorkerPlansError::SeededRandom(error));
                    }
                    continue;
                }
            };
            // What: Write the bytes and record the harness intent in the ledger.
            // Why: A rejected write leaves that path unrecorded and is reported.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await writeWorktree({ repository, ledger, path, bytes });
            // ```
            if let Err(message) =
                write_worktree(repository, ledger, path.as_str(), Some(bytes.as_slice())).await
                && first_error.is_none()
            {
                first_error = Some(ScenarioWorkerPlansError::Rejected(message));
            }
        }
    }
    // What: Return the first rejection or success.
    // Why: Callers stop on the same failure the TypeScript promise rejects with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstError !== undefined) throw firstError;
    // ```
    if let Some(error) = first_error {
        return Err(error);
    }
    return Ok(());
}

/// What:
///  Start explicit-path workers after their seeded start offsets.
/// Why:
///  Concurrent scenarios stagger commits with bounded jitter and keep plan order in the result list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offsets = planStartOffsets({ random: context.random.fork('offsets'), count: plans.length, maxJitterMs });
/// return await Promise.all(plans.map(async (plan, index) => {
///   await sleep(offsets[index] ?? 0);
///   return await startAttempt({ ...context, label: plan.label, paths: plan.paths, mode: 'explicit' });
/// }));
/// ```
pub async fn start_workers(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    random: &SeededRandom,
    plans: &[WorkerPlan],
    max_jitter_ms: f64,
) -> Result<Vec<StartedAttempt>, ScenarioWorkerPlansError> {
    // What: Fork the seeded source named `offsets`.
    // Why: The parent scenario source is untouched by the worker start helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offsetsRandom = context.random.fork('offsets');
    // ```
    let mut offsets_random: SeededRandom = random.fork("offsets");
    // What: Draw one inclusive offset per worker in plan order.
    // Why: Invalid jitter bounds propagate the seeded range error before any start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offsets = planStartOffsets({ random: offsetsRandom, count: plans.length, maxJitterMs });
    // ```
    let offsets: Vec<i64> =
        plan_start_offsets(&mut offsets_random, plans.len() as f64, max_jitter_ms)
            .map_err(ScenarioWorkerPlansError::SeededRandom)?;
    // What: Build one start future per plan.
    // Why: All plans start concurrently and results keep plan order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts = plans.map((plan, index) => startLater(plan, index));
    // ```
    let mut starts = Vec::with_capacity(plans.len());
    for (index, plan) in plans.iter().enumerate() {
        // What: Copy this worker's drawn offset before moving the future.
        // Why: Each future sleeps only its own offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = offsets[index] ?? 0;
        // ```
        let offset: i64 = offsets[index];
        starts.push(async move {
            // What: Wait the planned millisecond offset.
            // Why: JavaScript `sleep(offset)` delays the start without cancelling it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(offset);
            // ```
            let delay_milliseconds: u64 = offset as u64;
            tokio::time::sleep(Duration::from_millis(delay_milliseconds)).await;
            // What: Build empty environment and extra argument inputs.
            // Why: Explicit workers add no editor options or extra arguments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const environment = {};
            // const extraArguments = [];
            // ```
            let environment: BTreeMap<String, String> = BTreeMap::new();
            let extra_arguments: Vec<String> = Vec::new();
            // What: Start the explicit commit attempt through the worker boundary.
            // Why: Launch captures worktree paths and head before starting Git.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await startAttempt({
            //   repository, ledger, label: plan.label, paths: plan.paths,
            //   mode: 'explicit', env: environment, extraArgs: extraArguments,
            // });
            // ```
            let started = start_attempt(
                process,
                repository,
                plan.label.as_str(),
                plan.paths.as_slice(),
                AttemptMode::Explicit,
                &environment,
                &extra_arguments,
            )
            .await;
            return started.map_err(ScenarioWorkerPlansError::Rejected);
        });
    }
    // What: Await every delayed start and collect them in plan order.
    // Why: A failed start rejects the whole list after all futures are polled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await Promise.all(starts);
    // ```
    let results = join_in_order(starts).await;
    let mut started_attempts: Vec<StartedAttempt> = Vec::with_capacity(results.len());
    for result in results {
        started_attempts.push(result?);
    }
    return Ok(started_attempts);
}

/// What:
///  Await every started attempt and record each finished attempt in the ledger.
/// Why:
///  Concurrent workers settle in completion order while the returned records keep plan order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(attempts.map(async (attempt) => await attempt.finished));
/// ```
pub async fn finish_all(
    attempts: &[StartedAttempt],
    ledger: &mut WorkloadLedger,
) -> Result<Vec<AttemptRecord>, ScenarioWorkerPlansError> {
    // What: Share the caller's ledger behind an async mutex.
    // Why: Each settled attempt records itself exactly once while waits overlap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // single event loop serializes ledger.addAttempt calls
    // ```
    let shared_ledger: Mutex<&mut WorkloadLedger> = Mutex::new(ledger);
    // What: Build one finish future per started attempt.
    // Why: Every process settles concurrently and ledger updates serialize on the mutex.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finishes = attempts.map(async (attempt) => await attempt.finished);
    // ```
    let mut finishes = Vec::with_capacity(attempts.len());
    for attempt in attempts {
        let ledger_mutex: &Mutex<&mut WorkloadLedger> = &shared_ledger;
        finishes.push(async move {
            // What: Wait for this attempt's process outcome before taking the ledger lock.
            // Why: A slow process must not block another attempt from recording.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await attempt.running.outcome;
            // ```
            let _settled_outcome = attempt
                .running()
                .settle()
                .await
                .map_err(ScenarioWorkerPlansError::Rejected)?;
            // What: Lock the ledger and settle the attempt through its handle.
            // Why: The existing finish records one attempt and caches its record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const record = await attempt.finished;
            // ledger.addAttempt(record);
            // ```
            let mut guard = ledger_mutex.lock().await;
            let ledger_reference: &mut WorkloadLedger = &mut **guard;
            return attempt
                .finish(ledger_reference)
                .await
                .map_err(ScenarioWorkerPlansError::Rejected);
        });
    }
    // What: Await all finish futures and keep their records in plan order.
    // Why: Returned records match the TypeScript `Promise.all` result order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await Promise.all(finishes);
    // ```
    let results = join_in_order(finishes).await;
    let mut records: Vec<AttemptRecord> = Vec::with_capacity(results.len());
    for result in results {
        records.push(result?);
    }
    return Ok(records);
}

/// What:
///  Rewrite disjoint files and run their workers concurrently.
/// Why:
///  Disjoint-path scenarios combine seeded rewrites,
///  jittered starts and settlement in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewritePaths({ context, plans });
/// return await finishAll(await startWorkers({ context, plans, maxJitterMs }));
/// ```
pub async fn run_disjoint_workers(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    random: &SeededRandom,
    ledger: &mut WorkloadLedger,
    plans: &[WorkerPlan],
    max_jitter_ms: f64,
) -> Result<Vec<AttemptRecord>, ScenarioWorkerPlansError> {
    // What: Rewrite every plan path before any worker starts.
    // Why: Every attempt captures the freshly written bytes at launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewritePaths({ context, plans });
    // ```
    rewrite_paths(repository, ledger, random, plans).await?;
    // What: Start all workers with seeded offsets.
    // Why: The started handles keep plan order for finishing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = await startWorkers({ context, plans, maxJitterMs });
    // ```
    let started: Vec<StartedAttempt> =
        start_workers(process, repository, random, plans, max_jitter_ms).await?;
    // What: Await every started attempt and record its outcome.
    // Why: The returned records keep plan order after concurrent settlement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await finishAll(started);
    // ```
    return finish_all(started.as_slice(), ledger).await;
}

/// What:
///  Rewrite disjoint files and run workers one after another.
/// Why:
///  Sequential scenarios start each commit only after the previous one settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewritePaths({ context, plans });
/// return await plans.reduce(async (previous, plan) => {
///   const done = await previous;
///   const record = await (await startAttempt({
///     ...context, label: plan.label, paths: plan.paths, mode: 'explicit',
///   })).finished;
///   return [...done, record];
/// }, Promise.resolve([]));
/// ```
pub async fn run_sequential_workers(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    random: &SeededRandom,
    ledger: &mut WorkloadLedger,
    plans: &[WorkerPlan],
) -> Result<Vec<AttemptRecord>, ScenarioWorkerPlansError> {
    // What: Rewrite every plan path before the first worker starts.
    // Why: Each sequential attempt captures the same freshly rewritten bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewritePaths({ context, plans });
    // ```
    rewrite_paths(repository, ledger, random, plans).await?;
    // What: Collect finished records in plan order.
    // Why: The sequential reduce appends each finished record before starting the next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = [];
    // ```
    let mut records: Vec<AttemptRecord> = Vec::with_capacity(plans.len());
    for plan in plans {
        // What: Build empty environment and extra argument inputs.
        // Why: Sequential explicit attempts use the same defaults as `startWorkers`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const env = {};
        // const extraArgs = [];
        // ```
        let environment: BTreeMap<String, String> = BTreeMap::new();
        let extra_arguments: Vec<String> = Vec::new();
        // What: Start this plan's explicit commit attempt.
        // Why: A rejected start stops the sequence and keeps earlier records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const attempt = await startAttempt({
        //   repository, ledger, label: plan.label, paths: plan.paths,
        //   mode: 'explicit', env, extraArgs,
        // });
        // ```
        let attempt: StartedAttempt = start_attempt(
            process,
            repository,
            plan.label.as_str(),
            plan.paths.as_slice(),
            AttemptMode::Explicit,
            &environment,
            &extra_arguments,
        )
        .await
        .map_err(ScenarioWorkerPlansError::Rejected)?;
        // What: Await this attempt's settlement and ledger record.
        // Why: The next plan starts only after this attempt finishes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = await attempt.finished;
        // ```
        let record: AttemptRecord = attempt
            .finish(ledger)
            .await
            .map_err(ScenarioWorkerPlansError::Rejected)?;
        // What: Append the finished attempt record.
        // Why: Returned records follow plan order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // records.push(record);
        // ```
        records.push(record);
    }
    return Ok(records);
}

/// What:
///  Shared parsing and assertion helpers for the captured worker state fixture.
/// Why:
///  The state replay test reads plans,
///  setup steps and rejections through one helper module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture readers for worker_state_cases.json
/// ```
#[cfg(test)]
#[path = "scenario_worker_plans_workers_fixture_support.rs"]
mod fixture_support;

/// What:
///  Captured-fixture controls for worker plans and state transitions.
/// Why:
///  The TypeScript capture pins generated plans,
///  rewrite bytes,
///  launch arguments,
///  ledger updates and rejection paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_worker_plans_workers_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_worker_plans_workers_tests.rs"]
mod tests;
