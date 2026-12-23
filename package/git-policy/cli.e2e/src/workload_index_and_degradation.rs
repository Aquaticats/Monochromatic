//! What:
//!  Repository options and workloads for the interleaved index writers and replay degradation scenarios.
//! Why:
//!  The concurrent suite dispatches these three TypeScript scenarios by name through
//!  one Rust module that keeps their seeded decisions,
//!  writes,
//!  Git invocations and expectations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-index-writer-fixture.ts' and './scenario-replay-degradation-fixture.ts'
//! ```

/// Import the scenario expectations and context records.
/// What:
///     `Expectations` is the list of named expectation records and `ScenarioContext` carries the live repository,
///     ledger,
///     seeded source and trace.
/// Why:
///     The public workload signature takes the shared context shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations, ScenarioContext } from './scenario-model-fixture';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import repository option types and defaults.
/// What:
///     `RepositoryOptions` is the typed option record and `RepositoryOverrides` supplies only non-default fields.
/// Why:
///     Scenario repository setup needs the complete option record with seed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-model-fixture';
/// import { repositoryOptions } from './scenario-helper-fixture';
/// ```
use crate::concurrent_repository_model::RepositoryOptions;
/// Import the ready scenario repository record.
/// What:
///     `ScenarioRepository` owns the worktree,
///     marker directory,
///     Git programs,
///     environments and options a workload reads.
/// Why:
///     The public functions take the concrete repository record of the live suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the typed worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts wrapper and real-Git commands and answers checked queries.
/// Why:
///     Workloads receive production supervision or a sterile stand-in through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
///     `repository_options` builds the complete option record from override fields plus the helper defaults,
/// imported as `build_repository_options` because this module has a same-named public function.
/// Why:
///     this module's own `repository_options` calls it to fill the defaults the three scenarios share.
use crate::scenario_worker_plans::repository_options as build_repository_options;
/// Import worker file naming and seed file synthesis.
/// What:
///     `worker_paths` names `w-<index>.txt` files,
///     and `seed_texts` and `RepositoryOverrides` build deterministic seed files.
/// Why:
///     The repository option functions share these helpers with the scenario helper port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { seedTexts, workerPaths } from './scenario-helper-fixture';
/// ```
use crate::scenario_worker_plans::{
    RepositoryOverrides,
    seed_texts,
    worker_paths,
};
/// Import the deterministic seeded source.
/// What:
///     `SeededRandom` forks per scenario label and draws bounded integers.
/// Why:
///     Repository options and workloads replay one printed seed through this source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the index writer constants and workload.
/// What:
///     `INDEX_WRITER_AGENT_COUNT` is the four-worker count and `run_index_writers` executes the interleaved scenario.
/// Why:
///     Repository options and workload dispatch share the same worker count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario-index-writer-fixture.ts
/// ```
#[path = "workload_index_and_degradation_index_writers.rs"]
mod index_writers;
/// Import the replay degradation constants and workloads.
/// What:
///     `REPLAY_BURST_MAX_WORKERS`,
/// `run_replay_fails_fast` and `run_replay_burst` serve both replay degradation scenarios.
/// Why:
///     Repository options and workload dispatch share the burst worker bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario-replay-degradation-fixture.ts
/// ```
#[path = "workload_index_and_degradation_replay_degradation.rs"]
mod replay_degradation;

/// What:
///  Build repository options for one assigned scenario name.
/// Why:
///  Lifecycle calls this with the scenario's repository fork,
///  and each unknown name must be rejected before a repository starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random)
/// ```
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Borrow the seeded source without advancing it.
    // Why: Seed file synthesis forks one child per path from the initial seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = random;
    // ```
    let source: &SeededRandom = random;
    // What: Select the seed file paths of the requested scenario.
    // Why: Each scenario starts its repository with exactly its assigned path set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = workerPaths({ prefix: 'w', count: 4 });
    // ```
    let paths: Vec<String> = match name {
        "interleaved-index-writers" => worker_paths("w", index_writers::INDEX_WRITER_AGENT_COUNT),
        "replay-unavailable-fails-fast" => {
            vec![String::from("held.txt"), String::from("winner.txt")]
        }
        "replay-unavailable-disjoint-burst" => {
            worker_paths("w", replay_degradation::REPLAY_BURST_MAX_WORKERS)
        }
        _ => return Err(format!("unknown workload scenario name: {name}")),
    };
    // What: Synthesize the exact seed file bytes for those paths.
    // Why: A seeded random failure returns its message before any repository exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files =
        seed_texts(source, paths.as_slice()).map_err(|error| return error.message().to_owned())?;
    // What: Build complete options with the helper defaults.
    // Why: All three scenarios use the main worktree,
    // no hooks and unsigned commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles });
    // ```
    let overrides: RepositoryOverrides = RepositoryOverrides {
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
///  Run one assigned scenario workload by name.
/// Why:
///  Lifecycle passes the live repository,
///  ledger and seeded source,
///  and unknown names must be rejected without touching repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.run(context)
/// ```
pub async fn run(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    // What: Borrow each mutable context field separately.
    // Why: Workload helpers need the ledger and seeded source at the same time.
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
    // What: Dispatch to the scenario implementation named by the catalog.
    // Why: One module serves all three assigned scenarios and rejects every other name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) {
    //   case 'interleaved-index-writers': return await runIndexWriters(...);
    //   case 'replay-unavailable-fails-fast': return await runFailsFast(...);
    //   case 'replay-unavailable-disjoint-burst': return await runBurst(...);
    //   default: throw new Error(`unknown workload scenario name: ${name}`);
    // }
    // ```
    return match name {
        "interleaved-index-writers" => {
            index_writers::run_index_writers(process, repository, ledger, random).await
        }
        "replay-unavailable-fails-fast" => {
            replay_degradation::run_replay_fails_fast(process, repository, ledger, random).await
        }
        "replay-unavailable-disjoint-burst" => {
            replay_degradation::run_replay_burst(process, repository, ledger, random).await
        }
        _ => Err(format!("unknown workload scenario name: {name}")),
    };
}

/// What:
///  Behavior controls for unknown names,
///  Git routing and planted guard failures.
/// Why:
///  These checks complement the captured fixture replay with direct guard controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // behavior controls for the assigned scenario names
/// ```
#[cfg(test)]
#[path = "workload_index_and_degradation_control_tests.rs"]
mod control_tests;
/// What:
///  Test-only repository and normalization helpers for the workload controls.
/// Why:
///  Both test modules share the disposable repository and captured record conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only fixture helpers
/// ```
#[cfg(test)]
#[path = "workload_index_and_degradation_test_support.rs"]
mod test_support;
/// What:
///  Captured-fixture and behavior controls for this module.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_index_and_degradation_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_index_and_degradation_tests.rs"]
mod tests;
