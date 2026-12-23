//! What:
//!  Concurrent commit workloads for the shared-file hunk pair and the adjacent-edit subsumption scenario.
//! Why:
//!  These three TypeScript scenarios prepare two agents against one shared file,
//!  land the first and replay the second onto the moved branch while keeping the exact seeded decisions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SHARED_FILE_SCENARIOS } from './scenario-shared-file-fixture.ts';
//! import { SUBSUMPTION_SCENARIOS } from './scenario-subsumption-fixture.ts';
//! ```

/// Import the scenario context,
/// expectation list and repository option types.
/// What:
///     `ScenarioContext` carries the repository,
///     ledger,
///     seeded source and trace for one scenario;
///     `Expectations` is the returned expectation list;
///     `RepositoryOptions` and `ScenarioRepository` describe the ready repository.
/// Why:
///     The public entry points must accept the same context and return the same expectation records as the suite runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// import type { RepositoryOptions, ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// What:
/// `RepositoryOptions` is the typed repository option record and `ScenarioRepository` is the ready repository with its paths and environments;
/// their sibling the captured raw JSON stays untyped.
/// Why:
/// this module's entry points take a ready repository and return repository options.
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
};
/// Import the process boundary and the worker repository trait.
/// What:
///     `ConcurrentWorkerProcess` starts and reads child commands,
///     and `ConcurrentWorkerRepository` exposes the worktree,
///     environments and real Git.
/// Why:
///     The workloads call the existing attempt and worktree helpers without spawning a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkerProcess } from './worker-fixture.ts';
/// import type { ConcurrentWorkerRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the shared-file hunk range constants for the run dispatch draws.
/// What:
///     `FAR_HUNK`,
///     `FIRST_HUNK` and `overlapping_second_start` define the seeded hunk starts.
/// Why:
///     The public entry draws the same ranges and offset the TypeScript scenarios use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAR_HUNK, FIRST_HUNK, overlappingSecondStart } from './shared-file-hunk-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    FAR_HUNK,
    FIRST_HUNK,
    overlapping_second_start,
};
/// Import the adjacent-edit constants for the run dispatch draws.
/// What:
///     `FIRST_LINE_MIN`,
///     `FIRST_LINE_MAX`,
///     `PLACEMENTS` and `AdjacentPlacement` define the seeded adjacent decisions.
/// Why:
///     The public entry draws the same line range and placement list as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_LINE, PLACEMENTS } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentPlacement,
    FIRST_LINE_MAX,
    FIRST_LINE_MIN,
    PLACEMENTS,
};
/// Import the seeded random source.
/// What:
///     `SeededRandom` draws the scenario's line,
///     placement and hunk starts.
/// Why:
///     Both entry points receive the suite's per-scenario forks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the workload option builder and shared names.
/// What:
///     The options module owns the three scenario names,
///     default repository options and seeded shared-file bytes.
/// Why:
///     This module keeps dispatch and execution while options stay in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions } from './scenario-helper-fixture.ts';
/// ```
#[path = "workload_shared_edits_options.rs"]
mod workload_shared_edits_options;
/// Import the service restart boundary used between the shared-file landings.
/// What:
///     `SharedEditsService` is implemented by the live scenario service and by test stand-ins.
/// Why:
///     The second shared-file agent must replay against a freshly restarted service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service.restart();
/// ```
#[path = "workload_shared_edits_service.rs"]
mod workload_shared_edits_service;
/// Import the adapters that connect the merged expectation traits to the barrier helpers.
/// What:
///     The two adapters implement the hunk and adjacent expectation integration traits.
/// Why:
///     Both scenarios reuse the already-merged barrier expectation functions unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
/// ```
#[path = "workload_shared_edits_arrival_checks.rs"]
mod workload_shared_edits_arrival_checks;

/// Import the execution helpers that stage bytes,
/// wait at the barrier and compose merged expectations.
/// What:
///     The execution module holds the pair flow and adjacent flow while this file owns dispatch.
/// Why:
///     Splitting keeps each Rust file under the project's code-line bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runSharedFilePair and sharedAdjacent.run
/// ```
#[path = "workload_shared_edits_execution.rs"]
mod workload_shared_edits_execution;

/// Re-export the service restart trait so callers can pass a live service or a stand-in.
/// What:
///     `SharedEditsService` and its boxed future type are the workload's service integration point.
/// Why:
///     The live catalog route needs the trait name beside the workload entry.
pub use workload_shared_edits_service::{
    SharedEditsService,
    SharedEditsServiceFuture,
};
/// Re-export the three scenario names for callers naming a shared-file workload.
/// What:
///     The options module owns the exact catalog names.
/// Why:
///     Integration and tests select scenarios by these constants instead of copying text.
pub use workload_shared_edits_options::{
    ADJACENT_EDITS_SCENARIO,
    NON_OVERLAPPING_HUNKS_SCENARIO,
    OVERLAPPING_HUNKS_SCENARIO,
};
/// What:
/// `SeededRandomError` is the rejection an out-of-range seeded integer draw answers.
/// Why:
/// the run entry names this error type when it converts a seeded draw refusal.
use crate::seeded_random::SeededRandomError;
/// What:
/// `SharedEditsWorkload` names one of the three shared-file scenarios,
/// `options_for` builds its repository options,
/// `unknown_scenario_message` words the refusal for an unassigned name and `workload_of` maps a name to its variant.
/// Why:
/// the run entry dispatches its seeded draws by this variant and refuses unknown names in this one sentence.
use workload_shared_edits_options::{
    SharedEditsWorkload,
    options_for,
    unknown_scenario_message,
    workload_of,
};
/// What:
/// `draw_line_index` draws one inclusive seeded line index,
/// `run_shared_pair` runs the two hunk scenarios
/// and `run_adjacent` runs the adjacent-edit scenario.
/// Why:
/// the run entry dispatches its three assigned scenario names to these functions.
use workload_shared_edits_execution::{
    draw_line_index,
    run_adjacent,
    run_shared_pair,
};

/// What:
///  Build the repository options for one assigned shared-file scenario.
/// Why:
///  The scenario runner calls this with the repository fork of the scenario seed and needs the exact TypeScript bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random.fork('repository'));
/// ```
///
/// # Errors
///  Returns the unknown-scenario diagnostic for a name outside the three assigned scenarios,
///  or the seeded-random rejection when an integer draw fails.
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Delegate option generation to the options module.
    // Why: The name dispatch and shared-file byte drawing live beside the scenario constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sharedRepository(random);
    // ```
    return options_for(name, random);
}

/// What:
///  Run one assigned shared-file scenario.
/// Why:
///  The suite dispatches a catalog name with the scenario context,
///  process runner and live service,
///  and receives the expectation records to observe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.run({ repository, ledger, random, trace, gitVersion });
/// ```
///
/// # Errors
///  Returns the unknown-scenario diagnostic for an unknown name,
///  a seeded draw rejection,
///  a worktree or marker filesystem failure,
///  a launch or settlement failure,
///  a service restart failure,
///  a service settlement read failure,
///  or the adjacent edit rejection.
pub async fn run(
    name: &str,
    mut context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &dyn SharedEditsService,
) -> Result<Expectations, String> {
    // What: Resolve the catalog name to one of the assigned workloads.
    // Why: Unknown names are rejected before any repository write or process start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const definition = scenarios.find((entry) => entry.name === name);
    // ```
    let workload: SharedEditsWorkload = match workload_of(name) {
        Some(found) => found,
        None => return Err(unknown_scenario_message(name)),
    };
    // What: Dispatch on the closed workload enum.
    // Why: Each scenario draws its own seeded decisions and calls its own expectation helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return workload.run(context);
    // ```
    return match workload {
        SharedEditsWorkload::NonOverlappingHunks => {
            // What: Draw the first and second far-apart hunk starts in order.
            // Why: The TypeScript scenario consumes two draws from the workload fork.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstFrom = context.random.integer(FIRST_HUNK);
            // const secondFrom = context.random.integer(FAR_HUNK);
            // ```
            let first_from: usize = draw_line_index(
                context.random,
                FIRST_HUNK.min as i64,
                FIRST_HUNK.max as i64,
            )?;
            let second_from: usize = draw_line_index(
                context.random,
                FAR_HUNK.min as i64,
                FAR_HUNK.max as i64,
            )?;
            // What: Run the far-apart pair workload.
            // Why: Both hunks must land and the tip must hold both edits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runSharedFilePair({ context, firstFrom, secondFrom });
            // ```
            run_shared_pair(
                &mut context,
                process,
                service,
                first_from,
                second_from,
                false,
            )
            .await
        }
        SharedEditsWorkload::OverlappingHunks => {
            // What: Draw the first hunk start from the first range.
            // Why: The second start is derived from it by the fixed one-line overlap offset.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstFrom = context.random.integer(FIRST_HUNK);
            // const secondFrom = overlappingSecondStart(firstFrom);
            // ```
            let first_from: usize = draw_line_index(
                context.random,
                FIRST_HUNK.min as i64,
                FIRST_HUNK.max as i64,
            )?;
            let second_from: usize = overlapping_second_start(first_from);
            // What: Run the overlapping pair workload.
            // Why: The first lands and the second must report a replay conflict.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runSharedFilePair({ context, firstFrom, secondFrom });
            // ```
            run_shared_pair(
                &mut context,
                process,
                service,
                first_from,
                second_from,
                true,
            )
            .await
        }
        SharedEditsWorkload::AdjacentEdits => {
            // What: Draw the first edited line inclusively from the exported line range.
            // Why: This is the first workload draw of the adjacent scenario.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = context.random.integer(FIRST_LINE);
            // ```
            let at_result: Result<i64, SeededRandomError> =
                context.random.integer_i64(FIRST_LINE_MIN, FIRST_LINE_MAX);
            let at: i64 = match at_result {
                Ok(value) => value,
                Err(error) => return Err(error.message().to_owned()),
            };
            // What: Draw the placement index inclusively from zero through the last list index.
            // Why: This is the second workload draw and selects after,
            //       before or insert in the exported order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const placement = PLACEMENTS[context.random.integer({ min: 0, max: PLACEMENTS.length - 1 })] ?? 'after';
            // ```
            let last_placement: i64 = (PLACEMENTS.len() - 1) as i64;
            let placement_result: Result<i64, SeededRandomError> =
                context.random.integer_i64(0, last_placement);
            let placement_index: i64 = match placement_result {
                Ok(value) => value,
                Err(error) => return Err(error.message().to_owned()),
            };
            // What: Select the placement word by the drawn index.
            // Why: The integer range guarantees the index is inside the fixed list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const placement = PLACEMENTS[placementIndex];
            // ```
            let placement: AdjacentPlacement = match PLACEMENTS.get(placement_index as usize) {
                Some(chosen) => *chosen,
                None => return Err(format!("placement index out of range: {placement_index}")),
            };
            // What: Run the adjacent-edit subsumption workload.
            // Why: Both edits land and the tip must hold the second agent's captured bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await sharedAdjacent.run(context);
            // ```
            run_adjacent(context, process, at, placement).await
        }
    };
}

/// What:
///  Test-only fixture reading and controls for the shared-file workloads.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_shared_edits_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_shared_edits_tests.rs"]
mod tests;

/// What:
///  Test-only rejected-input and planted-failure controls for the captured authority rows.
/// Why:
///  Keeps the negative fixture checks in their own sidecar beside the reference controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_shared_edits_authority_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_shared_edits_authority_tests.rs"]
mod authority_tests;

/// What:
///  Test-only planted-failure controls for the captured expectation name lists.
/// Why:
///  Keeps the positive and planted expectation failure checks in their own sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_shared_edits_planted_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_shared_edits_planted_tests.rs"]
mod planted_tests;

/// What:
///  Test-only flow controls that run the workloads against recording stand-ins.
/// Why:
///  Keeps the async flow tests in a sidecar matching the repository's Rust test pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_shared_edits_flow_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_shared_edits_flow_tests.rs"]
mod flow_tests;

/// What:
///  Test-only failure-propagation controls for the shared-file workload flow.
/// Why:
///  Keeps the async refusal controls in their own sidecar beside the positive flow tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see workload_shared_edits_failure_tests.rs
/// ```
#[cfg(test)]
#[path = "workload_shared_edits_failure_tests.rs"]
mod failure_tests;
