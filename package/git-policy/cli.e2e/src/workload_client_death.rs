//! What:
//!  The client death and lock-gc concurrent commit scenario workloads.
//! Why:
//!  These five SIGKILL scenarios and two repository interference scenarios
//!  need seeded repository options and typed workload execution through the existing worker,
//!  barrier,
//!  landing-kill,
//!  queue and ledger APIs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SIGKILL_SCENARIOS } from './scenario-sigkill-fixture.ts';
//! import { LOCK_GC_SCENARIOS } from './scenario-lock-gc-fixture.ts';
//! ```

/// Import the scenario context and expectation types.
/// What:
///     `ScenarioContext` holds the repository,
///     ledger,
///     seeded random and Git version,
///     and `Expectations` is the returned expectation list.
/// Why:
///     Both entry points are consumed by the concurrent catalog lifecycle runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations, ScenarioContext } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import schema option and repository records.
/// What:
///     `RepositoryOptions` is the returned setup shape and `ScenarioRepository` is the live checkout.
/// Why:
///     Repository option capture and workload runs use the shared model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
};
/// Import the seeded random source.
/// What:
///     `SeededRandom` is the scenario's deterministic generator.
/// Why:
///     The caller passes the repository fork for options and the workload fork for run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts workers and runs checked queries.
/// Why:
///     Workloads never start a program outside this typed seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './process-fixture.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import queued attempt launcher contract.
/// What:
///     `QueuedAttemptLauncher` starts a queued attempt and reports whether it connected.
/// Why:
///     The queued and gc workload steps delegate those operations to the supplied launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface QueueLauncher { startAttempt(...); waitForConnection(...); }
/// ```
use crate::concurrent_catalog_scenario_queue::QueuedAttemptLauncher;
/// Import repository option helpers.
/// What:
///     `RepositoryOverrides`,
/// `seed_texts` and `repository_options` build seeded option records.
/// Why:
///     Every assigned scenario synthesizes its files through the shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTexts, repositoryOptions } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as build_repository_options,
    seed_texts,
};

/// Import the scenario name and path table.
/// What:
///     `after_commit_records`,
/// `repository_paths` and `scenario_of` map names to their typed inputs.
/// Why:
///     Option capture and dispatch share one exact name check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario definitions from scenario-sigkill and scenario-lock-gc fixtures
/// ```
#[path = "workload_client_death_scenarios.rs"]
mod scenarios;
/// Import the kill point types and helpers.
/// What:
///     `KillPoint`,
/// `VictimOutcome`,
/// `OUTCOMES`,
/// `victim_outcome` and `reach_point` implement the SIGKILL points.
/// Why:
///     The kill scenarios and fixture controls share these exported decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reachPoint, victimOutcome } from './scenario-sigkill-fixture-the-kill-points.ts';
/// ```
#[path = "workload_client_death_kill_points.rs"]
mod kill_points;
/// Import the kill-and-recover workload.
/// What:
///     `run_kill_scenario` runs one of the five SIGKILL scenarios for its point.
/// Why:
///     The entry dispatch calls one shared implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // killAndRecover from scenario-sigkill-fixture-the-kill-scenarios.ts
/// ```
#[path = "workload_client_death_kill_scenarios.rs"]
mod kill_scenarios;
/// Import the lock and gc workloads.
/// What:
///     `run_foreign_index_lock_holder` and `run_gc_prune` implement the two lock-gc scenarios.
/// Why:
///     The entry dispatch sends their names to those typed functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // foreignLock and gcPrune from scenario-lock-gc-fixture.ts
/// ```
#[path = "workload_client_death_lock_gc.rs"]
mod lock_gc;
/// Import the queued attempt wrapper.
/// What:
///     `ClientDeathQueuedAttempt` carries the started attempt through `start_queued`.
/// Why:
///     The extra launcher parameter names this started type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueuedAttempt = { attempt: StartedAttempt; queued: boolean };
/// ```
#[path = "workload_client_death_queue.rs"]
mod queue;
/// Import the service control boundary.
/// What:
///     `ClientDeathService` exposes stall and resume to the workload.
/// Why:
///     The live suite passes its service handle and controls pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioService = { stall(): void; resume(): void };
/// ```
#[path = "workload_client_death_service.rs"]
mod service;
/// Import the real-Git runner over the process boundary.
/// What:
///     `ProcessRealGitRunner` implements the `RunningRealGit` read seam.
/// Why:
///     The landed commit lookup uses the workload's injected process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (target, args, cwd) => runChecked({ command: target.realGit, ... }) };
/// ```
#[path = "workload_client_death_git_runner.rs"]
mod git_runner;

/// Re-export the kill point table and outcome helper.
/// What:
///     `KillPoint`,
/// `VictimOutcome`,
/// `OUTCOMES` and `victim_outcome` are the ported kill-point API.
/// Why:
///     Tests and the coordinator can check allowed outcomes without reaching into a private module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OUTCOMES, victimOutcome } from './scenario-sigkill-fixture-the-kill-points.ts';
/// ```
pub use kill_points::{
    KillPoint,
    OUTCOMES,
    VictimOutcome,
    victim_outcome,
};
/// Re-export the queued attempt wrapper.
/// What:
///     `ClientDeathQueuedAttempt` is the `QueuedAttemptLauncher::Started` type of `run`.
/// Why:
///     A live queue adapter must name the wrapper it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { QueuedAttempt };
/// ```
pub use queue::ClientDeathQueuedAttempt;
/// Re-export the service control boundary.
/// What:
///     `ClientDeathService` is the service handle type the workload takes.
/// Why:
///     The coordinator passes the live service through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ScenarioService };
/// ```
pub use service::ClientDeathService;

/// What:
///  Build repository options for one assigned scenario name.
/// Why:
///  The lifecycle calls this with the scenario's `repository` generator fork,
///  as the TypeScript definition.repository receives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random.fork('repository'))
/// ```
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Resolve the exact assigned scenario name.
    // Why: Unknown names shared with other modules must fail instead of receiving defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = scenarioOf(name);
    // ```
    let scenario = scenarios::scenario_of(name)?;
    // What: Get the ordered repository seed paths for that scenario.
    // Why: Seed bytes are forked by path in this exact order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = repositoryPaths(scenario);
    // ```
    let paths: Vec<String> = scenarios::repository_paths(scenario);
    // What: Synthesize every seed file from the repository generator.
    // Why: Parent random state is not advanced and each path gets its own content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files = seed_texts(random, paths.as_slice())
        .map_err(|error| return error.message().to_owned())?;
    // What: Build complete options with the scenario's record flag and defaults.
    // Why: Main worktree,
    // no hooks,
    // no hook events and unsigned commits match the TypeScript helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles, ...(scenario.afterCommitRecords === undefined ? {} : { afterCommitRecords: true }) });
    // ```
    return Ok(build_repository_options(RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: scenarios::after_commit_records(scenario),
        seed_files,
    }));
}

/// What:
///  Run one assigned scenario workload.
/// Why:
///  The lifecycle passes the workload generator fork,
///  the live repository,
///  the worker process boundary,
///  the live queue adapter and the shared jitter bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.run({ repository, ledger, random: random.fork('workload'), trace, gitVersion })
/// ```
pub async fn run<L>(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &dyn ClientDeathService,
    launcher: &L,
    max_jitter_ms: f64,
) -> Result<Expectations, String>
where
    L: QueuedAttemptLauncher<Context = ScenarioRepository, Started = ClientDeathQueuedAttempt>,
{
    // What: Resolve the exact assigned scenario name before any process action.
    // Why: An unknown name must leave the ledger and repository untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = scenarioOf(name);
    // ```
    let scenario = scenarios::scenario_of(name)?;
    // What: Unpack the scenario context fields the workloads use.
    // Why: The workload borrows repository,
    // ledger and random for the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { repository, ledger, random } = context;
    // ```
    let ScenarioContext {
        repository,
        ledger,
        random,
        ..
    } = context;
    // What: Dispatch to the typed workload for this scenario shape.
    // Why: Each shared implementation preserves the TypeScript steps for its scenario family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (scenario.kind) { ... }
    // ```
    return match scenario {
        scenarios::ClientDeathScenario::Sigkill(point) => {
            kill_scenarios::run_kill_scenario(
                point,
                repository,
                ledger,
                random,
                process,
                service,
                launcher,
            )
            .await
        }
        scenarios::ClientDeathScenario::ForeignLock => {
            lock_gc::run_foreign_index_lock_holder(
                repository,
                ledger,
                random,
                process,
                max_jitter_ms,
            )
            .await
        }
        scenarios::ClientDeathScenario::GcPrune => {
            lock_gc::run_gc_prune(repository, ledger, random, process, service, launcher)
                .await
        }
    };
}
