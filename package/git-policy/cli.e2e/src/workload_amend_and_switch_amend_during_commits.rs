//! What:
//!  The amend-during-commits workload with concurrent explicit-path bystanders.
//! Why:
//!  One agent amends `amend.txt` while three bystanders commit disjoint files,
//!  so the amend must replace its requested base or land safely on the moved branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await amendDuringCommits.run(context)
//! ```

/// Import the expectation helpers.
/// What:
///     `all_succeeded` checks the bystander exits and `amend_landed_safely` judges the amend.
/// Why:
///     The scenario returns both named expectations in report order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-model-fixture.ts';
/// import { amendLandedSafely } from './scenario-expectation-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// What:
///  `Expectations` is the list of named expectations a workload answers,
///  and `ScenarioContext` is the handles it receives:
///  repository,
///  ledger,
///  seeded source,
///  trace and Git version.
///  Its sibling `all_succeeded` above checks the bystander exits.
/// Why:
///  the workload below runs through the common scenario context contract and answers
///  the two expectations for the amend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations, ScenarioContext } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the observation read boundary.
/// What:
///     `ObservationRepositoryReads` supplies the amend evidence reads.
/// Why:
///     The amend landing check is generic over that actual evidence boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::ObservationRepositoryReads;
/// Import the attempt mode and process boundary.
/// What:
///     `AttemptMode::Amend` names the amend selection,
///     and the process starts the wrapper commits.
/// Why:
///     The amend uses the explicit unable-to-race worker launch path.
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
///  the workload below starts the amend and the three bystanders through this boundary,
///  and the bystanders are explicit-path commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the live repository model.
/// What:
///     `ScenarioRepository` is the ready repository the workload mutates and observes.
/// Why:
///     The context is specialized to the live repository record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the attempt start helper.
/// What:
///     `start_attempt` launches the amend through the wrapper boundary.
/// Why:
///     The amend starts beside the bystander workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// Import the worktree writer.
/// What:
///     `write_worktree` writes replacement amend bytes and records them in the ledger.
/// Why:
///     The amend captures those bytes when it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the worker plan helpers.
/// What:
///     `disjoint_plans`,
/// `finish_all`,
/// `rewrite_paths`,
/// `start_workers` and `WorkerPlan` run the bystander commits.
/// Why:
///     Reusing them keeps plans,
///     rewrites,
///     jitter and settlement identical to the suite helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans, finishAll, rewritePaths, startWorkers } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    disjoint_plans,
    finish_all,
    rewrite_paths,
    start_workers,
};
/// Import the amend setup and expectation helpers.
/// What:
///     `commit_amend_base` creates the replaceable base and `amend_landed_safely` judges the landing.
/// Why:
///     Both are shared with the baseline amend workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitAmendBase } from './scenario-setup-fixture.ts';
/// import { amendLandedSafely } from './scenario-expectation-fixture.ts';
/// ```
use crate::scenario_expectations::amend_landed_safely;
/// What:
///  `commit_amend_base` creates the commit the amend replaces by explicit path.
///  Its sibling `amend_landed_safely` above judges where the amend landed.
/// Why:
///  the workload below calls it first,
///  and the baseline amend workload calls the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitAmendBase } from './scenario-setup-fixture.ts';
/// ```
use crate::scenario_preparation_amend_base::commit_amend_base;
/// Import the repository option paths and bystander count.
/// What:
///     `AMEND_PATH` and `BYSTANDERS` define the files and worker count.
/// Why:
///     The workload mutates the same paths the options seeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYSTANDERS = 3;
/// const path = 'amend.txt';
/// ```
use crate::workload_amend_and_switch_repository_options::{
    AMEND_PATH,
    BYSTANDERS,
};
/// Import the repository command runner adapter.
/// What:
///     `WorkloadRepositoryRunner` adapts the process for `commit_amend_base`.
/// Why:
///     The amend base setup issues real Git commands through that trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
/// ```
use crate::workload_amend_and_switch_runner::WorkloadRepositoryRunner;
/// Import deterministic synthetic text generation.
/// What:
///     `synthesize_text` produces the 300-byte replacement amend bytes.
/// Why:
///     The amend attempt captures exactly those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the ordered environment map type.
/// What:
///     `BTreeMap` builds the empty extra environment for the amend attempt.
/// Why:
///     `start_attempt` takes one environment addition map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = {};
/// ```
use std::collections::BTreeMap;

/// What:
///  Text size of the amend-during-commits replacement bytes.
/// Why:
///  The TypeScript scenario writes 300 bytes of synthesized text for `amend.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 300;
/// ```
const AMEND_FILE_BYTES: f64 = 300.0;

/// What:
///  Expectation name for the three bystander attempts.
/// Why:
///  The captured expectation list names the bystander check `bystanders-succeed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'bystanders-succeed'
/// ```
pub const BYSTANDERS_SUCCEED_NAME: &str = "bystanders-succeed";

/// What:
///  Run the amend-during-commits workload.
/// Why:
///  Commits a replaceable base,
///  rewrites the bystander files and amend bytes,
///  then starts bystanders and amend together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await amendDuringCommits.run(context)
/// ```
///
/// # Errors
///  Returns the failed base commit,
///  rewrite,
///  start,
///  settlement or amend expectation message.
pub async fn run_amend_during_commits<Reads: ObservationRepositoryReads + Sync + ?Sized>(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    reads: &Reads,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    // What: Borrow the process as a repository command runner.
    // Why: The base setup helper uses the repository runner trait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
    // ```
    let runner: WorkloadRepositoryRunner<'_> = WorkloadRepositoryRunner::new(process);
    // What: Commit and push the token-free base the amend may replace.
    // Why: The landing check compares the amend against this base.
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
    // What: Build one explicit-path plan per bystander.
    // Why: Each bystander owns one disjoint `w-<index>.txt` file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(BYSTANDERS);
    // ```
    let plans: Vec<WorkerPlan> = disjoint_plans(BYSTANDERS);
    // What: Rewrite every planned path with fresh seeded text.
    // Why: The bystander attempts capture and commit those bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewritePaths({ context, plans });
    // ```
    rewrite_paths(
        context.repository,
        &mut *context.ledger,
        &*context.random,
        plans.as_slice(),
    )
    .await
    .map_err(|error| return error.message().to_owned())?;
    // What: Fork the amend label and synthesize replacement bytes.
    // Why: The amend attempt captures exactly these bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = synthesizeText({ random: context.random.fork('amend'), size: 300 });
    // ```
    let mut amend_random = context.random.fork("amend");
    let bytes: Vec<u8> = synthesize_text(&mut amend_random, AMEND_FILE_BYTES)
        .map_err(|error| return error.message().to_owned())?;
    // What: Write the replacement bytes into the amend path.
    // Why: The amend commit will capture worktree bytes at start.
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
    // What: Build the amend path list and empty attempt additions.
    // Why: The amend starts with no extra environment or arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['amend.txt'];
    // const env = {};
    // const extraArgs = [];
    // ```
    let amend_paths: Vec<String> = vec![AMEND_PATH.to_owned()];
    let amend_environment: BTreeMap<String, String> = BTreeMap::new();
    let amend_arguments: Vec<String> = Vec::new();
    // What: Start bystander workers and the amend attempt together.
    // Why: Both start at once before waiting for either result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [bystanders, amend] = await Promise.all([
    //   startWorkers({ context, plans, maxJitterMs }),
    //   startAttempt({ ...context, label: 'amend', paths: ['amend.txt'], mode: 'amend' }),
    // ]);
    // ```
    let (bystanders_result, amend_result) = tokio::join!(
        start_workers(
            process,
            context.repository,
            &*context.random,
            plans.as_slice(),
            max_jitter_ms,
        ),
        start_attempt(
            process,
            context.repository,
            "amend",
            amend_paths.as_slice(),
            AttemptMode::Amend,
            &amend_environment,
            &amend_arguments,
        ),
    );
    // What: Unwrap the bystander starts or return the seeded or process refusal message.
    // Why: Both start futures finish before this check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bystanders = bystandersResult;
    // ```
    let bystanders = bystanders_result.map_err(|error| return error.message().to_owned())?;
    // What: Unwrap the amend start handle or return its refusal message.
    // Why: The handle carries the amend token and process outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amend = amendResult;
    // ```
    let amend = amend_result?;
    // What: Await every bystander and record the finished attempts.
    // Why: The bystander expectation checks all outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = await finishAll(bystanders);
    // ```
    let finished = finish_all(bystanders.as_slice(), &mut *context.ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    // What: Await and record the amend attempt.
    // Why: The amend expectation reads its outcome and captured paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amendRecord = await amend.finished;
    // ```
    let amend_record = amend.finish(&mut *context.ledger).await?;
    // What: Build the bystander success expectation.
    // Why: It reports every non-zero bystander exit in plan order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bystandersSucceeded = allSucceeded({ name: 'bystanders-succeed', attempts: finished });
    // ```
    let bystanders_succeeded = all_succeeded(BYSTANDERS_SUCCEED_NAME, finished.as_slice());
    // What: Judge the amend landing through the shared expectation.
    // Why: It preserves moved and unmoved amend acceptance rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amendSafe = await amendLandedSafely({ repository, amend: amendRecord, requestedBase });
    // ```
    let amend_safe = amend_landed_safely(
        reads,
        context.repository,
        &amend_record,
        requested_base.as_str(),
    )
    .await?;
    // What: Return both expectations in report order.
    // Why: The suite compares the expectation names and order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [bystandersSucceeded, amendSafe];
    // ```
    return Ok(vec![bystanders_succeeded, amend_safe]);
}
