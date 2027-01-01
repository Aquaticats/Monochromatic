//! What:
//!  The interleaved index writer workload:
//!  four commits interleaved with four sequential `git add` runs.
//! Why:
//!  The scenario checks that every commit succeeds and every staged entry
//!  still holds the added worktree bytes after all agents settle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-index-writer-fixture.ts: indexHoldsWorktree, addAfter, launchInterleaved, indexWriters
//! ```

/// Import the scenario expectation and outcome records.
/// What:
///     `Expectations` is the returned expectation list and `ExpectationObservation` is one named holds record.
/// Why:
///     The workload returns the two exact expectation records of the scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture';
/// type Expectation = RunObservation['expectations'][number];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the all-succeeded expectation builder.
/// What:
///     `all_succeeded` reports each attempt that did not exit zero with its streams.
/// Why:
///     The scenario's first expectation is the shared all-commits-succeed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-expectation-fixture';
/// ```
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// Import the returned expectations alias.
/// What:
///     `Expectations` is `Vec<ExpectationObservation>`.
/// Why:
///     The public workload returns this exact list type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = readonly Expectation[];
/// ```
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the mutable scenario ledger.
/// What:
///     `WorkloadLedger` records worktree writes,
///     staged paths,
///     attempts and auxiliary commands.
/// Why:
///     Staging records and wrapper additions update the caller's ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the attempt and outcome records.
/// What:
///     `AttemptMode` selects explicit-path commits,
///     `AttemptRecord` is a finished attempt and `AuxiliaryRecord` is one finished wrapper command.
/// Why:
///     The workload records explicit commits and inspects the finished add records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture';
/// type AuxiliaryRecord = ...;
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    AuxiliaryRecord,
};
/// Import the live scenario repository.
/// What:
///     `ScenarioRepository` carries the worktree,
///     branch,
///     real Git path and environments.
/// Why:
///     The index check and wrapper commands run against the scenario's checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import attempt launch,
/// auxiliary wrapper runs and worktree writes.
/// What:
///     `start_attempt` launches a commit attempt,
///     `run_wrapper` runs one wrapper command and records it,
///     and `write_worktree` writes bytes and records the ledger intent.
/// Why:
///     These are the exact worker actions the TypeScript scenario composes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt, runWrapper, writeWorktree } from './worker-fixture';
/// ```
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    run_wrapper,
    start_attempt,
};
/// Import the worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts commands and answers checked queries.
/// Why:
///     No workload starts a process except through this injected trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the worker repository metadata trait for real-Git queries.
/// What:
///     `real_git_output` runs a real-Git command and returns standard output.
/// Why:
///     The index check reads the stage entry and worktree blob id through real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture';
/// ```
use crate::concurrent_worker_repository::real_git_output;
/// What:
///     `write_worktree` writes one file's replacement bytes into the worktree and records them in the ledger.
/// Why:
///     each index-writer agent writes its seeded file before it starts its commit.
use crate::concurrent_worker_worktree::write_worktree;
/// Import the scenario helper plans and seed byte size.
/// What:
///     `disjoint_plans` names one commit per worker file and `SEED_TEXT_BYTES` is the 1,200-byte rewrite target.
/// Why:
///     Committing agents take disjoint files with the shared worker plan helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans } from './scenario-helper-fixture';
/// const SEED_TEXT_BYTES = 1_200;
/// ```
use crate::scenario_worker_plans::{
    disjoint_plans,
    finish_all,
};
/// Import the deterministic seeded source.
/// What:
///     `SeededRandom` forks per path and supplies the interleave source.
/// Why:
///     Every seeded decision derives from the scenario's workload generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::SeededRandom;
/// Import seeded scheduling decisions.
/// What:
///     `interleave_sequences` merges the commit and staging sequences in a seeded order.
/// Why:
///     The scenario's only schedule decision is the per-seed interleaving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { interleaveSequences } from './seeded-schedule-fixture';
/// ```
use crate::seeded_schedule::interleave_sequences;
/// Import synthetic seeded text generation.
/// What:
///     `synthesize_text` generates canonical text bytes of a target size.
/// Why:
///     Each worker and staging path receives fresh seeded bytes before launches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the ordered map type for empty attempt environments.
/// What:
///     `BTreeMap<String, String>` is the sorted environment map.
/// Why:
///     Explicit commits pass no extra environment variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = {};
/// ```
use std::collections::BTreeMap;
/// Import the asynchronous channel that feeds the serial staging chain.
/// What:
///     `mpsc::unbounded_channel` carries staging paths from schedule steps to the add runner.
/// Why:
///     Adds wait for the previous add while commit launches keep following the schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // promise chain of addAfter calls
/// ```
use tokio::sync::mpsc;

/// What:
///  Committing agents and staging agents each.
/// Why:
///  Repository seed files and both interleave sequences use the same count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGENTS = 4;
/// ```
pub(crate) const INDEX_WRITER_AGENT_COUNT: f64 = 4.0;

/// What:
///  Text size of written files in bytes.
/// Why:
///  Every worker and staging file receives seeded text of this target size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 400;
/// ```
const INDEX_WRITER_FILE_BYTES: f64 = 400.0;

/// What:
///  Report whether the real index holds the worktree bytes of a path.
/// Why:
///  A staging entry lost after a racing commit would otherwise pass unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function indexHoldsWorktree({ context, path }) {
///   const [, stagedOid] = (await realGit({ repository, args: ['ls-files', '--stage', '--', path] })).split(' ');
///   const worktreeOid = (await realGit({ repository, args: ['hash-object', '--', path] })).trim();
///   return stagedOid === worktreeOid;
/// }
/// ```
async fn index_holds_worktree(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    path: &str,
) -> Result<bool, String> {
    // What: Read the stage-zero entry record for the path.
    // Why: The second space-separated field is the staged blob id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = await realGit({ repository, args: ['ls-files', '--stage', '--', path] });
    // ```
    let listed: String =
        real_git_output(process, repository, &["ls-files", "--stage", "--", path]).await?;
    // What: Take the staged blob id field when the entry exists.
    // Why: An untracked path has no second field and therefore holds no entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, stagedOid] = listed.split(' ');
    // ```
    let staged_oid: Option<&str> = listed.split(' ').nth(1);
    // What: Ask real Git to hash the current worktree bytes.
    // Why: Comparing the two ids proves the index still holds the added bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktreeOid = (await realGit({ repository, args: ['hash-object', '--', path] })).trim();
    // ```
    let worktree_output: String =
        real_git_output(process, repository, &["hash-object", "--", path]).await?;
    // What: Drop the trailing newline from the hash answer.
    // Why: The staged field has no newline, so the comparison needs both ids bare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktreeOid = output.trim();
    // ```
    let worktree_oid: &str = worktree_output.trim();
    // What: Report whether the index equals the worktree.
    // Why: Missing stage ids count as unequal because Option equality is false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stagedOid === worktreeOid;
    // ```
    return Ok(staged_oid == Some(worktree_oid));
}

/// What:
///  Write the commit and staging files with their seeded bytes.
/// Why:
///  Launch captures these bytes and the index check reads them after settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(paths.map(async (path) => writeWorktree({
///   ...context, path,
///   bytes: synthesizeText({ random: context.random.fork(path), size: 400 }),
/// })));
/// ```
async fn write_worker_files(
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    paths: &[String],
) -> Result<(), String> {
    for path in paths {
        // What: Fork one seeded source labeled by the repository path.
        // Why: The parent source never advances and each file gets distinct text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = random.fork(path);
        // ```
        let mut child: SeededRandom = random.fork(path.as_str());
        // What: Synthesize the fixed target size of canonical text.
        // Why: The TypeScript scenario writes 400 target bytes per file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = synthesizeText({ random: child, size: 400 });
        // ```
        let bytes: Vec<u8> = synthesize_text(&mut child, INDEX_WRITER_FILE_BYTES)
            .map_err(|error| return error.message().to_owned())?;
        // What: Write the bytes and record the harness intent.
        // Why: Observation compares the checkout against the ledger's last write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeWorktree({ repository, ledger, path, bytes });
        // ```
        write_worktree(repository, ledger, path.as_str(), Some(bytes.as_slice())).await?;
    }
    return Ok(());
}

/// What:
///  Launch commit attempts and chained staging runs in the seeded order.
/// Why:
///  Commits start in their scheduled step order while staging runs wait one after another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const order = interleaveSequences({ random: context.random.fork('interleave'), lengths: [4, 4] });
/// await order.reduce(async (previous, step) => { ... }, Promise.resolve());
/// ```
async fn launch_interleaved(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    staged: &[String],
) -> Result<Vec<AttemptRecord>, String> {
    // What: Build one explicit commit plan per worker file.
    // Why: Plans label `w0` through `w3` and each owns one `w-<index>.txt` path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(4);
    // ```
    let plans: Vec<crate::scenario_worker_plans::WorkerPlan> =
        disjoint_plans(INDEX_WRITER_AGENT_COUNT);
    // What: Fork the generator named `interleave`.
    // Why: The seeded schedule decision is independent of later draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scheduleRandom = context.random.fork('interleave');
    // ```
    let mut schedule_random: SeededRandom = random.fork("interleave");
    // What: Merge the commit and staging sequences into one order.
    // Why: Each actor keeps its own order while the steps interleave by seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = interleaveSequences({ random: scheduleRandom, lengths: [plans.length, staged.length] });
    // ```
    let order = interleave_sequences(
        &mut schedule_random,
        &[INDEX_WRITER_AGENT_COUNT, staged.len() as f64],
    )
    .map_err(|error| return error.message().to_owned())?;
    // What: Create the channel that carries staged paths to the serial add runner.
    // Why: Adds start as soon as the previous add settles while commit launches follow the schedule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const addQueue = []; // promise chain fed by reduce steps
    // ```
    let (open_sender, mut receiver) = mpsc::unbounded_channel::<String>();
    // What: Hold the sender in an optional slot so the schedule can close the channel.
    // Why: Closing the channel lets the add runner finish after the last queued path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sender = openQueue();
    // ```
    let mut sender_slot: Option<mpsc::UnboundedSender<String>> = Some(open_sender);
    // What: Prepare one shared empty environment and extra argument list for commits.
    // Why: Every explicit commit in this scenario adds no environment or options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = {};
    // const extraArgs = [];
    // ```
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    // What: Collect started commits and staged paths in schedule order.
    // Why: Finish records and staged ledger order must match the seeded schedule.
    let mut started: Vec<StartedAttempt> = Vec::with_capacity(plans.len());
    let mut staged_order: Vec<String> = Vec::with_capacity(staged.len());
    // What: Launch schedule steps while one serial add runner consumes queued paths.
    // Why: Two adds never overlap the shared index lock while later commits still start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(await launchInterleaved({ context, staged }));
    // ```
    let launch_schedule = async {
        for step in &order {
            if step.actor == 0 {
                let Some(plan) = plans.get(step.position) else {
                    return Err(format!(
                        "interleave step names missing commit position {}",
                        step.position
                    ));
                };
                // What: Launch one explicit-path commit through the worker boundary.
                // Why: Launch captures worktree bytes and head before starting the wrapper.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const attempt = await startAttempt({ repository, ledger, label, paths, mode: 'explicit' });
                // ```
                let attempt: StartedAttempt = start_attempt(
                    process,
                    repository,
                    plan.label.as_str(),
                    plan.paths.as_slice(),
                    AttemptMode::Explicit,
                    &environment,
                    &extra_arguments,
                )
                .await?;
                started.push(attempt);
            } else {
                let Some(path) = staged.get(step.position) else {
                    return Err(format!(
                        "interleave step names missing staging position {}",
                        step.position
                    ));
                };
                staged_order.push(path.clone());
                let Some(active_sender) = sender_slot.as_ref() else {
                    return Err(String::from("staging add sender was already closed"));
                };
                if active_sender.send(path.clone()).is_err() {
                    return Err(String::from("staging add runner ended before the schedule"));
                }
            }
        }
        sender_slot = None;
        return Ok::<(), String>(());
    };
    let run_adds = async {
        while let Some(path) = receiver.recv().await {
            // What: Name the auxiliary command and its Git arguments.
            // Why: Observation matches the label `add <path>` and expects exit zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const label = `add ${path}`;
            // const args = ['add', '--', path];
            // ```
            let label: String = format!("add {path}");
            let arguments: Vec<String> = vec![String::from("add"), String::from("--"), path];
            // What: Run the wrapper add to settlement and record it.
            // Why: The next queued add starts only after this one ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runWrapper({ repository, ledger, label, args, mustSucceed: true });
            // ```
            let _outcome = run_wrapper(
                process,
                repository,
                ledger,
                label.as_str(),
                &arguments,
                true,
            )
            .await?;
        }
        return Ok::<(), String>(());
    };
    let (schedule_result, adds_result) = tokio::join!(launch_schedule, run_adds);
    schedule_result?;
    adds_result?;
    // What: Record every deliberately staged path in schedule order.
    // Why: The ledger keeps the paths the harness staged for later observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.ledger.recordStaged({ path, staged: true });
    // ```
    for path in &staged_order {
        ledger.record_staged(path.as_str(), true);
    }
    // What: Wait for every started commit and record its finished attempt.
    // Why: The returned records keep plan order regardless of settlement order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await finishAll(launched);
    // ```
    let records: Vec<AttemptRecord> = finish_all(started.as_slice(), ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    return Ok(records);
}

/// What:
///  Collect staged paths whose successful add is no longer held by the index.
/// Why:
///  The guard is a named function so controls pass allowed and rejected fixtures to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// staged.filter((path) => added(path) && !indexHoldsWorktree(path))
/// ```
pub(crate) fn lost_staged_entries<F>(
    staged: &[String],
    auxiliaries: &[AuxiliaryRecord],
    mut index_holds: F,
) -> Vec<String>
where
    F: FnMut(&str) -> bool,
{
    let mut lost: Vec<String> = Vec::new();
    for path in staged {
        let label: String = format!("add {path}");
        let added: bool = auxiliaries.iter().any(|auxiliary| {
            return auxiliary.label == label && auxiliary.outcome.exit_code == 0.0;
        });
        if added && !index_holds(path.as_str()) {
            lost.push(path.clone());
        }
    }
    return lost;
}

/// What:
///  Build the staged-entries-kept expectation from the lost path list.
/// Why:
///  The expectation detail names every lost path in staged order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'staged-entries-kept', holds: lost.length === 0, detail: `staged entries lost: ${lost.join(', ')}` }
/// ```
pub(crate) fn staged_entries_kept(lost: &[String]) -> ExpectationObservation {
    return ExpectationObservation {
        name: String::from("staged-entries-kept"),
        holds: lost.is_empty(),
        detail: format!("staged entries lost: {}", lost.join(", ")),
    };
}

/// What:
///  Run the interleaved index writer scenario.
/// Why:
///  Writes all files,
///  launches the parsed schedule,
///  and checks success plus surviving staged entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await write paths;
/// await Promise.all(await launchInterleaved({ context, staged }));
/// const lost = staged.filter(async (path) => added(path) && !(await indexHoldsWorktree({ context, path })));
/// return [allSucceeded(...), { name: 'staged-entries-kept', holds: lost.length === 0, detail: `staged entries lost: ${lost.join(', ')}` }];
/// ```
pub(crate) async fn run_index_writers(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
) -> Result<Expectations, String> {
    // What: Name the new paths the staging agents add.
    // Why: Every staged path is written before agents start and checked afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = workerPaths({ prefix: 'staged', count: 4 });
    // ```
    let staged: Vec<String> =
        crate::scenario_worker_plans::worker_paths("staged", INDEX_WRITER_AGENT_COUNT);
    // What: Collect every worker and staging path.
    // Why: All files receive their seeded bytes before any agent starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [...workerPaths({ prefix: 'w', count: 4 }), ...staged];
    // ```
    let mut written_paths: Vec<String> =
        crate::scenario_worker_plans::worker_paths("w", INDEX_WRITER_AGENT_COUNT);
    written_paths.extend(staged.iter().cloned());
    // What: Write all files with their seeded bytes.
    // Why: Commit captures and the later index check read these exact bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(paths.map(write));
    // ```
    write_worker_files(repository, ledger, random, written_paths.as_slice()).await?;
    // What: Launch the scheduled commits and additions and settle every agent.
    // Why: The ledger records the attempts and auxiliaries later checks inspect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(await launchInterleaved({ context, staged }));
    // ```
    let attempts: Vec<AttemptRecord> =
        launch_interleaved(process, repository, ledger, random, staged.as_slice()).await?;
    // What: Snapshot the ledger after every agent settled.
    // Why: The check reads the recorded auxiliary outcomes without borrowing the ledger.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { auxiliaries } = context.ledger.snapshot();
    // ```
    let auxiliaries = ledger.snapshot().auxiliaries;
    // What: Check each successfully added path against its current index entry.
    // Why: A lost staged entry is a race defect the scenario must report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = new Map();
    // for (const path of staged) {
    //   const added = auxiliaries.some((a) => a.label === `add ${path}` && a.outcome.exitCode === 0);
    //   if (added) holds.set(path, await indexHoldsWorktree({ context, path }));
    // }
    // ```
    let mut holds: BTreeMap<String, bool> = BTreeMap::new();
    for path in &staged {
        let label: String = format!("add {path}");
        let added: bool = auxiliaries.iter().any(|auxiliary| {
            return auxiliary.label == label && auxiliary.outcome.exit_code == 0.0;
        });
        if added {
            let held: bool = index_holds_worktree(process, repository, path.as_str()).await?;
            holds.insert(path.clone(), held);
        }
    }
    let lost: Vec<String> =
        lost_staged_entries(staged.as_slice(), auxiliaries.as_slice(), |path| {
            return holds.get(path).copied().unwrap_or(false);
        });
    // What: Report the all-commits-succeed and staged-entries-kept expectations.
    // Why: These two records are the scenario's complete verdict input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [allSucceeded({ name: 'all-commits-succeed', attempts }), stagedEntriesKept(lost)];
    // ```
    return Ok(vec![
        all_succeeded("all-commits-succeed", attempts.as_slice()),
        staged_entries_kept(lost.as_slice()),
    ]);
}
