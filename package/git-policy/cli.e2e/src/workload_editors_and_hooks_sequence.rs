//! What:
//!  Editor trailer,
//!  configured hook and SSH signing sequential commit workloads.
//! Why:
//!  These baselines combine the existing seeded rewrites,
//!  sequential workers,
//!  editor attempt options and hooks-ignored expectations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // editorTrailer, configHooks and sshSigning run functions
//! ```

/// Import the hooks expectation helper and its warning input record.
/// What:
///     `hooks_ignored` reads the canary log and attempt stderr,
/// and `AttemptWarningFields` carries one attempt's label and stderr.
/// Why:
///     The configured hooks baseline reuses the already ported TypeScript logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hooksIgnored } from './hooks-ignored-fixture.ts';
/// ```
use crate::commit_helper_hooks_ignored::{
    AttemptWarningFields,
    hooks_ignored,
};

/// Import the expectation record and list types.
/// What:
///     `ExpectationObservation` is one named expectation and `Expectations` is the returned list.
/// Why:
///     Every workload returns the scenario runner's ordered expectation list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// What:
/// `ALL_COMMITS_SUCCEED_NAME` is the shared expectation name and `all_succeeded` builds that expectation from the attempt exits.
/// Why:
/// the sequence answers one expectation for the sequential commits through them.
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// What:
/// `Expectations` is the named expectation list a workload answers.
/// Why:
/// the sequence workload returns its list in this type.
use crate::concurrent_catalog_scenario_types::Expectations;

/// Import the shared ledger and finished attempt record.
/// What:
///     `WorkloadLedger` records rewrites and attempts,
/// and `AttemptRecord` carries finished attempt facts.
/// Why:
///     The workloads update the caller's ledger through the existing worker helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
/// `AttemptMode` names how an attempt selected its content and `AttemptRecord` is the ledger's record of one finished attempt.
/// Why:
/// the sequence reads what its wrapper calls recorded,
/// attempt by attempt.
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};

/// Import the live scenario repository.
/// What:
///     `ScenarioRepository` supplies the worktree,
/// environments and installed editor program.
/// Why:
///     Sequential commits run inside the scenario repository handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import attempt launch and editor options.
/// What:
///     `start_attempt` launches one wrapper commit,
/// and `editor_attempt_for_worker` builds `-e` and `GIT_EDITOR`.
/// Why:
///     The editor trailer baseline needs both helpers for its two edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './worker-fixture.ts';
/// import { editorOptions } from './editor-attempt-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// What:
/// `editor_attempt_for_worker` supplies `-e` and `GIT_EDITOR` for an attempt that opens the scripted editor.
/// Why:
/// the sequence holds commits at both editor points.
use crate::concurrent_worker_editor_attempt::editor_attempt_for_worker;

/// Import the process and repository traits the worker helpers accept.
/// What:
///     `ConcurrentWorkerProcess` starts commands and `ConcurrentWorkerRepository` exposes repository metadata.
/// Why:
///     The helpers are generic over those boundaries so a fixture can substitute a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// import type { ConcurrentWorkerRepository } from './worker-repository.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;

/// Import the seeded source.
/// What:
///     `SeededRandom` derives per-plan rewrite bytes inside the shared worker helpers.
/// Why:
///     The repository fork and workload fork are kept separate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;

/// Import the shared plan and worker helpers.
/// What:
///     `WorkerPlan` names a label and paths,
///     `rewrite_paths` writes fresh seeded bytes and `run_sequential_workers` commits them in order.
/// Why:
///     The ported helper already mirrors the TypeScript rewrite and sequential worker functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rewritePaths, runSequentialWorkers } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    rewrite_paths,
    run_sequential_workers,
};

/// Import the scenario names,
/// labels,
/// paths and expectation names.
/// What:
///     These constants keep every scenario's text in one table.
/// Why:
///     The workloads must match the captured TypeScript labels and paths exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario-baseline-editor-fixture.ts and scenario-baseline-hook-fixture.ts
/// ```
use super::workload_editors_and_hooks_scenario_names::{
    EDITED_A_LABEL,
    EDITED_B_LABEL,
    FIRST_PATH,
    HOOKED_A_LABEL,
    HOOKED_B_LABEL,
    SECOND_PATH,
};

/// What:
///  Build the two committed plans of the hooked and signed baselines.
/// Why:
///  Both scenarios commit `a.txt` as `hooked-a` and then `b.txt` as `hooked-b`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [{ label: 'hooked-a', paths: ['a.txt'] }, { label: 'hooked-b', paths: ['b.txt'] }]
/// ```
fn hooked_plans() -> Vec<WorkerPlan> {
    return vec![
        WorkerPlan {
            label: HOOKED_A_LABEL.to_owned(),
            paths: vec![FIRST_PATH.to_owned()],
        },
        WorkerPlan {
            label: HOOKED_B_LABEL.to_owned(),
            paths: vec![SECOND_PATH.to_owned()],
        },
    ];
}

/// What:
///  Build the two edited plans of the editor trailer baseline.
/// Why:
///  Both paths are rewritten before the first edited attempt starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [{ label: 'edited-a', paths: ['a.txt'] }, { label: 'edited-b', paths: ['b.txt'] }]
/// ```
fn edited_plans() -> Vec<WorkerPlan> {
    return vec![
        WorkerPlan {
            label: EDITED_A_LABEL.to_owned(),
            paths: vec![FIRST_PATH.to_owned()],
        },
        WorkerPlan {
            label: EDITED_B_LABEL.to_owned(),
            paths: vec![SECOND_PATH.to_owned()],
        },
    ];
}

/// What:
///  Rewrite the two paths and commit them with the scripted editor trailer.
/// Why:
///  This is the editor trailer baseline:
///  every attempt passes `-e` and trailer mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewritePaths({ context, plans });
/// const attempts = [];
/// for (const plan of plans) attempts.push(await (await startAttempt({
///   ...context, label: plan.label, paths: plan.paths, mode: 'explicit',
///   ...editorOptions({ repository: context.repository, trailer: true }),
/// })).finished);
/// return [allSucceeded({ name: 'all-commits-succeed', attempts })];
/// ```
pub(super) async fn run_editor_trailer(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let plans: Vec<WorkerPlan> = edited_plans();
    rewrite_paths(repository, ledger, random, plans.as_slice())
        .await
        .map_err(|error| return error.to_string())?;
    let mut attempts: Vec<AttemptRecord> = Vec::with_capacity(plans.len());
    for plan in &plans {
        let editor = editor_attempt_for_worker(
            repository.scripted_editor_program.as_path(),
            true,
        )?;
        let started = start_attempt(
            process,
            repository,
            plan.label.as_str(),
            plan.paths.as_slice(),
            AttemptMode::Explicit,
            &editor.environment,
            &editor.extra_arguments,
        )
        .await?;
        let record: AttemptRecord = started.finish(ledger).await?;
        attempts.push(record);
    }
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
///  Rewrite and commit the two hooked or signed paths sequentially.
/// Why:
///  The SSH signing baseline and configured hooks baseline share the same commit sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = await runSequentialWorkers({ context, plans });
/// return [allSucceeded({ name: 'all-commits-succeed', attempts })];
/// ```
async fn run_hooked_attempts(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Vec<AttemptRecord>, String> {
    let plans: Vec<WorkerPlan> = hooked_plans();
    return run_sequential_workers(process, repository, random, ledger, plans.as_slice())
        .await
        .map_err(|error| return error.to_string());
}

/// What:
///  Run the SSH signing baseline workload.
/// Why:
///  Signing is configured by repository options;
///  the workload commits the two paths sequentially.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run: runHookedSequence
/// ```
pub(super) async fn run_hooked_sequence(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let attempts: Vec<AttemptRecord> =
        run_hooked_attempts(repository, ledger, random, process).await?;
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    )]);
}

/// What:
///  Run the configured hooks baseline workload.
/// Why:
///  The scenario checks successful commits plus the canary and warning expectations of `hooksIgnored`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = await runSequentialWorkers({ context, plans });
/// return [
///   allSucceeded({ name: 'all-commits-succeed', attempts }),
///   ...await hooksIgnored({ context, attempts }),
/// ];
/// ```
pub(super) async fn run_hooks_config(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let attempts: Vec<AttemptRecord> =
        run_hooked_attempts(repository, ledger, random, process).await?;
    let mut warnings: Vec<AttemptWarningFields<'_>> = Vec::with_capacity(attempts.len());
    for attempt in &attempts {
        warnings.push(AttemptWarningFields {
            label: attempt.label.as_str(),
            stderr: attempt.outcome.stderr.as_str(),
        });
    }
    let hook_expectations = hooks_ignored(repository.log_dir.as_path(), warnings.as_slice())
        .map_err(|error| return error.to_string())?;
    let mut expectations: Expectations = Vec::with_capacity(hook_expectations.len() + 1);
    expectations.push(all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        attempts.as_slice(),
    ));
    for entry in hook_expectations {
        expectations.push(ExpectationObservation {
            name: entry.name.to_owned(),
            holds: entry.holds,
            detail: entry.detail,
        });
    }
    return Ok(expectations);
}
