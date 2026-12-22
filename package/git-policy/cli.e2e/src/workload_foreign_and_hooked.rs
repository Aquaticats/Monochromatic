//! What:
//! Concurrent foreign-lock and hooked-repository workloads.
//! Why:
//! Ports the actual TypeScript scenario definitions for `scenario-hooked-fixture.ts`
//! and `scenario-foreign-unproven-fixture.ts`,
//! including their seeded repository options,
//! run sequencing,
//! marker barrier and expectations.

use crate::commit_helper_hook_program::HookEvent;
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    SeedFile,
};
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as base_repository_options,
    seed_texts,
};
use crate::scenario_worker_plans_workers::worker_paths;
use crate::seeded_random::SeededRandom;

#[path = "workload_foreign_and_hooked_foreign_run.rs"]
mod foreign_run;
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
const HOOKS_CONFIG_NAME: &str = "hooks-config-concurrent";
const SSH_SIGNING_NAME: &str = "ssh-signing-concurrent";
const LINT_STAGED_NAME: &str = "lint-staged-stash-concurrent";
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
/// captured inputs record the original
/// TypeScript `MAX_JITTER_MS` value.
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

#[cfg(test)]
#[path = "workload_foreign_and_hooked_fake_process.rs"]
mod fake_process;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_fake_worker.rs"]
mod fake_worker;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_option_check.rs"]
mod option_check;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_test_repository.rs"]
mod test_repository;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_test_support.rs"]
mod test_support;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_replay_tests.rs"]
mod replay_tests;
#[cfg(test)]
#[path = "workload_foreign_and_hooked_bystander_tests.rs"]
mod bystander_tests;
