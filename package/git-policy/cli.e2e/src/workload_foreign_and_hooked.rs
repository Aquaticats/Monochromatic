//! What:
//! Concurrent foreign-lock and hooked-repository workloads.
//! Why:
//! Ports the actual TypeScript scenario definitions for `scenario-hooked-fixture.ts`
//! and `scenario-foreign-unproven-fixture.ts`,
//! including their seeded repository options,
//! run sequencing,
//! marker barrier and expectations.

/// Import the hook-event type the hooked scenario fixture lists.
///
/// What:
///     `HookEvent` names one hook point (`PreCommit`,
///     `PostCommit`,
///     ...) a repository can install a hook at;
///     its sibling a raw string would let a typo in an event name pass silently.
/// Why:
///     the configured-hooks scenario asks for every hook event and the lint-staged scenario for `PreCommit` alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HookEvent } from './commit-helper-hook-program.ts';
/// ```
use crate::commit_helper_hook_program::HookEvent;
/// Import the scenario context and expected-observation record.
///
/// What:
///     `Expectations` is the named expectation list a workload answers,
///     and `ScenarioContext` holds the repository,
///     ledger,
///     random source and other values one workload run receives;
///     their sibling passing loose values would let a caller forget one;
///     `ScenarioContext`'s lifetime borrows the repository and ledger.
/// Why:
///     `repository_options` and `run` take and answer these two records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expectations, ScenarioContext } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the repository model records the scenario options build.
///
/// What:
///     `RepositoryHookMode` distinguishes the lint-staged mode from ordinary hooks,
///     `RepositoryHooks` says whether hooks are configured,
///     `RepositoryOptions` holds a scenario's worktree,
///     hooks,
///     signing and seed-file choices,
///     `RepositoryWorktree` chooses the main or a linked worktree,
///     `ScenarioRepository` is the built repository record,
///     and `SeedFile` is one seeded file path and its bytes;
///     their sibling raw strings would let a wrong hook or worktree word pass.
/// Why:
///     the four scenario options here set hooks,
///     signing,
///     worktree and seed files through these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   RepositoryHookMode, RepositoryHooks, RepositoryOptions, RepositoryWorktree, ScenarioRepository, SeedFile,
/// } from './concurrent-repository-model.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    SeedFile,
};
/// Import the injectable process boundary the workloads start commits through.
///
/// What:
///     `ConcurrentWorkerProcess` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make these workloads untestable without Git or a commit service.
/// Why:
///     `run` hands the passed process boundary to the scenario bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './concurrent-worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the shared repository options and seed text helpers.
///
/// What:
///     `RepositoryOverrides` carries the overrides one scenario applies over the base options,
///     `repository_options` builds the base options from them,
///     and `seed_texts` derives seeded file texts from paths and a random source;
///     their sibling building each field here would drift from the other scenarios.
/// Why:
///     the four scenario options here start from the base options and seed the same worker texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   RepositoryOverrides, repositoryOptions, seedTexts,
/// } from './scenario-worker-plans-repository-options.ts';
/// ```
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as base_repository_options,
    seed_texts,
};
/// Import the shared worker path generator.
///
/// What:
///     `worker_paths` builds the list of tracked paths one worker prefix and count name;
///     its sibling a literal list here would drift from the worker plan the scenario runs.
/// Why:
///     the seed files of every scenario cover the paths its workers commit to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workerPaths } from './scenario-worker-plans-workers.ts';
/// ```
use crate::scenario_worker_plans_workers::worker_paths;
/// Import the seeded random source the workloads fork their texts from.
///
/// What:
///     `SeededRandom` is the reproducible random stream a workload forks labelled sub-streams from;
///     its sibling a global random source would make the captured expectations unreplayable.
/// Why:
///     the option builder and each scenario body fork their seeded texts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;

/// Declare the scenario body module for the foreign unproven-lock workload.
///
/// What:
///     `mod foreign_run` is the submodule at `workload_foreign_and_hooked_foreign_run.rs`,
///     which holds the foreign-index-lock scenario body `run_foreign_unproven`;
///     its sibling inlining the body here would put two workloads in one file.
/// Why:
///     the main `run` dispatches the foreign scenario to this sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runForeignUnproven } from './workload-foreign-and-hooked-foreign-run.ts';
/// ```
#[path = "workload_foreign_and_hooked_foreign_run.rs"]
mod foreign_run;
/// Declare the scenario body module for the hooked workloads.
///
/// What:
///     `mod hooked_runs` is the submodule at `workload_foreign_and_hooked_hooked_runs.rs`,
///     which holds the configured-hooks,
///     SSH-signing and lint-staged scenario bodies;
///     its sibling inlining the bodies here would put four workloads in one file.
/// Why:
///     the main `run` dispatches the three hooked scenarios to this sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHooksConfig, runLintStaged, runSshSigning } from './workload-foreign-and-hooked-hooked-runs.ts';
/// ```
#[path = "workload_foreign_and_hooked_hooked_runs.rs"]
mod hooked_runs;

//region Constants

/// Worker count for hook and signing scenarios.
pub const HOOKED_WORKERS: f64 = 4.0;
/// Explicit-path agents running beside the foreign holder.
const FOREIGN_BYSTANDERS: f64 = 3.0;
/// Text size of the foreign file.
const FOREIGN_FILE_BYTES: f64 = 300.0;
/// How long the foreign holder keeps `index.lock` after bystanders start.
pub const FOREIGN_HOLD_MILLISECONDS: u64 = 1_500;
/// Tracked path the foreign commit changes.
const FOREIGN_FILE_NAME: &str = "foreign.txt";
/// The catalog name of the configured-hooks concurrent scenario.
/// Why:
///     `repository_options` and `run` dispatch that catalog name to the hooks-warning workload.
const HOOKS_CONFIG_NAME: &str = "hooks-config-concurrent";
/// The catalog name of the SSH-signing concurrent scenario.
/// Why:
///     `repository_options` and `run` dispatch that catalog name to the signing workload.
const SSH_SIGNING_NAME: &str = "ssh-signing-concurrent";
/// The catalog name of the lint-staged stash concurrent scenario.
/// Why:
///     `repository_options` and `run` dispatch that catalog name to the linked-worktree lint-staged workload.
const LINT_STAGED_NAME: &str = "lint-staged-stash-concurrent";
/// The catalog name of the foreign unproven index-lock scenario.
/// Why:
///     `repository_options` and `run` dispatch that catalog name to the foreign-holder workload.
const FOREIGN_UNPROVEN_NAME: &str = "foreign-index-lock-unproven";

//endregion Constants

//region Repository options

/// What:
/// Build the scenario repository options from one repository-forked source.
/// Why:
/// The suite's lifecycle passes the scenario's `repository` fork so seed files replay.
///
/// # Errors
/// Returns an error for an unknown scenario name or a seeded random rejection.
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    return match name {
        HOOKS_CONFIG_NAME => {
            let seed_files = hooked_seed_files(random, HOOKED_WORKERS)?;
            Ok(base_repository_options(RepositoryOverrides {
                worktree: None,
                hooks: Some(RepositoryHooks::Config),
                hook_events: Some(HookEvent::ALL.to_vec()),
                hook_mode: None,
                signing: None,
                editor_trailer: None,
                after_commit_records: Some(true),
                seed_files,
            }))
        }
        SSH_SIGNING_NAME => {
            let seed_files = hooked_seed_files(random, HOOKED_WORKERS)?;
            Ok(base_repository_options(RepositoryOverrides {
                worktree: None,
                hooks: None,
                hook_events: None,
                hook_mode: None,
                signing: Some(true),
                editor_trailer: None,
                after_commit_records: None,
                seed_files,
            }))
        }
        LINT_STAGED_NAME => {
            let seed_files = hooked_seed_files(random, HOOKED_WORKERS)?;
            Ok(base_repository_options(RepositoryOverrides {
                worktree: Some(RepositoryWorktree::Linked),
                hooks: Some(RepositoryHooks::Config),
                hook_events: Some(vec![HookEvent::PreCommit]),
                hook_mode: Some(RepositoryHookMode::LintStaged),
                signing: None,
                editor_trailer: None,
                after_commit_records: None,
                seed_files,
            }))
        }
        FOREIGN_UNPROVEN_NAME => {
            let mut paths = worker_paths("w", FOREIGN_BYSTANDERS);
            paths.push(String::from(FOREIGN_FILE_NAME));
            let seed_files = seed_texts(random, paths.as_slice())
                .map_err(|error| return error.message().to_owned())?;
            Ok(base_repository_options(RepositoryOverrides {
                worktree: None,
                hooks: None,
                hook_events: None,
                hook_mode: None,
                signing: None,
                editor_trailer: None,
                after_commit_records: None,
                seed_files,
            }))
        }
        _ => Err(format!("unknown foreign and hooked scenario: {name}")),
    };
}

/// What:
/// Build the seed files for one hooked scenario.
/// Why:
/// Every hooked scenario seeds the same worker paths at its forked source.
fn hooked_seed_files(
    random: &SeededRandom,
    count: f64,
) -> Result<Vec<SeedFile>, String> {
    let paths = worker_paths("w", count);
    return seed_texts(random, paths.as_slice())
        .map_err(|error| return error.message().to_owned());
}

//endregion Repository options

//region Workload

/// What:
/// Run one captured foreign or hooked scenario workload.
/// Why:
/// Parent runtime dispatches catalog names here while repository and process stay injected.
///
/// The final `max_jitter_ms` is supplied by the parent;
/// captured inputs record the original TypeScript `MAX_JITTER_MS` value.
///
/// # Errors
/// Returns an error for an unknown scenario,
/// seeded rejection,
/// process refusal,
/// marker wait failure,
/// filesystem failure or hooks-log read failure.
pub async fn run(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    let ScenarioContext {
        repository,
        ledger,
        random,
        ..
    } = context;
    return match name {
        HOOKS_CONFIG_NAME => {
            hooked_runs::run_hooks_config(process, repository, ledger, random, max_jitter_ms).await
        }
        SSH_SIGNING_NAME => {
            hooked_runs::run_ssh_signing(process, repository, ledger, random, max_jitter_ms).await
        }
        LINT_STAGED_NAME => {
            hooked_runs::run_lint_staged(process, repository, ledger, random, max_jitter_ms).await
        }
        FOREIGN_UNPROVEN_NAME => {
            foreign_run::run_foreign_unproven(
                process,
                repository,
                ledger,
                random,
                max_jitter_ms,
            )
            .await
        }
        _ => Err(format!("unknown foreign and hooked scenario: {name}")),
    };
}

//endregion Workload

/// Declare the test sidecar with the fake process the replay tests start workers through.
/// Why:
///     the replay tests read its recorded invocations and answers without a real commit service.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_fake_process.rs"]
mod fake_process;
/// Declare the test sidecar with the settled and holding process handles.
/// Why:
///     the fake process answers each started worker with one of these two handles.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_fake_worker.rs"]
mod fake_worker;
/// Declare the test sidecar that compares repository options against captured JSON.
/// Why:
///     the replay tests use it to pin every option field and seed byte.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_option_check.rs"]
mod option_check;
/// Declare the test sidecar that builds the scenario repository record.
/// Why:
///     the replay tests run each captured case against the repository it builds.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_test_repository.rs"]
mod test_repository;
/// Declare the test sidecar with the shared captured-value readers.
/// Why:
///     the option check and replay tests decode captured JSON through it.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_test_support.rs"]
mod test_support;
/// Declare the scenario's unit tests.
/// Why:
///     the crate's test build compiles the option and dispatch tests from here.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_tests.rs"]
mod tests;
/// Declare the scenario's captured-case replay tests.
/// Why:
///     the replay tests run each captured case against the fake process and captured options.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_replay_tests.rs"]
mod replay_tests;
/// Declare the scenario's bystander outcome tests.
/// Why:
///     the bystander tests check which exit statuses and failure codes the scenario accepts.
#[cfg(test)]
#[path = "workload_foreign_and_hooked_bystander_tests.rs"]
mod bystander_tests;
