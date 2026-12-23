//! What:
//! Hooked repository concurrent workloads.
//! Why:
//! Runs the configured-hooks,
//! SSH-signing and lint-staged scenario bodies through the existing worker helpers.

/// Import the scenario's worker count from its parent module.
///
/// What:
///     `HOOKED_WORKERS` is the number of explicit-path agents each hooked scenario runs;
///     its sibling a literal here would drift from the scenario's own fixture value.
/// Why:
///     the hooked scenarios build their worker plans with this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOKED_WORKERS } from './workload-foreign-and-hooked.ts';
/// ```
use super::HOOKED_WORKERS;
/// Import the hooks-ignored judge and its record shapes.
///
/// What:
///     `hooks_ignored` judges each attempt's warning line against the repository's hooks log,
///     `AttemptWarningFields` holds one attempt's label and stderr for that judge,
///     and `HookExpectation` is the named expectation it answers;
///     their sibling checking the log here would repeat the shared hook rules.
/// Why:
///     the configured-hooks scenario judges its attempts through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AttemptWarningFields, HookExpectation, hooksIgnored } from './commit-helper-hooks-ignored.ts';
/// ```
use crate::commit_helper_hooks_ignored::{
    AttemptWarningFields,
    HookExpectation,
    hooks_ignored,
};
/// Import the record of one named expectation and its verdict.
///
/// What:
///     `ExpectationObservation` holds one expectation's name,
///     whether it held and a detail text;
///     its sibling a bare boolean would lose the name and the deciding detail.
/// Why:
///     `convert_hook_expectations` maps the hook helper's expectations into this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExpectationObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the shared all-commits-succeed expectation and its builder.
///
/// What:
///     `ALL_COMMITS_SUCCEED_NAME` is the shared expectation name,
///     and `all_succeeded` builds that expectation from the attempt exits;
///     their sibling building it here would drift from the other scenarios' name.
/// Why:
///     each hooked scenario answers this expectation through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_COMMITS_SUCCEED_NAME, allSucceeded } from './concurrent-catalog-scenario-outcome.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// Import the scenario expectation list type.
///
/// What:
///     `Expectations` is the named expectation list a workload answers;
///     its sibling a single observation would lose the other expectations.
/// Why:
///     each hooked scenario returns its expectations as one list of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expectations } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the ledger the workload writes its harness intents to.
///
/// What:
///     `WorkloadLedger` records harness writes and attempts for one scenario run;
///     its sibling a plain list would lose the attempt records.
/// Why:
///     the hooked scenarios pass the ledger to their write and finish helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the attempt mode the index attempt is launched with.
///
/// What:
///     `AttemptMode` names how an attempt selected its content (`Explicit` or `Index`);
///     its sibling a boolean flag would not name the two modes.
/// Why:
///     the lint-staged scenario starts its one index attempt with this mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AttemptMode } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptMode;
/// Import the scenario repository record.
///
/// What:
///     `ScenarioRepository` supplies the worktree,
///     common directory,
///     log folder and environment for one scenario run;
///     its sibling a bare path would lose the rest of the record.
/// Why:
///     each hooked scenario writes its files and judges its hooks against this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScenarioRepository } from './concurrent-repository-model.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the launch helper of one wrapper commit attempt.
///
/// What:
///     `start_attempt` starts one wrapper commit with its label,
///     paths and mode and answers a started attempt;
///     its sibling calling the wrapper directly would skip the shared attempt record.
/// Why:
///     the lint-staged scenario starts its partial index attempt through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './concurrent-worker-attempt-launch.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// Import the injectable process boundary the scenarios start commits through.
///
/// What:
///     `ConcurrentWorkerProcess` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make these scenarios untestable without Git.
/// Why:
///     each hooked scenario starts its attempts through the passed boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './concurrent-worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the worktree writer that records its intent in the ledger.
///
/// What:
///     `write_worktree` writes bytes to a worktree path and records the harness intent in the ledger;
///     its sibling `std::fs::write` would leave the ledger without the write's record.
/// Why:
///     the lint-staged scenario writes its seeded files through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './concurrent-worker-worktree.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the partial-staging setup helper.
///
/// What:
///     `stage_partially` stages one index attempt's file in part so the worktree differs from the index;
///     its sibling staging the whole file would prove nothing about partial commits.
/// Why:
///     the lint-staged scenario sets up its partially staged index through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stagePartially } from './scenario-preparation-partial-staging.ts';
/// ```
use crate::scenario_preparation_partial_staging::stage_partially;
/// Import the worker plan and launch helpers.
///
/// What:
///     `disjoint_plans` builds one plan per worker with disjoint paths,
///     `finish_all` settles every started attempt and records them in the ledger,
///     `run_disjoint_workers` runs a whole set of plans in parallel,
///     `start_workers` starts every plan's worker,
///     `WorkerPlan` holds one worker's label and paths,
///     and `worker_paths` builds the tracked paths one prefix and count name;
///     their sibling starting workers here would repeat the shared plan rules.
/// Why:
///     the hooked scenarios build,
///     rewrite,
///     start and finish their workers through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   WorkerPlan, disjointPlans, finishAll, runDisjointWorkers, startWorkers, workerPaths,
/// } from './scenario-worker-plans-workers.ts';
/// ```
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    disjoint_plans,
    finish_all,
    run_disjoint_workers,
    start_workers,
    worker_paths,
};
/// Import the seeded random source the scenarios fork their texts from.
///
/// What:
///     `SeededRandom` is the reproducible random stream a scenario forks labelled sub-streams from;
///     its sibling a global random source would make the captured expectations unreplayable.
/// Why:
///     the hooked scenarios fork their seeded texts from this source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the deterministic text generator.
///
/// What:
///     `synthesize_text` builds fixed-length seeded bytes from a random source;
///     its sibling a fresh random string would make the captured expectations unreplayable.
/// Why:
///     the lint-staged scenario builds its 500-byte worker texts through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './trace-replay-content.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the sorted map type the empty environment is made in.
///
/// What:
///     `BTreeMap` is Rust's ordered map keyed by any comparable type;
///     its sibling `HashMap` would store the empty environment in arbitrary order.
/// Why:
///     the lint-staged scenario passes an empty environment map to its index attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a new Map<string, string>()
/// ```
use std::collections::BTreeMap;

/// Text size in bytes of the files the lint-staged scenario writes.
/// Why:
///     `rewrite_lint_staged_plans` synthesizes each worker file at this captured size.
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
