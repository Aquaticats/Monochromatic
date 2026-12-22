//! What:
//! Hooked repository concurrent workloads.
//! Why:
//! Runs the configured-hooks,
//! SSH-signing and lint-staged scenario bodies through the existing worker helpers.

use super::HOOKED_WORKERS;
use crate::commit_helper_hooks_ignored::{
    AttemptWarningFields,
    HookExpectation,
    hooks_ignored,
};
use crate::commit_invariants_observation::ExpectationObservation;
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
use crate::concurrent_catalog_scenario_types::Expectations;
use crate::concurrent_report_ledger::WorkloadLedger;
use crate::concurrent_report_ledger_model::AttemptMode;
use crate::concurrent_repository_model::ScenarioRepository;
use crate::concurrent_worker_attempt_launch::start_attempt;
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
use crate::concurrent_worker_worktree::write_worktree;
use crate::scenario_preparation_partial_staging::stage_partially;
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    disjoint_plans,
    finish_all,
    run_disjoint_workers,
    start_workers,
    worker_paths,
};
use crate::seeded_random::SeededRandom;
use crate::trace_replay_content::synthesize_text;
use std::collections::BTreeMap;

const HOOKED_FILE_BYTES: f64 = 500.0;

/// What:
/// Run the configured-hooks concurrent scenario.
/// Why:
/// Four explicit agents commit while configured hooks stay ignored and warn.
pub(super) async fn run_hooks_config(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    let plans = disjoint_plans(HOOKED_WORKERS);
    let attempts = run_plans(process, repository, ledger, random, plans.as_slice(), max_jitter_ms)
        .await?;
    let mut expectations: Expectations = vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )];
    let mut fields: Vec<AttemptWarningFields<'_>> = Vec::with_capacity(attempts.len());
    for attempt in &attempts {
        fields.push(AttemptWarningFields {
            label: attempt.label.as_str(),
            stderr: attempt.outcome.stderr.as_str(),
        });
    }
    let hook_results = hooks_ignored(&repository.log_dir, fields.as_slice())
        .map_err(|error| return error.to_string())?;
    expectations.extend(convert_hook_expectations(hook_results));
    return Ok(expectations);
}

/// What:
/// Run disjoint workers and map the helper error to the workload error string.
async fn run_plans(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    plans: &[WorkerPlan],
    max_jitter_ms: f64,
) -> Result<Vec<crate::concurrent_report_ledger_model::AttemptRecord>, String> {
    return run_disjoint_workers(
        process,
        repository,
        random,
        ledger,
        plans,
        max_jitter_ms,
    )
    .await
    .map_err(|error| return error.to_string());
}

/// What:
/// Convert the hook module's expectations to the scenario expectation record.
/// Why:
/// The hook helper owns the names and details while the workload returns the runner type.
fn convert_hook_expectations(
    expectations: Vec<HookExpectation>,
) -> Expectations {
    let mut converted: Expectations = Vec::with_capacity(expectations.len());
    for expectation in expectations {
        converted.push(ExpectationObservation {
            name: expectation.name.to_owned(),
            holds: expectation.holds,
            detail: expectation.detail,
        });
    }
    return converted;
}

/// What:
/// Run the SSH-signing concurrent scenario.
/// Why:
/// Four explicit agents commit at once with signing enabled.
pub(super) async fn run_ssh_signing(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    let plans = disjoint_plans(HOOKED_WORKERS);
    let attempts = run_plans(process, repository, ledger, random, plans.as_slice(), max_jitter_ms)
        .await?;
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
/// Rewrite three explicit plans with their label-forked 500-byte text.
/// Why:
/// The lint-staged scenario diverges from `rewritePaths` by fork label and size.
async fn rewrite_lint_staged_plans(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    plans: &[WorkerPlan],
) -> Result<(), String> {
    let mut first_error: Option<String> = None;
    for plan in plans {
        for path in &plan.paths {
            let mut fork: SeededRandom = random.fork(plan.label.as_str());
            let bytes: Vec<u8> = match synthesize_text(&mut fork, HOOKED_FILE_BYTES) {
                Ok(value) => value,
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(error.to_string());
                    }
                    continue;
                }
            };
            if let Err(error) =
                write_worktree(repository, ledger, path.as_str(), Some(bytes.as_slice())).await
                && first_error.is_none()
            {
                first_error = Some(error);
            }
        }
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    return Ok(());
}

/// What:
/// Run the lint-staged concurrent scenario in a linked worktree.
/// Why:
/// One partially staged index commit runs beside three explicit-path agents.
pub(super) async fn run_lint_staged(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    let worker_file_paths = worker_paths("w", HOOKED_WORKERS);
    let index_path: String = match worker_file_paths.last() {
        Some(path) => path.clone(),
        None => return Err(String::from("no worker path for the index attempt")),
    };
    stage_partially(process, repository, ledger, random, index_path.as_str()).await?;
    let plans = disjoint_plans(HOOKED_WORKERS - 1.0);
    rewrite_lint_staged_plans(repository, ledger, random, plans.as_slice()).await?;
    let empty_environment: BTreeMap<String, String> = BTreeMap::new();
    let empty_arguments: Vec<String> = Vec::new();
    let (explicit_result, index_result) = tokio::join!(
        start_workers(
            process,
            repository,
            random,
            plans.as_slice(),
            max_jitter_ms
        ),
        start_attempt(
            process,
            repository,
            "index",
            std::slice::from_ref(&index_path),
            AttemptMode::Index,
            &empty_environment,
            &empty_arguments
        )
    );
    let mut started = explicit_result.map_err(|error| return error.to_string())?;
    started.push(index_result?);
    let attempts = finish_all(started.as_slice(), ledger)
        .await
        .map_err(|error| return error.to_string())?;
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}
