//! What:
//!  Run planned trace operations with a bounded number of concurrent lanes.
//! Why:
//!  Trace claims and staging serialization only matter while several operations are in flight,
//!  and the runner must collect attempts in completion order like the TypeScript suite.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runTraceOperations with cursor, claims, staging queue and lane pool
//! ```

/// Import the trace operation executor and claim type.
/// What:
///     `run_operation` executes one planned operation and `TracePathClaim` is the shared claim record.
/// Why:
///     Each lane calls the executor with the shared claim map and ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runOperation and PathClaim
/// ```
use super::connection::RunningConnectionWait;
/// What:
/// `TracePathClaim` is the shared claim record of one traced repository path;
/// its sibling a bare path string would lose the claim's blockers and signals.
/// Why:
/// each lane passes the shared claim map of this type to the executor.
use super::trace_claims::TracePathClaim;
/// What:
/// `run_operation` executes one planned trace operation through the worker interfaces;
/// its sibling the plan itself only describes what to change.
/// Why:
/// each lane calls this executor with the shared claims and ledger.
use super::trace_execution::run_operation;
/// Import the attempt record and mutable ledger.
/// What:
///     `AttemptRecord` is one finished trace commit and `WorkloadLedger` records its writes and outcome.
/// Why:
///     The lane pool collects finished records and returns them to the scenario workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
/// `AttemptRecord` is one settled attempt with its outcome,
/// captured bytes and label;
/// its sibling a bare exit status would lose the label and captured bytes.
/// Why:
/// the lane pool collects these finished records and returns them to the scenario.
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the worker process and repository traits.
/// What:
///     `ConcurrentWorkerProcess` runs wrapper commands and `ConcurrentWorkerRepository` supplies repository metadata.
/// Why:
///     This runner stays parameterized over the existing worker interfaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// import type { ConcurrentWorkerRepository } from './worker-repository';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `ConcurrentWorkerRepository` is the repository metadata trait a worker invocation reads;
/// its sibling a concrete repository would need the live Git folders.
/// Why:
/// the runner passes this trait on to its executor for worktree and environment reads.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// Import the staging turn queue and connection observer.
/// What:
///     `StagingQueue` serializes staging commands across lanes,
///     and `RunningConnectionWait` observes each attempt's connection.
/// Why:
///     The lane pool shares one staging queue and one connection seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StagingQueue } from './staging-one-at-a-time-fixture.ts';
/// ```
use crate::scenario_preparation_staging_queue::StagingQueue;
/// Import the seeded random source.
/// What:
///     `SeededRandom` is shared read-only by lanes because change content forks by label.
/// Why:
///     Every lane forks independent children from this source without advancing the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the planned operation record.
/// What:
///     `TraceOperation` carries label,
///     changes,
///     adds and selected paths.
/// Why:
///     Lanes pull planned operations by cursor index and execute them in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TraceOperation } from './trace-replay-fixture.ts';
/// ```
use crate::trace_replay_planning::TraceOperation;
/// Import the sorted map for shared claims.
/// What:
///     `BTreeMap` maps repository paths to their latest in-flight claim.
/// Why:
///     Lanes share this map through one async mutex.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claims = Map<string, PathClaim>;
/// ```
use std::collections::BTreeMap;
/// Import future and polling types for dynamic joining.
/// What:
///     `Future`,
/// `Pin`,
/// `Context` and `Poll` let the runner poll a dynamic list of lane futures fairly.
/// Why:
///     No third-party join combinator is a direct dependency of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(Array.from({ length: concurrency }, lane));
/// ```
use std::future::Future;
/// What:
/// `Pin` is the wrapper that fixes a value in place so a self-referential async future can be boxed;
/// its sibling a plain reference cannot guarantee the future stays put.
/// Why:
/// the runner polls a dynamic list of boxed lane futures.
use std::pin::Pin;
/// Import the atomic cursor counter.
/// What:
///     `AtomicUsize` hands the next operation index to one lane at a time.
/// Why:
///     JavaScript increments `cursor.next` synchronously in the single event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cursor = { next: 0 };
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// What:
/// `Context` is the task context a poll receives
/// and `Poll` is the ready-or-pending answer a poll returns;
/// their sibling an `async fn` body hides both.
/// Why:
/// the runner polls each lane future by hand so it can join them fairly.
use std::task::{
    Context,
    Poll,
};
/// Import the asynchronous mutex.
/// What:
///     `tokio::sync::Mutex` guards shared ledger,
///     claims and finished results between await points.
/// Why:
///     Lanes run concurrently on one task and share these records safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // single-threaded event loop serializes synchronous updates
/// ```
use tokio::sync::Mutex;

/// What:
///  Poll several same-type futures together and keep their results in input order.
/// Why:
///  `Promise.all` starts all lane futures together and preserves their order in the result list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(lanes);
/// ```
async fn join_in_order<F, T>(futures: Vec<F>) -> Vec<T>
where
    F: Future<Output = T>,
{
    // What: Count how many results the join must collect.
    // Why: Polling ends once every future has completed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = futures.length;
    // ```
    let count: usize = futures.len();
    // What: Pin each future behind a box so it can be polled repeatedly.
    // Why: `Pin<Box<F>>` gives stable storage addresses without unsafe code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pinned = futures.map((future) => boxPin(future));
    // ```
    let mut pinned: Vec<Pin<Box<F>>> = Vec::with_capacity(count);
    for future in futures {
        pinned.push(Box::pin(future));
    }
    // What: Prepare one absent result slot per input future.
    // Why: Completed values fill their original input index.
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
    // What: Poll each unfinished future whenever the task is woken.
    // Why: This is the minimal dynamic join used elsewhere in the crate without a new dependency.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await new Promise(resolve => pollEach(resolve));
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
    // Why: Callers see lane results in the same order as `Promise.all`.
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
///  Pull and execute operations from the shared cursor until the plan is exhausted.
/// Why:
///  Each lane runs one operation at a time while the lane pool supplies bounded concurrency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lane() {
///   for (let operation = operations[cursor.next]; operation !== undefined; operation = operations[cursor.next]) {
///     cursor.next += 1;
///     finished.push(await runOperation({ context, operation, claims, staging }));
///   }
/// }
/// ```
async fn run_lane(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    shared_ledger: &Mutex<&mut WorkloadLedger>,
    shared_claims: &Mutex<BTreeMap<String, TracePathClaim>>,
    staging: &StagingQueue,
    random: &SeededRandom,
    operations: &[TraceOperation],
    cursor: &AtomicUsize,
    finished: &Mutex<Vec<AttemptRecord>>,
    connection: &dyn RunningConnectionWait,
) -> Result<(), String> {
    // What: Claim the next operation index and advance the shared cursor.
    // Why: The TypeScript loop reads and increments `cursor.next` synchronously before awaiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operation = operations[cursor.next];
    // if (operation === undefined) return;
    // cursor.next += 1;
    // ```
    loop {
        // What: Take one index atomically from the shared cursor.
        // Why: Lanes must never run the same plan entry twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = cursor.next;
        // ```
        let index: usize = cursor.fetch_add(1, Ordering::SeqCst);
        // What: Stop this lane when the cursor passes the plan end.
        // Why: Every planned operation is assigned to exactly one lane.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operations[index] === undefined) return;
        // ```
        let Some(operation) = operations.get(index) else {
            return Ok(());
        };
        // What: Execute this planned operation through the shared claim and staging state.
        // Why: Claim ordering and staging serialization depend on all lanes sharing those records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = await runOperation({ context, operation, claims, staging });
        // ```
        let record: AttemptRecord = run_operation(
            process,
            repository,
            shared_ledger,
            shared_claims,
            random,
            operation,
            staging,
            connection,
        )
        .await?;
        // What: Append the finished record in completion order.
        // Why: The reference pushes each record after its operation settles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // finished.push(record);
        // ```
        finished.lock().await.push(record);
    }
}

/// What:
///  Run planned trace operations with at most `concurrency` operations in flight.
/// Why:
///  Trace replay preserves claims,
///  staging order and completion-ordered attempts across concurrent lanes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runTraceOperations({ context, operations, concurrency }) {
///   const cursor = { next: 0 };
///   const claims = new Map();
///   const staging = { tail: Promise.resolve() };
///   const finished = [];
///   await Promise.all(Array.from({ length: concurrency }, lane));
///   return finished;
/// }
/// ```
pub async fn run_trace_operations(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    operations: &[TraceOperation],
    concurrency: usize,
    connection: &dyn RunningConnectionWait,
) -> Result<Vec<AttemptRecord>, String> {
    // What: Return immediately when the lane count is zero.
    // Why: `Array.from({ length: 0 })` starts no lane and Promise.all resolves to an empty finish list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (concurrency === 0) return [];
    // ```
    if concurrency == 0 {
        return Ok(Vec::new());
    }
    // What: Build the shared claims map and staging queue.
    // Why: All lanes must see the same in-flight claims and serialize staging turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claims = new Map();
    // const staging = { tail: Promise.resolve() };
    // ```
    let shared_claims: Mutex<BTreeMap<String, TracePathClaim>> = Mutex::new(BTreeMap::new());
    let staging: StagingQueue = StagingQueue::new();
    // What: Wrap the caller's mutable ledger behind an async mutex.
    // Why: Each lane records writes,
    //  auxiliaries,
    //  attempts and staged paths without blocking process waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // single event loop serializes ledger mutations
    // ```
    let shared_ledger: Mutex<&mut WorkloadLedger> = Mutex::new(ledger);
    // What: Prepare the shared cursor and completion-ordered result list.
    // Why: Lanes take plan indices atomically and push their records after settlement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cursor = { next: 0 };
    // const finished = [];
    // ```
    let cursor: AtomicUsize = AtomicUsize::new(0);
    let finished: Mutex<Vec<AttemptRecord>> = Mutex::new(Vec::new());
    // What: Build one lane future per requested concurrency slot.
    // Why: `Array.from({ length: concurrency }, lane)` starts all lanes in parallel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lanes = Array.from({ length: concurrency }, lane);
    // ```
    let mut lanes = Vec::with_capacity(concurrency);
    for _ in 0..concurrency {
        lanes.push(run_lane(
            process,
            repository,
            &shared_ledger,
            &shared_claims,
            &staging,
            random,
            operations,
            &cursor,
            &finished,
            connection,
        ));
    }
    // What: Poll all lane futures together and collect their completion results.
    // Why: `Promise.all` waits for every lane in the input lane order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const results = await Promise.all(lanes);
    // ```
    let results = join_in_order(lanes).await;
    // What: Propagate the first lane error in lane order.
    // Why: A rejected lane rejects the return value after all lane futures have been polled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const result of results) if (result instanceof Error) throw result;
    // ```
    for result in results {
        result?;
    }
    // What: Return the accumulated finished attempts in completion order.
    // Why: The scenario expectation judges exactly these records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finished;
    // ```
    return Ok(finished.into_inner());
}
