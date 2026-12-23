//! What:
//!  The phase-kill workload and its recovery commit helper.
//! Why:
//!  A service fault kills the armed service at one batch point while two agents commit,
//!  then the service restarts,
//!  both agents finish,
//!  recovery commits and the kept references are judged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { recoverAndCommit, killServiceAt } from './scenario-phase-kill-fixture.ts';
//! ```

/// Import the ledger and seeded source types.
/// What:
///     `WorkloadLedger` records writes and settled attempts and `SeededRandom` forks path sources.
/// Why:
///     The workload writes seeded files and records attempts in the caller's ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the attempt mode,
/// expectation type and scenario context.
/// What:
///     `AttemptMode::Explicit`,
/// `ExpectationObservation`,
///     `Expectations` and `ScenarioContext` are the shared workload shapes.
/// Why:
///     This module builds typed expectations through the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectation, ScenarioContext } from './scenario-model-fixture.ts';
/// ```
/// What:
/// `ExpectationObservation` is one named expectation with its holds flag and detail text.
/// Why:
/// the phase-kill workload pushes its recover and kept-reference expectations as these records.
use crate::commit_invariants_observation::ExpectationObservation;
/// What:
/// `Expectations` is the named expectation list a workload answers
/// and `ScenarioContext` carries the live repository,
/// ledger and seeded source.
/// Why:
/// the workload signature takes this context shape and returns this list type.
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the scenario repository record and real-Git runner trait.
/// What:
///     `ScenarioRepository` holds the live repository and `RunningRealGit` reads kept references.
/// Why:
///     Kept-evidence reads run real Git over the injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::RunningRealGit;
/// What:
/// `ScenarioRepository` holds the live repository's worktree,
/// Git directories and marker folders;
/// its sibling a bare worktree path would lose the Git directories and branch.
/// Why:
/// the phase-kill workload and the kept-reference helpers read paths from this record.
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the worker process trait and attempt launcher.
/// What:
///     `ConcurrentWorkerProcess` starts wrapper commands and `start_attempt`,
///     `run_wrapper` and `finish_all` drive attempts through it.
/// Why:
///     The workload starts two agents and a recovery status and follow-up commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt, runWrapper } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    run_wrapper,
    start_attempt,
};
/// What:
/// `ConcurrentWorkerProcess` is the injectable process boundary that starts wrapper commands;
/// its sibling the production supervisor would spawn real programs.
/// Why:
/// the workload starts its two agents and recovery calls through this boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the worktree writer.
/// What:
///     `write_worktree` writes exact bytes and records the harness intent in the ledger.
/// Why:
///     Victim,
///     bystander and follow-up paths are written before their commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the synthetic text generator.
/// What:
///     `synthesize_text` generates canonical file bytes from a seeded source.
/// Why:
///     The TypeScript workload uses `synthesizeText({ random: fork, size: FILE_BYTES })`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the seeded random type for the recovery helper.
/// What:
///     `SeededRandom` forks the follow-up source.
/// Why:
///     `recover_and_commit` builds the follow-up bytes from `random.fork('follow-up')`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the shared success expectation and kept-evidence helpers.
/// What:
///     `all_succeeded`,
/// `judge_kept_references`,
/// `settled_kept_references`,
/// `recovered_kept_references`,
/// `side_refs` and the kept namespace constants.
/// Why:
///     The workload reuses the merged expectation,
///     settlement and kept-evidence modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-expectation-fixture.ts';
/// import { judgeKeptReferences } from './scenario-kept-reference-judge-fixture.ts';
/// import { settledKeptReferences, recoveredKeptReferences, sideRefs, SCRATCH_REFERENCE_NAMESPACE } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// What:
/// `SCRATCH_REFERENCE_NAMESPACE` is the ref prefix under which scratch reference pairs are listed.
/// Why:
/// the workload lists the leftover scratch refs under this namespace to check none remain.
use crate::scenario_kept_evidence_constants::SCRATCH_REFERENCE_NAMESPACE;
/// What:
/// `judge_kept_references` turns the kept-reference verdict input into the named expectations that judge kept refs.
/// Why:
/// the phase-kill workload judges its kept and scratch refs through this helper.
use crate::scenario_kept_evidence_judge::judge_kept_references;
/// What:
/// `recovered_kept_references` builds the paired recovered kept-reference details
/// and `side_refs` lists the refs under a namespace as scratch pairs.
/// Why:
/// the workload lists the scratch pairs and the recovered pairs during its recovery read.
use crate::scenario_kept_evidence_reads::{
    recovered_kept_references,
    side_refs,
};
/// What:
/// `settled_kept_references` waits for the service to settle `cli-git/kept` refs before the read.
/// Why:
/// the workload settles kept references before it reads them after recovery.
use crate::scenario_kept_evidence_settle::settled_kept_references;
/// What:
/// `KeptReferenceVerdictInput` is the record of kept,
/// recovered and scratch refs the judge reads.
/// Why:
/// the workload builds one of these to pass to `judge_kept_references`.
use crate::scenario_kept_evidence_types::KeptReferenceVerdictInput;
/// Import the worker plan receiver used by finish_all.
/// What:
///     `finish_all` awaits every started attempt and records each in the ledger.
/// Why:
///     Both agents settle concurrently and return records in start order.
use crate::scenario_worker_plans_workers::finish_all;
/// Import serde serialization for compact JSON details.
/// What:
///     `Serialize` lets scratch reference details serialize as `JSON.stringify` does.
/// Why:
///     The no-scratch detail prints the scratch pair array.
use serde::Serialize;
/// Import the workload constants.
/// What:
///     `FILE_BYTES` is the exact target size of rewritten files.
/// Why:
///     Every phase-kill write passes this size.
use crate::workload_service_death_operations::FILE_BYTES;
/// Import the service operation boundary.
/// What:
///     `ServiceDeathService` supplies armed restart,
///     restart-after-exit,
///     log and recovery operations.
/// Why:
///     The phase-kill flow arms a fault and restarts after the fault fires.
use crate::workload_service_death_operations::ServiceDeathService;

/// What:
///  Serialize one expectation detail value as compact JSON.
/// Why:
///  The scratch-reference failure detail prints the pairs the way `JSON.stringify` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(scratch)
/// ```
fn compact_json<T: Serialize + ?Sized>(value: &T) -> Result<String, String> {
    return serde_json::to_string(value).map_err(|error| return error.to_string());
}

/// What:
///  Recover with a status command and a follow-up explicit commit.
/// Why:
///  Both the phase-kill and service-kill scenarios end with this recovery sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWrapper({ ...context, label: 'recovery status', args: ['status', '--short'], mustSucceed: true });
/// await writeWorktree({ ...context, path: 'follow-up.txt', bytes: synthesizeText({ random: context.random.fork('follow-up'), size: FILE_BYTES }) });
/// const followUp = await (await startAttempt({ ...context, label: 'follow-up', paths: ['follow-up.txt'], mode: 'explicit' })).finished;
/// return [allSucceeded({ name: 'follow-up-commit-succeeds', attempts: [followUp] })];
/// ```
///
/// # Errors
///  Returns the first rejected status,
///  write,
///  start or settlement operation.
pub(crate) async fn recover_and_commit(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let status_arguments: Vec<String> = vec![String::from("status"), String::from("--short")];
    let _status_outcome = run_wrapper(
        process,
        repository,
        ledger,
        "recovery status",
        status_arguments.as_slice(),
        true,
    )
    .await?;
    let mut child: SeededRandom = random.fork("follow-up");
    let bytes: Vec<u8> = synthesize_text(&mut child, FILE_BYTES)
        .map_err(|error| return error.message().to_owned())?;
    write_worktree(
        repository,
        ledger,
        "follow-up.txt",
        Some(bytes.as_slice()),
    )
    .await?;
    let paths: Vec<String> = vec![String::from("follow-up.txt")];
    let environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    let attempt: StartedAttempt = start_attempt(
        process,
        repository,
        "follow-up",
        paths.as_slice(),
        crate::concurrent_report_ledger_model::AttemptMode::Explicit,
        &environment,
        &extra_arguments,
    )
    .await?;
    let record = attempt.finish(ledger).await?;
    let attempts: Vec<_> = vec![record];
    return Ok(vec![all_succeeded(
        "follow-up-commit-succeeds",
        attempts.as_slice(),
    )]);
}

/// What:
///  Rewrite one path with seeded bytes and record the write.
/// Why:
///  Victim and bystander files use one fork per path and the shared file size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeWorktree({ ...context, path, bytes: synthesizeText({ random: context.random.fork(path), size: FILE_BYTES }) });
/// ```
pub(crate) async fn rewrite_path(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    fork_label: &str,
    path: &str,
) -> Result<(), String> {
    let mut child: SeededRandom = random.fork(fork_label);
    let bytes: Vec<u8> = synthesize_text(&mut child, FILE_BYTES)
        .map_err(|error| return error.message().to_owned())?;
    return write_worktree(repository, ledger, path, Some(bytes.as_slice())).await;
}

/// What:
///  Run one phase-kill fault point through arm,
///  commit,
///  restart and recovery.
/// Why:
///  The five named points differ only in the fault word and expected kept state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await killServiceAt({ context, point });
/// ```
///
/// # Errors
///  Returns the first rejected service,
///  write,
///  launch,
///  settlement or kept-evidence operation.
pub(crate) async fn run_phase_kill<S, R>(
    point: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    runner: &R,
) -> Result<Expectations, String>
where
    S: ServiceDeathService + ?Sized,
    R: RunningRealGit + ?Sized,
{
    let repository: &ScenarioRepository = context.repository;
    let ledger: &mut WorkloadLedger = context.ledger;
    let random: &mut SeededRandom = context.random;
    service.restart(Some(point)).await?;
    rewrite_path(repository, ledger, random, "victim.txt", "victim.txt").await?;
    rewrite_path(repository, ledger, random, "bystander.txt", "bystander.txt").await?;
    let mut restarted: std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), String>> + Send + '_>,
    > = service.restart_after_exit();
    let empty_environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    let victim_paths: Vec<String> = vec![String::from("victim.txt")];
    let bystander_paths: Vec<String> = vec![String::from("bystander.txt")];
    let (victim, bystander): (StartedAttempt, StartedAttempt) = tokio::try_join!(
        start_attempt(
            process,
            repository,
            "victim",
            victim_paths.as_slice(),
            crate::concurrent_report_ledger_model::AttemptMode::Explicit,
            &empty_environment,
            &extra_arguments,
        ),
        start_attempt(
            process,
            repository,
            "bystander",
            bystander_paths.as_slice(),
            crate::concurrent_report_ledger_model::AttemptMode::Explicit,
            &empty_environment,
            &extra_arguments,
        ),
    )?;
    let tokens: Vec<String> = vec![
        victim.token().to_owned(),
        bystander.token().to_owned(),
    ];
    let attempts: Vec<StartedAttempt> = vec![victim, bystander];
    let mut finish_future = Box::pin(finish_all(attempts.as_slice(), ledger));
    let mut restart_result: Option<Result<(), String>> = None;
    let settled = loop {
        tokio::select! {
            result = &mut finish_future => break result.map_err(|error| return error.message().to_owned())?,
            result = &mut restarted, if restart_result.is_none() => {
                restart_result = Some(result);
            }
        }
    };
    drop(finish_future);
    let fired: bool = service.log().contains(format!("test fault at {point}").as_str());
    if fired {
        if let Some(result) = restart_result {
            result?;
        } else {
            restarted.await?;
        }
    }
    let recovered: Expectations =
        recover_and_commit(repository, ledger, random, process).await?;
    let scratch = side_refs(runner, repository, SCRATCH_REFERENCE_NAMESPACE).await?;
    let before_the_branch_moved: bool =
        point == "after-objects" || point == "after-intent";
    let settled_refs =
        settled_kept_references(runner, repository).await?;
    let service_log: String = service.log();
    let during_recovery = recovered_kept_references(
        runner,
        repository,
        before_the_branch_moved,
        service_log.as_str(),
    )
    .await?;
    let mut expectations: Expectations = Vec::new();
    expectations.push(ExpectationObservation {
        name: String::from("service-fault-fired"),
        holds: fired,
        detail: format!("the service never reached {point}: {service_log}"),
    });
    expectations.push(all_succeeded(
        "agents-succeed-after-restart",
        settled.as_slice(),
    ));
    expectations.extend(recovered);
    let scratch_json: String = compact_json(scratch.as_slice())?;
    expectations.push(ExpectationObservation {
        name: String::from("no-scratch-reference-left"),
        holds: scratch.is_empty(),
        detail: format!(
            "the restart left {} scratch references: {scratch_json}",
            scratch.len()
        ),
    });
    let judge_input: KeptReferenceVerdictInput = KeptReferenceVerdictInput {
        before_the_branch_moved,
        during_recovery,
        final_references: settled_refs.kept,
        pruned: settled_refs.pruned,
        reachable: settled_refs.reachable,
        tokens,
    };
    expectations.extend(judge_kept_references(&judge_input));
    return Ok(expectations);
}
