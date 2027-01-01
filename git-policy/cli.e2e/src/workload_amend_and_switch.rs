//! What:
//!  Public entry points for the amend and branch-switch concurrent workloads.
//! Why:
//!  The catalog and lifecycle need one module that builds these scenarios' repository options
//!  and dispatches their actual workload functions by exact scenario name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { BASELINE_AMEND_SCENARIOS } from './scenario-baseline-amend-fixture.ts';
//! import { AMEND_SWITCH_SCENARIOS } from './scenario-amend-switch-fixture.ts';
//! ```

/// Import the scenario context and expectation types.
/// What:
///     `ScenarioContext` carries repository,
///     ledger,
///     seeded random and Git version,
///     while `Expectations` is the returned expectation list.
/// Why:
///     The public run entry follows the suite workload contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the observation read boundary.
/// What:
///     `ObservationRepositoryReads` supplies the actual amend evidence reads.
/// Why:
///     The public run entry stays generic over the coordinator's repository reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::ObservationRepositoryReads;
/// Import the repository option and repository record types.
/// What:
///     `RepositoryOptions` is the option result and `ScenarioRepository` is the live repository.
/// Why:
///     The two public entries address those typed boundaries directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
};
/// Import the process boundary trait.
/// What:
///     `ConcurrentWorkerProcess` starts the wrapper and real-Git commands.
/// Why:
///     Every workload runs through the supplied process implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './concurrent_worker_process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the seeded random source.
/// What:
///     `SeededRandom` is the scenario-local source and its repository fork.
/// Why:
///     Repository options derive deterministic seed files from that source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the amend-during-commits workload function.
/// What:
///     `run_amend_during_commits` runs bystanders beside the amend.
/// Why:
///     The dispatch table routes that scenario name to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAmendDuringCommits } from './workload_amend_and_switch_amend_during_commits.ts';
/// ```
use crate::workload_amend_and_switch_amend_during_commits::run_amend_during_commits;
/// Import the baseline amend workload functions.
/// What:
///     These functions run the amend and lint-staged baselines.
/// Why:
///     The dispatch table routes those exact names to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBaselineAmend, runBaselineLintStaged } from './workload_amend_and_switch_baseline.ts';
/// ```
use crate::workload_amend_and_switch_baseline::{
    run_baseline_amend,
    run_baseline_lint_staged,
};
/// Import the branch-switch workload function.
/// What:
///     `run_branch_switch_during_commit` changes branches while a commit is held.
/// Why:
///     The dispatch table routes that scenario name to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBranchSwitchDuringCommit } from './workload_amend_and_switch_branch_switch.ts';
/// ```
use crate::workload_amend_and_switch_branch_switch::run_branch_switch_during_commit;
/// Import the scenario option builder.
/// What:
///     `repository_options_for_scenario` builds the options for one exact scenario name.
/// Why:
///     The public options entry delegates to that switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptionsForScenario } from './workload_amend_and_switch_repository_options.ts';
/// ```
use crate::workload_amend_and_switch_repository_options::repository_options_for_scenario;

/// What:
///  Build repository options for one amend or branch-switch scenario.
/// Why:
///  The lifecycle passes the scenario's repository fork and needs exact seed files and overrides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random.fork('repository'))
/// ```
///
/// # Errors
///  Returns an unknown-scenario rejection or a seeded text synthesis error message.
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Delegate the name switch to the options module.
    // Why: Unknown names and exact option fields live in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptionsForScenario(name, random);
    // ```
    return repository_options_for_scenario(name, random);
}

/// What:
///  Run one amend or branch-switch scenario workload.
/// Why:
///  The lifecycle and workload controls dispatch by name and supply the live repository,
///  process boundary,
///  actual amend evidence reader and concurrent-paths jitter bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.run(context)
/// ```
///
/// # Errors
///  Returns an unknown-scenario rejection or the failing workload step message.
pub async fn run<Reads: ObservationRepositoryReads + Sync + ?Sized>(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    reads: &Reads,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    // What: Dispatch on the exact scenario name.
    // Why: Each workload has its own steps and expectations,
    // and unknown names must be rejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { case 'baseline-amend': ...; default: throw new Error(...); }
    // ```
    return match name {
        "baseline-amend" => run_baseline_amend(context, process, reads).await,
        "baseline-lint-staged" => run_baseline_lint_staged(context, process).await,
        "amend-during-commits" => {
            run_amend_during_commits(context, process, reads, max_jitter_ms).await
        }
        "branch-switch-during-commit" => {
            run_branch_switch_during_commit(context, process, reads).await
        }
        _ => Err(format!("unknown amend and switch scenario name: {name}")),
    };
}
