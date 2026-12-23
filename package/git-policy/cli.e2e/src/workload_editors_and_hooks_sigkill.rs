//! What:
//!  Kill-after-landing baseline workload and its expectation helpers.
//! Why:
//!  The scenario lands one commit,
//!  waits for its push record,
//!  kills the client,
//!  ages abandoned scratch trees and commits a follow-up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sigkillAfterLanding run callback
//! ```

/// Import the shared expectation records.
/// What:
///     `ExpectationObservation` carries one named expectation and `Expectations` is the returned list.
/// Why:
///     The kill baseline reports arrival,
/// landed token and follow-up expectations in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [{ name: 'victim-reached-point', ... }, { name: 'killed-commit-landed-once', ... }, allSucceeded(...)];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// What:
/// `all_succeeded` checks the bystander exits and builds their expectation.
/// Why:
/// the sigkill workload answers one expectation for the bystanders beside the killed client.
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// What:
/// `Expectations` is the named expectation list a workload answers.
/// Why:
/// the sigkill workload returns its list in this type.
use crate::concurrent_catalog_scenario_types::Expectations;

/// Import the ledger and attempt records.
/// What:
///     `WorkloadLedger` records writes,
/// attempts and the recovery auxiliary,
/// and `AttemptRecord` carries the settled victim and follow-up.
/// Why:
///     The workload updates the shared ledger through existing helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
/// `AttemptMode` names how an attempt selected its content and `AttemptRecord` is the ledger's record of one finished attempt.
/// Why:
/// the sigkill workload reads the recorded attempts to reach its verdict.
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};

/// Import the work-record repository view and push wait.
/// What:
///     `WorkRecordRepository` borrows the Git directories,
/// and `wait_for_push_record` polls with the recorded timeout and poll bounds.
/// Why:
///     The victim arrival decision reuses the captured wait implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForPushRecord } from './work-record-fixture.ts';
/// ```
use crate::concurrent_report_work_record::WorkRecordRepository;
/// What:
/// the push-record wait and its observation and outcome types:
/// `PushRecordObservation`,
/// `PushRecordWait` and `wait_for_push_record`.
/// Why:
/// the sigkill workload waits for its victim's push record with the captured timeout and poll bounds.
use crate::concurrent_report_work_record_wait::{
    PushRecordObservation,
    PushRecordWait,
    wait_for_push_record,
};

/// Import the live scenario repository.
/// What:
///     `ScenarioRepository` supplies the worktree,
/// Git directories and branch.
/// Why:
///     The scenario writes both paths,
///  ages scratch trees and reads work records there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the commit and auxiliary helpers.
/// What:
///     `start_attempt` launches both commits,
/// `run_wrapper` records the recovery status command,
/// and `write_worktree` records both writes.
/// Why:
///     The baseline composes those existing operations in TypeScript order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWrapper, startAttempt, writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::{
    run_wrapper,
    start_attempt,
};
/// What:
/// `ConcurrentWorkerProcess` is the injectable boundary that starts one wrapper commit.
/// Why:
/// the sigkill workload starts its victim and bystander commits through it.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `ConcurrentWorkerRepository` is the repository metadata trait a worker invocation reads.
/// Why:
/// the sigkill workload reads the worktree and environments through it.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// What:
/// `write_worktree` writes one file's replacement bytes into the worktree and records them in the ledger.
/// Why:
/// the sigkill workload writes its attempt files through it before starting the commits.
use crate::concurrent_worker_worktree::write_worktree;

/// Import the scratch tree helpers and work settlement.
/// What:
///     `age_abandoned_scratch_trees` dates abandoned trees,
/// `wait_for_scratch_trees_collected` waits for the sweep,
/// and `settle_service_work` waits for after-commit records.
/// Why:
///     The follow-up commit expects both the recovered work and scratch cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ageAbandonedScratchTrees, waitForScratchTreesCollected } from './leftover-fixture.ts';
/// import { settleServiceWork } from './service-settle-fixture.ts';
/// ```
use crate::concurrent_leftovers_scratch_age::{
    age_abandoned_scratch_trees,
    wait_for_scratch_trees_collected,
};
/// What:
/// `settle_service_work` waits until a repository's outstanding service work has settled.
/// Why:
/// the sigkill workload settles the service before it restricts what landed.
use crate::scenario_claim_settlement::settle_service_work;

/// Import the seeded source and synthetic text generator.
/// What:
///     `SeededRandom` forks `a` and `b`,
/// and `synthesize_text` builds their 400-byte files.
/// Why:
///     The write bytes must match the captured seed workload digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
/// `synthesize_text` builds deterministic file bytes from a seeded source.
/// Why:
/// the sigkill workload writes synthesized attempt bytes through it.
use crate::trace_replay_content::synthesize_text;

/// Import the landed commit lookup through the process adapter.
/// What:
///     `landed_commit_text` returns the commits carrying the victim token.
/// Why:
///     The killed commit expectation checks that token names exactly one commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { landedCommit } from './landed-commit-fixture.ts';
/// ```
use super::git_process::landed_commit_text;

/// Import the wrapper's JavaScript-compatible trim.
/// What:
///     `trim_javascript` applies the second trim after the landed commit query.
/// Why:
///     The TypeScript calls `.trim()` on the already trimmed landed commit result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await landedCommit({ context, attempt: victimRecord })).trim()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// Import the scenario labels,
/// paths and expectation names.
/// What:
///     These constants pin the exact text of the captured scenario.
/// Why:
///     Expectations and attempt labels must match the TypeScript reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const KILLED_LABEL = 'killed'; const FOLLOW_UP_LABEL = 'follow-up'; ...
/// ```
use super::workload_editors_and_hooks_scenario_names::{
    FILE_BYTES,
    FIRST_PATH,
    FOLLOW_UP_COMMIT_SUCCEEDS_NAME,
    FOLLOW_UP_LABEL,
    KILLED_COMMIT_LANDED_ONCE_NAME,
    KILLED_LABEL,
    RECOVERY_STATUS_LABEL,
    SECOND_PATH,
    VICTIM_REACHED_POINT_NAME,
};

/// What:
///  Synthesize one 400-byte file from a forked workload source.
/// Why:
///  Both written files use the baseline's exact target size and seeded fork labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// synthesizeText({ random: context.random.fork(label), size: FILE_BYTES })
/// ```
fn synthesized_file(
    random: &SeededRandom,
    label: &str,
) -> Result<Vec<u8>, String> {
    let mut source: SeededRandom = random.fork(label);
    return synthesize_text(&mut source, FILE_BYTES)
        .map_err(|error| return error.to_string());
}

/// What:
///  Build the victim arrival expectation for one wait result.
/// Why:
///  The timeout branch is judged here so tests can cover it without waiting sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'victim-reached-point', holds: arrival !== 'timeout', detail: `victim ${arrival} before its push record appeared` }
/// ```
pub(crate) fn victim_reached_expectation(
    arrival: PushRecordWait,
) -> ExpectationObservation {
    return ExpectationObservation {
        name: VICTIM_REACHED_POINT_NAME.to_owned(),
        holds: arrival != PushRecordWait::Timeout,
        detail: format!(
            "victim {} before its push record appeared",
            arrival.as_str()
        ),
    };
}

/// What:
///  Build the unique landed commit expectation for one landed lookup result.
/// Why:
///  Empty and multiline outputs are judged here so every branch is testable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   name: 'killed-commit-landed-once',
///   holds: (landed !== '') && (!landed.includes('\n')),
///   detail: `the killed commit's token names ${landed === '' ? 'no commit' : 'several commits'}`,
/// }
/// ```
pub(crate) fn killed_commit_landed_once_expectation(
    landed: &str,
) -> ExpectationObservation {
    let names_one: bool = !landed.is_empty() && !landed.contains('\n');
    let named: &str = if landed.is_empty() {
        "no commit"
    } else {
        "several commits"
    };
    return ExpectationObservation {
        name: KILLED_COMMIT_LANDED_ONCE_NAME.to_owned(),
        holds: names_one,
        detail: format!("the killed commit's token names {named}"),
    };
}

/// What:
///  Run the kill-after-landing baseline workload.
/// Why:
///  The workload lands the victim,
///  waits for its push record,
///  kills it,
///  recovers and lands the follow-up commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeWorktree({ ...context, path: 'a.txt', bytes: synthesizeText({ random: context.random.fork('a'), size: FILE_BYTES }) });
/// const victim = await startAttempt({ ...context, label: 'killed', paths: ['a.txt'], mode: 'explicit' });
/// const arrival = await waitForPushRecord({ repository: context.repository, running: victim.running });
/// victim.kill();
/// const victimRecord = await victim.finished;
/// await ageAbandonedScratchTrees(context.repository);
/// await runWrapper({ ...context, label: 'recovery status', args: ['status', '--short'], mustSucceed: true });
/// await writeWorktree({ ...context, path: 'b.txt', bytes: synthesizeText({ random: context.random.fork('b'), size: FILE_BYTES }) });
/// const followUp = await (await startAttempt({ ...context, label: 'follow-up', paths: ['b.txt'], mode: 'explicit' })).finished;
/// await settleServiceWork(context.repository.gitDir);
/// await waitForScratchTreesCollected(context.repository);
/// const landed = (await landedCommit({ context, attempt: victimRecord })).trim();
/// return [
///   { name: 'victim-reached-point', holds: arrival !== 'timeout', detail: `victim ${arrival} before its push record appeared` },
///   { name: 'killed-commit-landed-once', holds: (landed !== '') && (!landed.includes('\n')), detail: `the killed commit's token names ${landed === '' ? 'no commit' : 'several commits'}` },
///   allSucceeded({ name: 'follow-up-commit-succeeds', attempts: [followUp] }),
/// ];
/// ```
pub(super) async fn run_sigkill_after_landing(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    let first_bytes: Vec<u8> = synthesized_file(random, "a")?;
    write_worktree(
        repository as &dyn ConcurrentWorkerRepository,
        ledger,
        FIRST_PATH,
        Some(first_bytes.as_slice()),
    )
    .await?;
    let empty_environment = std::collections::BTreeMap::new();
    let no_extra_arguments: Vec<String> = Vec::new();
    let victim_paths: Vec<String> = vec![FIRST_PATH.to_owned()];
    let victim = start_attempt(
        process,
        repository,
        KILLED_LABEL,
        victim_paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &no_extra_arguments,
    )
    .await?;
    let work_repository: WorkRecordRepository<'_> = WorkRecordRepository {
        git_dir: repository.git_dir.as_path(),
        common_dir: repository.common_dir.as_path(),
        branch: repository.branch.as_str(),
    };
    let is_settled = || return victim.running().is_settled();
    let observation: PushRecordObservation<'_> =
        PushRecordObservation::Running { is_settled: &is_settled };
    let arrival: PushRecordWait = wait_for_push_record(&work_repository, &observation)
        .map_err(|error| return error.to_string())?;
    victim.kill().await?;
    let victim_record: AttemptRecord = victim.finish(ledger).await?;
    age_abandoned_scratch_trees(repository.common_dir.as_path()).await?;
    let status_arguments: Vec<String> = vec![
        String::from("status"),
        String::from("--short"),
    ];
    let _status_outcome = run_wrapper(
        process,
        repository as &dyn ConcurrentWorkerRepository,
        ledger,
        RECOVERY_STATUS_LABEL,
        status_arguments.as_slice(),
        true,
    )
    .await?;
    let second_bytes: Vec<u8> = synthesized_file(random, "b")?;
    write_worktree(
        repository as &dyn ConcurrentWorkerRepository,
        ledger,
        SECOND_PATH,
        Some(second_bytes.as_slice()),
    )
    .await?;
    let follow_up_paths: Vec<String> = vec![SECOND_PATH.to_owned()];
    let follow_up_started = start_attempt(
        process,
        repository,
        FOLLOW_UP_LABEL,
        follow_up_paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &no_extra_arguments,
    )
    .await?;
    let follow_up: AttemptRecord = follow_up_started.finish(ledger).await?;
    let _outstanding = settle_service_work(repository.git_dir.as_path())
        .await
        .map_err(|error| return error.to_string())?;
    let _remaining_trees =
        wait_for_scratch_trees_collected(repository.common_dir.as_path()).await?;
    let landed_output: String =
        landed_commit_text(repository, process, &victim_record).await?;
    let landed: String = trim_javascript(landed_output.as_str()).to_owned();
    return Ok(vec![
        victim_reached_expectation(arrival),
        killed_commit_landed_once_expectation(landed.as_str()),
        all_succeeded(FOLLOW_UP_COMMIT_SUCCEEDS_NAME, &[follow_up]),
    ]);
}
