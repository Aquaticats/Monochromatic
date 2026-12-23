//! What:
//!  The baseline amend and partially staged index commit workloads.
//! Why:
//!  These two single-commit baselines rewrite history or commit an index entry without racing any other agent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { amend, lintStaged } from './scenario-baseline-amend-fixture.ts';
//! ```

/// Import the expectation helper that checks every attempt exited zero.
/// What:
///     `all_succeeded` builds the `all-commits-succeed` expectation.
/// Why:
///     Both baseline workloads return that expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// Import the scenario context and expectation list types.
/// What:
///     `ScenarioContext` carries repository,
///     ledger and seeded source,
///     and `Expectations` is the returned list.
/// Why:
///     Workloads run through the common scenario context contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the observation read boundary for amend evidence.
/// What:
///     `ObservationRepositoryReads` supplies the Git reads `amendLandedSafely` performs.
/// Why:
///     The amend baseline judges its landing through the shared expectation module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::ObservationRepositoryReads;
/// Import the live repository model.
/// What:
///     `ScenarioRepository` is the ready repository record the workload receives.
/// Why:
///     The context is specialized to the live repository type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the attempt mode and process boundary.
/// What:
///     `AttemptMode` selects amend or index commits,
///     and `ConcurrentWorkerProcess` starts the wrapper.
/// Why:
///     Both baseline attempts launch through the existing worker helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptMode } from './ledger-fixture.ts';
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptMode;
/// What:
///  `ConcurrentWorkerProcess` is the injectable boundary that starts one wrapper commit
///  and answers its process handle,
///  so a workload's commits run through the shared supervisor or a recording stand-in.
///  Its sibling `AttemptMode` above names how the attempt selects its content.
/// Why:
///  the baseline amend workload starts its amend through this boundary,
///  and the runner trait it builds wraps that one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the attempt start helper.
/// What:
///     `start_attempt` captures paths and head and launches the wrapper commit.
/// Why:
///     The baseline records the attempt through the same launch path as every scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// Import the worktree file writer.
/// What:
///     `write_worktree` writes bytes and records harness intent in the ledger.
/// Why:
///     The amend baseline writes new bytes before amending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the amend options paths and the runner adapter.
/// What:
///     The path constants identify the scenarios' repository files.
/// Why:
///     Workload code reads the same names the options seeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = 'amend.txt';
/// ```
use crate::workload_amend_and_switch_repository_options::{
    AMEND_PATH,
    LINT_STAGED_PATH,
};
/// Import the injected process repository runner.
/// What:
///     `WorkloadRepositoryRunner` adapts the process boundary for real-Git helpers.
/// Why:
///     `commit_amend_base` issues real Git commands through that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
/// ```
use crate::workload_amend_and_switch_runner::WorkloadRepositoryRunner;
/// Import the amend base setup helper.
/// What:
///     `commit_amend_base` commits and pushes the token-free base an amend replaces.
/// Why:
///     The baseline amend workload must know which commit it asked to replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitAmendBase } from './scenario-setup-fixture.ts';
/// ```
use crate::scenario_preparation_amend_base::commit_amend_base;
/// Import the partial staging setup helper.
/// What:
///     `stage_partially` stages synthesized bytes and leaves a different worktree tail.
/// Why:
///     The lint-staged baseline commits an index entry distinct from the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stagePartially } from './scenario-setup-fixture.ts';
/// ```
use crate::scenario_preparation_partial_staging::stage_partially;
/// Import the amend landing expectation helper.
/// What:
///     `amend_landed_safely` checks the amend replaced or moved past its requested base.
/// Why:
///     The baseline returns that named expectation beside the attempt check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { amendLandedSafely } from './scenario-expectation-fixture.ts';
/// ```
use crate::scenario_expectations::amend_landed_safely;
/// Import deterministic synthetic text generation.
/// What:
///     `synthesize_text` produces the new bytes the amend baseline writes.
/// Why:
///     The captured workload uses exactly 400-byte synthesized text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the ordered child environment map type.
/// What:
///     `BTreeMap` stores the empty extra environment for an attempt.
/// Why:
///     `start_attempt` takes one environment addition map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = {};
/// ```
use std::collections::BTreeMap;

/// What:
///  Text size of the amend baseline's replacement bytes.
/// Why:
///  The TypeScript baseline writes 400 bytes of synthesized text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 400;
/// ```
const BASELINE_FILE_BYTES: f64 = 400.0;

/// What:
///  Run the baseline amend workload.
/// Why:
///  Commits a token-free base,
///  writes new bytes and amends it through the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await amend.run(context)
/// ```
///
/// # Errors
///  Returns the failed setup,
///  write,
///  launch,
///  settlement or landing read message.
pub async fn run_baseline_amend<Reads: ObservationRepositoryReads + Sync + ?Sized>(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    reads: &Reads,
) -> Result<Expectations, String> {
    // What: Borrow the process boundary as a real-Git command runner.
    // Why: The amend base setup helper issues real Git commands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
    // ```
    let runner: WorkloadRepositoryRunner<'_> = WorkloadRepositoryRunner::new(process);
    // What: Commit and push the commit the amend asks to replace.
    // Why: The landing check compares the amend against that base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requestedBase = await commitAmendBase({ context, path: 'amend.txt' });
    // ```
    let requested_base: String = commit_amend_base(
        &runner,
        context.repository,
        &mut *context.ledger,
        &*context.random,
        AMEND_PATH,
    )
    .await?;
    // What: Fork the amend label from the scenario source.
    // Why: Replacement bytes depend on the `amend` child source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amendRandom = context.random.fork('amend');
    // ```
    let mut amend_random = context.random.fork("amend");
    // What: Synthesize the 400-byte replacement text.
    // Why: The attempt captures exactly these bytes at launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = synthesizeText({ random: amendRandom, size: 400 });
    // ```
    let bytes: Vec<u8> = synthesize_text(&mut amend_random, BASELINE_FILE_BYTES)
        .map_err(|error| return error.message().to_owned())?;
    // What: Write the replacement bytes into the worktree.
    // Why: The amend attempt captures and commits them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'amend.txt', bytes });
    // ```
    write_worktree(
        context.repository,
        &mut *context.ledger,
        AMEND_PATH,
        Some(bytes.as_slice()),
    )
    .await?;
    // What: Start the amend attempt through the wrapper process boundary.
    // Why: Captures the path bytes and HEAD before starting Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await startAttempt({ ...context, label: 'amend', paths: ['amend.txt'], mode: 'amend' });
    // ```
    let attempt = start_attempt(
        process,
        context.repository,
        "amend",
        &[AMEND_PATH.to_owned()],
        AttemptMode::Amend,
        &BTreeMap::new(),
        &[],
    )
    .await?;
    // What: Await settlement and record the finished attempt.
    // Why: The expectation and landing check read that record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await attempt.finished;
    // ```
    let record = attempt.finish(&mut *context.ledger).await?;
    // What: Build the every-attempt-succeeded expectation.
    // Why: The baseline fails when the amend attempt exits non-zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const succeeded = allSucceeded({ name: 'all-commits-succeed', attempts: [record] });
    // ```
    let succeeded = all_succeeded(ALL_COMMITS_SUCCEED_NAME, std::slice::from_ref(&record));
    // What: Judge the landing through the shared amend expectation.
    // Why: It checks replacement or moved-branch safety and captured bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landed = await amendLandedSafely({ repository, amend: record, requestedBase });
    // ```
    let landed = amend_landed_safely(
        reads,
        context.repository,
        &record,
        requested_base.as_str(),
    )
    .await?;
    // What: Return both expectations in report order.
    // Why: The suite compares the returned list order and text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [succeeded, landed];
    // ```
    return Ok(vec![succeeded, landed]);
}

/// What:
///  Run the partially staged lint-staged baseline workload.
/// Why:
///  Stages part of `partial.txt` and commits the index entry in a linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lintStaged.run(context)
/// ```
///
/// # Errors
///  Returns the staging,
///  launch or settlement failure message.
pub async fn run_baseline_lint_staged(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
) -> Result<Expectations, String> {
    // What: Stage synthesized bytes and leave a different unstaged tail.
    // Why: The index commit must capture the staged bytes rather than the tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await stagePartially({ context, path: 'partial.txt' });
    // ```
    stage_partially(
        process,
        context.repository,
        &mut *context.ledger,
        &*context.random,
        LINT_STAGED_PATH,
    )
    .await?;
    // What: Start the index-mode commit attempt.
    // Why: Index mode captures stage-zero bytes and launches `commit --no-only`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await startAttempt({ ...context, label: 'lint-staged', paths: ['partial.txt'], mode: 'index' });
    // ```
    let attempt = start_attempt(
        process,
        context.repository,
        "lint-staged",
        &[LINT_STAGED_PATH.to_owned()],
        AttemptMode::Index,
        &BTreeMap::new(),
        &[],
    )
    .await?;
    // What: Await settlement and record the finished attempt.
    // Why: The success expectation checks its exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await attempt.finished;
    // ```
    let record = attempt.finish(&mut *context.ledger).await?;
    // What: Build the every-attempt-succeeded expectation.
    // Why: This baseline returns only that expectation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts: [record] })];
    // ```
    return Ok(vec![all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        &[record],
    )]);
}
