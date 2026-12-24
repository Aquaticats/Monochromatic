//! What:
//!  The foreign index-lock holder and gc-prune-during-commits scenario workloads.
//! Why:
//!  Repository-wide interference is injected while explicit-path agents and queued commits run,
//!  and each interfered attempt must succeed or report its allowed outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { LOCK_GC_SCENARIOS } from './scenario-lock-gc-fixture.ts';
//! ```

/// Import kill-point helpers for seeded writes and marker waits.
use super::kill_points::{
    reached_at,
    write_seeded,
};
/// Import scenario input plans.
use super::scenarios::bystander_plans;
/// Import the service control boundary.
use super::service::ClientDeathService;
/// Import expectation observation records.
use crate::commit_invariants_observation::ExpectationObservation;
/// Import expectation builders and outcome predicates.
use crate::concurrent_catalog_scenario_outcome::{
    all_succeeded,
    is_pruned_before_landing,
};
/// Import queued helpers.
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttempt,
    QueuedAttemptLauncher,
    queued_expectation,
    start_queued,
};
/// Import scenario expectations.
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import barrier release and marker helpers.
use crate::concurrent_leftovers_barrier::{
    MarkerWait,
    release_at,
};
/// Import attempt record type.
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import repository record.
use crate::concurrent_repository_model::ScenarioRepository;
/// Import worker launch and finish helpers.
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    run_wrapper,
};
/// What:
/// `start_foreign_commit` starts a commit made by another tool that does not go through the wrapper.
/// Why:
/// the foreign `index.lock` holder case needs a real competing commit beside the wrapper's own attempt.
use crate::concurrent_worker_foreign_commit::start_foreign_commit;
/// Import worker process boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `finish_all` waits for every started commit to settle,
/// `rewrite_paths` writes each worker's seeded file bytes,
/// and `start_workers` starts the shared plans.
/// Why:
/// the lock and gc cases run their bystander workers through the same plan helpers every other workload uses.
use crate::scenario_worker_plans_workers::{
    finish_all,
    rewrite_paths,
    start_workers,
};
/// Import seeded random source.
use crate::seeded_random::SeededRandom;

/// What:
///  How long the foreign holder keeps `index.lock` after bystanders start,
///  in milliseconds.
/// Why:
///  The TypeScript scenario sleeps this exact interval before releasing the editor barrier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOREIGN_HOLD_MS = 1_500;
/// ```
const FOREIGN_HOLD_MS: u64 = 1_500;

/// What:
///  Text size of the held commit's file,
///  large enough to be a distinct loose object.
/// Why:
///  The gc scenario commits a large held file beside the smaller bystander files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_BYTES = 2_000;
/// ```
const HELD_BYTES: f64 = 2_000.0;

/// What:
///  Text size of other written files.
/// Why:
///  The foreign holder's file matches the TypeScript `FILE_BYTES` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 300;
/// ```
const FILE_BYTES: f64 = 300.0;

/// What:
///  Run the foreign `index.lock` holder scenario.
/// Why:
///  Real Git holds `index.lock` through its editor while three wrapper agents commit and then succeed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// foreignLock.run(context)
/// ```
pub(crate) async fn run_foreign_index_lock_holder(
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &mut SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    // What: Write the foreign holder's seeded worktree file.
    // Why: The foreign commit stages it with `commit --all`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'foreign.txt', bytes: synthesizeText({ random: context.random.fork('foreign'), size: 300 }) });
    // ```
    write_seeded(
        repository,
        ledger,
        random,
        "foreign.txt",
        "foreign",
        FILE_BYTES,
    )
    .await?;
    // What: Start the foreign real-Git commit with lockfile PID evidence.
    // Why: Its editor holds `index.lock` until the scenario releases it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const foreign = await startForeignCommit({ ...context, label: 'foreign', paths: ['foreign.txt'], lockfilePid: true });
    // ```
    let foreign_paths = vec![String::from("foreign.txt")];
    let foreign = start_foreign_commit(
        process,
        repository,
        "foreign",
        foreign_paths.as_slice(),
        true,
    )
    .await?;
    // What: Wait for the foreign editor marker while watching settlement.
    // Why: The marker proves the lock is held and the bystanders run against it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const editor = await reached({ repository, token: foreign.token, running: foreign.running, event: 'editor' });
    // ```
    let editor: MarkerWait =
        reached_at(repository, foreign.token(), "editor", foreign.running()).await?;
    // What: Build the three disjoint bystander plans.
    // Why: Each bystander owns one `w-<index>.txt` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(3);
    // ```
    let plans = bystander_plans();
    // What: Rewrite every planned path with fresh seeded bytes.
    // Why: Each bystander commit captures its own file content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewritePaths({ context, plans });
    // ```
    rewrite_paths(repository, ledger, random, plans.as_slice())
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Start the bystanders at seeded offsets while the lock is held.
    // Why: Concurrent starts overlap the foreign holder's lock window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bystanders = await startWorkers({ context, plans, maxJitterMs: MAX_JITTER_MS });
    // ```
    let bystanders = start_workers(process, repository, random, plans.as_slice(), max_jitter_ms)
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Hold the lock for the TypeScript fixed duration.
    // Why: Every bystander must start while `index.lock` is still held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await sleep(FOREIGN_HOLD_MS);
    // ```
    tokio::time::sleep(std::time::Duration::from_millis(FOREIGN_HOLD_MS)).await;
    // What: Release the foreign editor barrier.
    // Why: The foreign commit can then finish and release `index.lock`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releaseAt({ repository, token: foreign.token, event: 'editor' });
    // ```
    release_at(repository.marker_dir.as_path(), foreign.token(), "editor").await?;
    // What: Settle the bystanders and the foreign holder together.
    // Why: The returned records keep bystander plan order followed by foreign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = await finishAll([...bystanders, foreign]);
    // ```
    let mut attempts = bystanders;
    attempts.push(foreign);
    let finished = finish_all(attempts.as_slice(), ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Build the two scenario expectations in report order.
    // Why: The holder must have reached its marker and every commit must exit zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   { name: 'foreign-holder-started', holds: editor === 'marker', detail: `editor wait ended with ${editor}` },
    //   allSucceeded({ name: 'all-commits-succeed', attempts: finished }),
    // ];
    // ```
    return Ok(vec![
        ExpectationObservation {
            name: String::from("foreign-holder-started"),
            holds: editor == MarkerWait::Marker,
            detail: format!("editor wait ended with {}", editor.as_str()),
        },
        all_succeeded("all-commits-succeed", finished.as_slice()),
    ]);
}

/// What:
///  Run the `gc --prune=now` during queued commits scenario.
/// Why:
///  A prune runs while one large and three other prepared commits wait at a frozen service,
///  and each must land or report the prune.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gcPrune.run(context)
/// ```
pub(crate) async fn run_gc_prune<L, S>(
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &mut SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    launcher: &L,
) -> Result<Expectations, String>
where
    L: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
    S: ClientDeathService + ?Sized,
{
    // What: Write the held commit's large seeded file.
    // Why: The held blob is a distinct loose object for the prune to act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'held.txt', bytes: synthesizeText({ random: context.random.fork('held'), size: 2000 }) });
    // ```
    write_seeded(repository, ledger, random, "held.txt", "held", HELD_BYTES).await?;
    // What: Build the three bystander plans.
    // Why: The other prepared commits use disjoint worker paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(3);
    // ```
    let plans = bystander_plans();
    // What: Rewrite every planned path with fresh seeded bytes.
    // Why: Each queued commit captures its own rewritten content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewritePaths({ context, plans });
    // ```
    rewrite_paths(repository, ledger, random, plans.as_slice())
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Freeze the service before starting any prepared commit.
    // Why: The clients must connect and wait so `gc` runs while their content is prepared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.repository.service.stall();
    // ```
    service.stall()?;
    // What: Start the held commit at the frozen service.
    // Why: Its large blob is the first prepared content the prune can remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = await startQueued({ context, label: 'held', paths: ['held.txt'] });
    // ```
    let held_paths = vec![String::from("held.txt")];
    let held = start_queued(launcher, repository, "held", held_paths.as_slice(), None).await?;
    // What: Collect all queued attempts in held-then-plan order.
    // Why: One queued expectation lists every attempt that did not connect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queued = [held, ...await Promise.all(plans.map(plan => startQueued({ context, label: plan.label, paths: plan.paths })))];
    // ```
    let mut queued: Vec<QueuedAttempt<StartedAttempt>> = Vec::with_capacity(plans.len() + 1);
    queued.push(held);
    let (first, second, third) = match plans.as_slice() {
        [first, second, third] => tokio::join!(
            start_queued(
                launcher,
                repository,
                first.label.as_str(),
                first.paths.as_slice(),
                None
            ),
            start_queued(
                launcher,
                repository,
                second.label.as_str(),
                second.paths.as_slice(),
                None
            ),
            start_queued(
                launcher,
                repository,
                third.label.as_str(),
                third.paths.as_slice(),
                None
            ),
        ),
        _ => {
            return Err(format!(
                "expected {} bystander plans",
                super::scenarios::BYSTANDERS
            ));
        }
    };
    queued.push(first?);
    queued.push(second?);
    queued.push(third?);
    // What: Build the queued-in-order expectation from all four attempts.
    // Why: The expectation is pure over the connection verdicts already observed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queuedRecord = queuedExpectation(queued);
    // ```
    let queued_record: ExpectationObservation = queued_expectation(queued.as_slice());
    // What: Run `gc --quiet --prune=now` through the wrapper while the service is frozen.
    // Why: This is the repository-wide interference the scenario exercises.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWrapper({ ...context, label: 'gc --prune=now', args: ['gc', '--quiet', '--prune=now'], mustSucceed: true });
    // ```
    let gc_arguments = vec![
        String::from("gc"),
        String::from("--quiet"),
        String::from("--prune=now"),
    ];
    let _gc = run_wrapper(
        process,
        repository,
        ledger,
        "gc --prune=now",
        gc_arguments.as_slice(),
        true,
    )
    .await?;
    // What: Resume the service so the prepared commits can land or report the prune.
    // Why: The frozen service held every queued request until this point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.repository.service.resume();
    // ```
    service.resume()?;
    // What: Extract the started attempts in queued order.
    // Why: The records returned by settlement keep this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = queued.map(entry => entry.attempt);
    // ```
    let attempts: Vec<crate::concurrent_worker_attempt_launch::StartedAttempt> = queued
        .into_iter()
        .map(|entry| return entry.attempt)
        .collect();
    // What: Settle every queued attempt and record it in the ledger.
    // Why: Each commit must land or report why it could not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = await finishAll(attempts);
    // ```
    let finished = finish_all(attempts.as_slice(), ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Drop attempts that ended by reporting the prune.
    // Why: A prune that removes prepared content is an accepted outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notPruned = finished.filter(attempt => !isPrunedBeforeLanding(attempt));
    // ```
    let not_pruned: Vec<AttemptRecord> = finished
        .iter()
        .filter(|attempt| return !is_pruned_before_landing(attempt))
        .cloned()
        .collect();
    // What: Return the queued and landed-or-pruned expectations.
    // Why: The invariant checker then judges fsck and landed bytes after the scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [queuedRecord, allSucceeded({ name: 'landed-or-reported-pruned', attempts: notPruned })];
    // ```
    return Ok(vec![
        queued_record,
        all_succeeded("landed-or-reported-pruned", not_pruned.as_slice()),
    ]);
}
