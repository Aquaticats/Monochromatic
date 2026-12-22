//! What:
//!  The standard commit workloads ported from
//!  `scenario-baseline-commit-fixture.ts` and
//!  `scenario-concurrent-paths-fixture.ts`.
//! Why:
//!  The concurrent scenario runner needs the exact repository options and
//!  seeded workload behavior of the baseline commit and concurrent path scenarios,
//!  with unknown names rejected instead of silently doing nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { BASELINE_COMMIT_SCENARIOS } from './scenario-baseline-commit-fixture.ts';
//! import { CONCURRENT_PATH_SCENARIOS, MAX_JITTER_MS } from './scenario-concurrent-paths-fixture.ts';
//! ```

/// Import the typed scenario context and expectation list shared by workloads.
/// What:
///     `ScenarioContext` carries repository,
///     ledger,
///     random,
///     trace and Git version;
///     `Expectations` is the runner's list of expectation observations.
/// Why:
///     The public workload entry uses the same context and result types as the scenario runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the live scenario repository record.
/// What:
///     `ScenarioRepository` owns the worktree paths and environments a scenario workload addresses.
/// Why:
///     The public entry receives the concrete live repository record the lifecycle creates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the repository option records.
/// What:
///     `RepositoryOptions` is the complete setup option record and `RepositoryOverrides`
///     carries only fields that differ from the helper defaults.
/// Why:
///     `repository_options` builds complete options for each scenario name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-model-fixture.ts';
/// import type { RepositoryOverrides } from './scenario-helper-fixture.ts';
/// ```
use crate::concurrent_repository_model::RepositoryOptions;
/// Import the worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts wrapper and real-Git processes for workload attempts.
/// Why:
///     The public entry delegates every process to the supplied boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the seeded random source.
/// What:
///     `SeededRandom` makes the repository options and workload decisions deterministic for one seed.
/// Why:
///     Repository seed files and each scenario's random draws must replay the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the option helpers reused from the merged scenario-helper port.
/// What:
///     `seed_texts` synthesizes seeded file bytes,
/// `repository_options` applies defaults and `worker_paths` names worker files.
/// Why:
///     The port must reuse the existing helpers instead of duplicating their rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, seedTexts, workerPaths } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as build_repository_options,
    seed_texts,
};
/// Import the merged worker plan helper.
/// What:
///     `disjoint_plans` builds one explicit-path plan per worker file.
/// Why:
///     The concurrent disjoint-path scenario draws its worker count and commits those plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::disjoint_plans;
/// Import the merged disjoint worker execution helper.
/// What:
///     `run_disjoint_workers` rewrites files,
///     starts jittered workers and awaits their finished attempt records.
/// Why:
///     The concurrent disjoint-path workload delegates its behavior to this shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runDisjointWorkers } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::run_disjoint_workers;
/// Import the repository option worker file helper for seed paths.
/// What:
///     `worker_paths` returns generated `w-<index>.txt` repository paths.
/// Why:
///     The disjoint-path scenario seeds exactly the worker paths its options name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workerPaths } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::worker_paths;
/// Import the merged expectation helpers.
/// What:
///     `ALL_COMMITS_SUCCEED_NAME`,
/// `all_succeeded` and `landed_or_conflicted` build the expectations workloads return.
/// Why:
///     Baseline and disjoint scenarios require every commit to succeed,
///     while concurrent trace replay also accepts reported accepted outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded, landedOrConflicted } from './scenario-expectation-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// What:
///  Declare the process command adapter and connection integration trait.
/// Why:
///  Trace seeding needs a repository command runner over the worker process boundary,
///  and trace execution needs a typed connection-observation seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command and connection adapters
/// ```
#[path = "workload_standard_commits_connection.rs"]
mod connection;
/// What:
///  Declare the shared explicit attempt starter.
/// Why:
///  Baseline and trace workloads start explicit commits with the same empty environment and arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startAttempt({ ...context, label, paths, mode: 'explicit' });
/// ```
#[path = "workload_standard_commits_attempt.rs"]
mod attempt;
/// What:
///  Declare the baseline commit workloads.
/// Why:
///  Explicit-path and index commits live together as the baseline commit family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // baseline-explicit-commit and baseline-index-commit
/// ```
#[path = "workload_standard_commits_baseline.rs"]
mod baseline;
/// What:
///  Declare the trace claim signals and operation claim planner.
/// Why:
///  Trace execution needs reusable claim signaling and blocker decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PathClaim, claims map and blockerOf
/// ```
#[path = "workload_standard_commits_trace_claims.rs"]
mod trace_claims;
/// What:
///  Declare the trace operation executor.
/// Why:
///  Both trace workloads apply planned operations through the existing worker interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runTraceOperations
/// ```
#[path = "workload_standard_commits_trace_execution.rs"]
mod trace_execution;
/// What:
///  Declare the concurrent trace runner over bounded lanes.
/// Why:
///  Trace execution serves both sequential and in-flight bounded replay modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // bounded lane concurrency and join
/// ```
#[path = "workload_standard_commits_trace_runner.rs"]
mod trace_runner;
/// What:
///  Declare the two trace-driven scenario workloads.
/// Why:
///  They share window selection,
///  trace conversion and seed path preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // baseline-trace-sequential and concurrent-trace-replay
/// ```
#[path = "workload_standard_commits_trace_scenarios.rs"]
mod trace_scenarios;

/// Re-export the connection observation integration trait and refusal type.
/// What:
///     `RunningConnectionWait` is the typed seam for observing a wrapper socket,
///     and `UnavailableRunningConnection` reports the missing running-process number reader.
/// Why:
///     Integration code can supply a correct observer without changing workload dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RunningConnectionWait, UnavailableRunningConnection } from './client-connection-fixture.ts';
/// ```
pub use self::connection::{
    RunningConnectionWait,
    UnavailableRunningConnection,
};
/// Re-export the trace operation runner for callers that own a connection observer.
/// What:
///     `run_trace_operations` executes planned trace operations with bounded in-flight lanes.
/// Why:
///     The integration point stays usable outside the named scenario entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { runTraceOperations } from './trace-execution-fixture.ts';
/// ```
pub use self::trace_runner::run_trace_operations;

/// What:
///  Largest worker start offset in milliseconds.
/// Why:
///  Both the disjoint-path workload and other scenario modules reuse this exact jitter bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_JITTER_MS = 40;
/// ```
pub const MAX_JITTER_MS: f64 = 40.0;

/// What:
///  Trace window length for baseline sequential replay.
/// Why:
///  The baseline trace scenario replays exactly twelve consecutive eligible trace commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASELINE_TRACE_COMMITS = 12;
/// ```
const BASELINE_TRACE_COMMITS: f64 = 12.0;
/// What:
///  Trace window length for concurrent trace replay.
/// Why:
///  The concurrent trace scenario replays sixteen consecutive eligible trace commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONCURRENT_TRACE_COMMITS = 16;
/// ```
const CONCURRENT_TRACE_COMMITS: f64 = 16.0;
/// What:
///  In-flight bound for concurrent trace replay.
/// Why:
///  The scenario allows four trace operations in flight at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACE_CONCURRENCY = 4;
/// ```
const TRACE_CONCURRENCY: usize = 4;
/// What:
///  In-flight bound for sequential trace replay.
/// Why:
///  The baseline trace scenario runs one operation at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASELINE_TRACE_CONCURRENCY = 1;
/// ```
const BASELINE_TRACE_CONCURRENCY: usize = 1;
/// What:
///  Text size of files the baseline commits write.
/// Why:
///  The added file and rewritten index files use this target byte size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 400;
/// ```
const FILE_BYTES: f64 = 400.0;
/// What:
///  Smallest worker count the disjoint-path scenario draws.
/// Why:
///  The scenario draws its worker count inclusively from four through eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_RANGE = { min: 4, max: 8 } as const;
/// ```
const WORKER_RANGE_MIN: f64 = 4.0;
/// What:
///  Largest worker count and seeded worker path count.
/// Why:
///  Repository options seed all eight worker paths even when a run draws fewer workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_RANGE_MAX = 8;
/// ```
const WORKER_RANGE_MAX: f64 = 8.0;
/// What:
///  Single seed path both trace scenarios start from.
/// Why:
///  Their repository options seed `README.txt` before the replay window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// paths: ['README.txt']
/// ```
const TRACE_SEED_README_PATH: &str = "README.txt";

/// What:
///  Build complete repository options for one named workload scenario.
/// Why:
///  The runner asks for repository setup options before creating a scenario repository,
///  and unknown names must be refused rather than given empty options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random.fork('repository'))
/// ```
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Choose the exact seed path list each scenario's repository function passes to seedTexts.
    // Why: Seed bytes depend on both path text and order,
    //  so the list must match the assigned TypeScript scenario definition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = { 'baseline-explicit-commit': ['modified.txt', 'gone.txt'], ... }[name];
    // ```
    let paths: Vec<String> = match name {
        "baseline-explicit-commit" => vec![
            String::from("modified.txt"),
            String::from("gone.txt"),
        ],
        "baseline-index-commit" => vec![
            String::from("one.txt"),
            String::from("two.txt"),
            String::from("tail.txt"),
        ],
        "baseline-trace-sequential" => vec![String::from(TRACE_SEED_README_PATH)],
        "concurrent-disjoint-paths" => worker_paths("w", WORKER_RANGE_MAX),
        "concurrent-trace-replay" => vec![String::from(TRACE_SEED_README_PATH)],
        other => return Err(format!("unknown workload scenario: {other}")),
    };
    // What: Synthesize one seeded file per path with the existing seedTexts implementation.
    // Why: The exact fork label and 1,200-byte target size must stay shared with the TypeScript helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files = match seed_texts(random, paths.as_slice()) {
        Ok(files) => files,
        Err(error) => return Err(error.to_string()),
    };
    // What: Apply the scenario helper defaults for every omitted repository override.
    // Why: Every assigned scenario uses the default main worktree,
    //  no hooks,
    //  no signing and no migration or editor behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles });
    // ```
    let overrides = RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files,
    };
    return Ok(build_repository_options(overrides));
}

/// What:
///  Run one named workload scenario through the worker boundary.
/// Why:
///  This is the catalog runtime's workload entry and it refuses names outside the assigned group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run({ repository, ledger, random, trace, gitVersion });
/// ```
pub async fn run(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    // What: Use the unavailable connection observer for the exact public entry.
    // Why: The current worker trait has no process-number reader,
    //  so trace scenarios report a typed missing prerequisite instead of faking a connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWithConnection(name, context, process, unavailableConnection);
    // ```
    return run_with_connection(
        name,
        context,
        process,
        &UnavailableRunningConnection,
    )
    .await;
}

/// What:
///  Run one named workload scenario with an explicit service connection observer.
/// Why:
///  Trace replay waits for the wrapper's connection at a typed seam,
///  so integration can supply a correct observer while the default entry reports its absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run({ repository, ledger, random, trace, gitVersion });
/// ```
pub async fn run_with_connection(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    connection: &dyn RunningConnectionWait,
) -> Result<Expectations, String> {
    // What: Split the scenario context into the fields each workload helper borrows.
    // Why: The helpers take separate repository,
    //  ledger,
    //  random and trace references like the TypeScript context properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { repository, ledger, random, trace } = context;
    // ```
    let ScenarioContext {
        repository,
        ledger,
        random,
        trace,
        git_version: _git_version,
    } = context;
    // What: Dispatch by the exact assigned scenario name.
    // Why: A name outside this group is refused rather than returning a recorded success row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { ... default: throw new Error(`unknown workload scenario: ${name}`); }
    // ```
    return match name {
        "baseline-explicit-commit" => {
            baseline::run_explicit_commit(
                process,
                repository,
                ledger,
                random,
            )
            .await
        }
        "baseline-index-commit" => {
            baseline::run_index_commit(
                process,
                repository,
                ledger,
                random,
            )
            .await
        }
        "baseline-trace-sequential" => {
            trace_scenarios::run_baseline_trace_sequential(
                process,
                repository,
                ledger,
                random,
                trace,
                connection,
            )
            .await
        }
        "concurrent-disjoint-paths" => {
            run_concurrent_disjoint_paths(
                process,
                repository,
                ledger,
                random,
            )
            .await
        }
        "concurrent-trace-replay" => {
            trace_scenarios::run_concurrent_trace_replay(
                process,
                repository,
                ledger,
                random,
                trace,
                connection,
            )
            .await
        }
        other => Err(format!("unknown workload scenario: {other}")),
    };
}

/// What:
///  Run the concurrent disjoint-path scenario.
/// Why:
///  The scenario draws one worker count and then delegates rewrites,
///  jittered starts and settlement to the shared disjoint worker helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = await runDisjointWorkers({
///   context, plans: disjointPlans(context.random.integer({ min: 4, max: 8 })),
///   maxJitterMs: MAX_JITTER_MS,
/// });
/// return [allSucceeded({ name: 'all-commits-succeed', attempts })];
/// ```
async fn run_concurrent_disjoint_paths(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &mut SeededRandom,
) -> Result<Expectations, String> {
    // What: Draw the worker count from the inclusive seeded range before building plans.
    // Why: This draw advances the scenario source once and determines how many plans exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = context.random.integer({ min: 4, max: 8 });
    // ```
    let drawn_count: i64 = match random.integer(WORKER_RANGE_MIN, WORKER_RANGE_MAX) {
        Ok(value) => value,
        Err(error) => return Err(error.to_string()),
    };
    // What: Build one labelled single-path plan per worker.
    // Why: Plans are labelled w0 through w<count-1> over w-<index>.txt paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(count);
    // ```
    let plans = disjoint_plans(drawn_count as f64);
    // What: Rewrite the disaggregated files and run the workers through the shared helper.
    // Why: The shared helper preserves seeded rewrites,
    //  jitter offsets and attempt settlement semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await runDisjointWorkers({ context, plans, maxJitterMs: MAX_JITTER_MS });
    // ```
    let attempts = match run_disjoint_workers(
        process,
        repository,
        &*random,
        ledger,
        plans.as_slice(),
        MAX_JITTER_MS,
    )
    .await
    {
        Ok(records) => records,
        Err(error) => return Err(error.to_string()),
    };
    // What: Return the every-commit-succeeded expectation record.
    // Why: The disjoint scenario accepts no non-zero attempt exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts })];
    // ```
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
///  Captured fixture controls for repository options and workload behavior.
/// Why:
///  Kept in a sidecar test file as the repository's Rust test layout requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see the workload_standard_commits test modules
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_tests.rs"]
mod tests;

/// What:
///  Captured workload state and rejection controls.
/// Why:
///  The full fixture replay compares expectations,
///  ledger records,
///  final files and invocations for every assigned scenario and owner seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // captured workload state replay
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_fixture_tests.rs"]
mod fixture_tests;

/// What:
///  Captured rejection workload controls.
/// Why:
///  Rejected rows replay their filesystem or process failure setup and check partial state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // captured rejection rows replay
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_rejection_tests.rs"]
mod rejection_tests;

/// What:
///  Live TypeScript report comparisons for the assigned scenarios.
/// Why:
///  Existing suite reports preserve live verdicts,
///  workload prefixes and accepted exits across the owner seeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // compare captured workload rows with current-service reports
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_live_report_tests.rs"]
mod live_report_tests;

/// What:
///  Expectation controls for conflicting wrapper exits.
/// Why:
///  Zero-exit-only workloads and landed-or-conflicted replay accept different outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // allSucceeded versus landedOrConflicted controls
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_expectation_tests.rs"]
mod expectation_tests;

/// What:
///  Native trace adapter concurrency controls.
/// Why:
///  Staging serialization,
///  concurrent lanes and claim wait decisions are verified with sterile native stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // trace-replay.unit.test.ts runTraceOperations controls
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_trace_tests.rs"]
mod trace_tests;

/// What:
///  Native trace claim and connection prerequisite controls.
/// Why:
///  Claim waits and the integration seam are verified without a live service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // claim wait controls
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_trace_claim_tests.rs"]
mod trace_claim_tests;

/// What:
///  Shared helpers for native trace adapter controls.
/// Why:
///  Staging and claim tests build the same operations,
///  layouts and bounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // trace test helpers
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_trace_test_support.rs"]
mod trace_test_support;

/// What:
///  Test-only typed readers and native stand-ins for workload controls.
/// Why:
///  Multiple test modules share the fixture reading and fake process behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test helpers for fixtures/workload-standard-commits
/// ```
#[cfg(test)]
#[path = "workload_standard_commits_test_support.rs"]
pub(crate) mod test_support;
