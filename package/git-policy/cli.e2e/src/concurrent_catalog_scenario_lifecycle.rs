//! What:
//!  Per-scenario lifecycle:
//!  Git skip checks,
//!  seeded setup,
//!  service and repository creation,
//!  workload timeout,
//!  observation,
//!  verdict and result reporting.
//! Why:
//!  The concurrent suite runs one scenario at a time through the typed runtime
//!  without binding this module to repository or workload implementations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runScenario } from './scenario-model-fixture.ts';
//! ```

/// Import standard filesystem,
/// path and time types.
/// What:
///     `Path` and `PathBuf` name scenario roots and `Duration` bounds workloads.
/// Why:
///     Scenario roots live under the caller's work root and each workload has a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

/// Import scenario types,
/// constants and the shared verdict.
/// What:
///     `ScenarioDefinition`,
///     `ScenarioContext`,
///     `ScenarioGitFit`,
///     `SCENARIO_TIMEOUT_MS` and `judge` define the runner contract.
/// Why:
///     The lifecycle builds one result from the catalog entry and its workload expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SCENARIO_TIMEOUT_MS, judge } from './scenario-model-fixture-the-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    SCENARIO_TIMEOUT_MS,
    ScenarioContext,
    ScenarioDefinition,
    ScenarioGitFit,
    judge,
    scenario_git_fit,
};

/// Import the report model and statuses.
/// What:
///     `ScenarioResult` and `AttemptSummary` form the returned report record,
///     and `ScenarioStatus` names the four outcomes.
/// Why:
///     The consumer prints results through the shared report formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioResult } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_report_model::{
    ScenarioResult,
    ScenarioStatus,
};
/// Import the pure invariant checker.
/// What:
///     `check_invariants` turns one observation into ordered violations.
/// Why:
///     The verdict is decided from those violations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkInvariants } from './invariant-fixture.ts';
/// ```
use crate::commit_invariants_checker::check_invariants;
/// Import ledger helpers.
/// What:
///     `create_ledger` builds the per-scenario ledger and `workload_digest` digests attempts.
/// Why:
///     Results record the workload digest from the ledger attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createLedger, workloadDigest } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
    workload_digest,
};
/// Import seeded random derivation.
/// What:
///     `derive_seed_from_number` and `SeededRandom` derive the scenario-local source.
/// Why:
///     Each scenario's random decisions depend only on the seed,
///     name and Git version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom, deriveSeed } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
/// Import the trace model passed to workloads.
/// What:
///     `CommitShapeTrace` is the committed trace document.
/// Why:
///     Trace replay workloads receive it through the scenario context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
use crate::commit_shape_trace::CommitShapeTrace;

/// Import scenario result builders shared with the report model.
/// What:
///     `elapsed_milliseconds`,
///     `error_result` and `summarize_attempts` build result fields.
/// Why:
///     The lifecycle and its error paths share one deterministic report builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { durationMs, errorResult, summarizeAttempts } from './scenario-results';
/// ```
use crate::concurrent_catalog_scenario_results::{
    elapsed_milliseconds,
    error_result,
    summarize_attempts,
};

/// Re-export the runtime seam types used by the lifecycle entry points.
/// What:
///     `ConcurrentCatalogScenarioRuntime`,
///     `ConcurrentCatalogFuture`,
///     `ConcurrentCatalogClock`,
///     `ElapsedMillisecondsClock` and `ScenarioHookChecks` live in the runtime module.
/// Why:
///     Callers of this module see the complete lifecycle contract in one import path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ScenarioRuntime, Clock } from './scenario-runtime';
/// ```
pub use crate::concurrent_catalog_scenario_runtime::{
    ConcurrentCatalogClock,
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ElapsedMillisecondsClock,
    ScenarioHookChecks,
};

/// What:
///  Run one scenario with the shipped timeout and a monotonic clock.
/// Why:
///  The consumer calls this entry for each selected scenario and Git version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runScenario({ definition, gitVersion, seed, workRoot, trace })
/// ```
pub async fn run_scenario<R: ConcurrentCatalogScenarioRuntime>(
    runtime: &R,
    definition: &ScenarioDefinition,
    git_version: &str,
    seed: f64,
    work_root: &Path,
    trace: &CommitShapeTrace,
) -> ScenarioResult {
    let clock: ElapsedMillisecondsClock = ElapsedMillisecondsClock::start();
    return run_scenario_with_bounds(
        runtime,
        definition,
        git_version,
        seed,
        work_root,
        trace,
        Duration::from_millis(SCENARIO_TIMEOUT_MS),
        &clock,
    )
    .await;
}

/// What:
///  Run one scenario with explicit timeout and clock bounds.
/// Why:
///  Tests exercise timeout,
///  duration and lifecycle order without waiting three minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runScenario with injected timeout and clock
/// ```
pub async fn run_scenario_with_bounds<R, C>(
    runtime: &R,
    definition: &ScenarioDefinition,
    git_version: &str,
    seed: f64,
    work_root: &Path,
    trace: &CommitShapeTrace,
    timeout: Duration,
    clock: &C,
) -> ScenarioResult
where
    R: ConcurrentCatalogScenarioRuntime,
    C: ConcurrentCatalogClock,
{
    let started_at: f64 = clock.now_milliseconds();
    if let ScenarioGitFit::Skipped(detail) = scenario_git_fit(definition, git_version) {
        return ScenarioResult {
            name: definition.name.clone(),
            group: definition.group,
            git_version: git_version.to_owned(),
            status: ScenarioStatus::Skip,
            violations: Vec::new(),
            duration_ms: 0.0,
            detail: Some(detail),
            workload: None,
            attempts: Vec::new(),
        };
    }
    let mut ledger: WorkloadLedger = create_ledger();
    let scenario_root: PathBuf = work_root.join(git_version).join(&definition.name);
    if let Err(error) = std::fs::create_dir_all(&scenario_root) {
        runtime.kill_active_groups();
        return error_result(
            definition,
            git_version,
            &ledger,
            format!(
                "create scenario root {}: {error}",
                scenario_root.display()
            ),
            clock,
            started_at,
        );
    }
    let scenario_seed: u32 = derive_seed_from_number(
        seed,
        format!("{}@{}", definition.name, git_version),
    );
    let random: SeededRandom = SeededRandom::new(scenario_seed);
    let repository_random: SeededRandom = random.fork("repository");
    let mut workload_random: SeededRandom = random.fork("workload");
    let options = match runtime.repository_options(definition, repository_random) {
        Ok(value) => value,
        Err(message) => {
            runtime.kill_active_groups();
            return error_result(
                definition,
                git_version,
                &ledger,
                message,
                clock,
                started_at,
            );
        }
    };
    let service = match runtime.start_service(scenario_root.as_path()).await {
        Ok(value) => value,
        Err(message) => {
            runtime.kill_active_groups();
            return error_result(
                definition,
                git_version,
                &ledger,
                message,
                clock,
                started_at,
            );
        }
    };
    let checks: ScenarioHookChecks = runtime.hook_checks(&options);
    let body_result = run_started_scenario(
        runtime,
        definition,
        git_version,
        scenario_root.as_path(),
        options,
        &service,
        &mut ledger,
        &mut workload_random,
        trace,
        checks,
        timeout,
        clock,
        started_at,
    )
    .await;
    if body_result.is_err() {
        runtime.kill_active_groups();
    }
    let stop_result = runtime.stop_service(service).await;
    match body_result {
        Ok(result) => match stop_result {
            Ok(()) => return result,
            Err(message) => {
                runtime.kill_active_groups();
                return error_result(
                    definition,
                    git_version,
                    &ledger,
                    message,
                    clock,
                    started_at,
                );
            }
        },
        Err(message) => {
            return error_result(
                definition,
                git_version,
                &ledger,
                message,
                clock,
                started_at,
            );
        }
    }
}

/// What:
///  Run repository creation,
///  workload,
///  observation and verdict after the service starts.
/// Why:
///  The outer runner stops the service on both success and error paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = await createScenarioRepository(...);
/// const expectations = await race(workload, timeout);
/// await service.ensureRunning();
/// const observation = await observeRun(...);
/// ```
async fn run_started_scenario<R: ConcurrentCatalogScenarioRuntime>(
    runtime: &R,
    definition: &ScenarioDefinition,
    git_version: &str,
    scenario_root: &Path,
    options: R::RepositoryOptions,
    service: &R::Service,
    ledger: &mut WorkloadLedger,
    workload_random: &mut SeededRandom,
    trace: &CommitShapeTrace,
    checks: ScenarioHookChecks,
    timeout: Duration,
    clock: &dyn ConcurrentCatalogClock,
    started_at: f64,
) -> Result<ScenarioResult, String> {
    let repository = runtime
        .create_repository(scenario_root, options, service)
        .await?;
    let context = ScenarioContext {
        repository: &repository,
        ledger: &mut *ledger,
        random: &mut *workload_random,
        trace,
        git_version,
    };
    let workload_future = runtime.run_workload(definition, context);
    let timeout_milliseconds: u128 = timeout.as_millis();
    let expectations = match tokio::time::timeout(timeout, workload_future).await {
        Ok(result) => result?,
        Err(_) => {
            runtime.kill_active_groups();
            return Err(format!(
                "scenario exceeded {timeout_milliseconds} ms; killed its process groups"
            ));
        }
    };
    runtime.ensure_service_running(service).await?;
    let observation = runtime
        .observe_run(
            &repository,
            ledger,
            checks,
            expectations.as_slice(),
        )
        .await?;
    let violations = check_invariants(&observation);
    // Record only during the disposable cross-runtime comparison.
    // The selected scenarios and their names come from the compiled catalog.
    if let Some(path) = std::env::var_os("E2E_COMPARE_OBSERVATIONS") {
        let file = PathBuf::from(path).join(format!("{}.json", definition.name));
        let handle = std::fs::File::create_new(&file)
            .map_err(|error| return format!("create comparison file {}: {error}", file.display()))?;
        serde_json::to_writer(handle, &(&definition.name, git_version, &observation, &violations))
            .map_err(|error| return format!("record {}: {error}", file.display()))?;
    }
    let verdict = judge(&definition.verdict_definition(), violations.as_slice());
    let snapshot = ledger.snapshot();
    let attempts = summarize_attempts(
        observation.attempts.as_slice(),
        snapshot.attempts.as_slice(),
    );
    let mut report_violations: Vec<crate::concurrent_report_model::Violation> = Vec::new();
    for violation in &verdict.violations {
        report_violations.push(crate::concurrent_report_model::Violation {
            invariant: violation.invariant.clone(),
            subject: violation.subject.clone(),
            detail: violation.detail.clone(),
        });
    }
    return Ok(ScenarioResult {
        name: definition.name.clone(),
        group: definition.group,
        git_version: git_version.to_owned(),
        status: if verdict.passed {
            ScenarioStatus::Pass
        } else {
            ScenarioStatus::Fail
        },
        violations: report_violations,
        duration_ms: elapsed_milliseconds(clock, started_at),
        detail: verdict.detail,
        workload: Some(workload_digest(snapshot.attempts.as_slice())),
        attempts,
    });
}

/// What:
///  Unit controls for scenario lifecycle,
///  timeout,
///  verdict and report fields.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_scenario_lifecycle_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_scenario_lifecycle_tests.rs"]
mod tests;
