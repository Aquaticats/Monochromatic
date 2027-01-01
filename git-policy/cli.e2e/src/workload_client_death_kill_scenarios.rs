//! What:
//!  The kill-and-recover scenario workload shared by the five SIGKILL scenario names.
//! Why:
//!  Each point rewrites the victim and bystander files,
//!  kills the victim at its point,
//!  recovers through status,
//!  commits again and checks bystander,
//!  follow-up and victim outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SIGKILL_SCENARIOS } from './scenario-sigkill-fixture-the-kill-scenarios.ts';
//! ```

/// Import kill point helpers and types.
use super::kill_points::{
    KillPoint,
    ReachedPoint,
    reach_point,
    victim_outcome,
    write_seeded,
};
/// Import the service control boundary.
use super::service::ClientDeathService;
/// Import expectation and observation records.
use crate::commit_invariants_observation::ExpectationObservation;
/// Import all-succeeded expectation builder.
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// Import queued helpers.
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttemptLauncher,
    start_queued,
};
/// Import scenario expectations.
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the left-over scratch ageing and collection waits.
use crate::concurrent_leftovers_scratch_age::{
    age_abandoned_scratch_trees,
    wait_for_scratch_trees_collected,
};
/// Import worker attempt launch and auxiliary wrapper command.
use crate::concurrent_report_ledger_model::AttemptMode;
/// Import the scenario repository record.
use crate::concurrent_repository_model::ScenarioRepository;
/// What:
/// `StartedAttempt` is one launched wrapper commit,
/// `run_wrapper` runs a wrapper command to completion,
/// and `start_attempt` starts one commit.
/// Why:
/// the scenario launches its victim and bystander commits and its auxiliary wrapper calls through these helpers.
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    run_wrapper,
    start_attempt,
};
/// Import the worker process boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import worker finish helper.
use crate::scenario_worker_plans_workers::finish_all;
/// What:
/// `SeededRandom` is the deterministic random source whose state advances on each draw from one run seed.
/// Why:
/// the scenario derives each file's seeded bytes and its kill offset from this source,
/// so one seed replays the same run.
use crate::seeded_random::SeededRandom;
/// Import the JavaScript number spelling for exit code details.
use crate::seeded_random_number_text::javascript_number_to_string;

/// What:
///  Rewrite the victim and bystander paths before either commit starts.
/// Why:
///  Both explicit commits capture freshly synthesized bytes at invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(['victim.txt', 'bystander.txt'].map(path => writeWorktree({ ...context, path, bytes: synthesizeText({ random: context.random.fork(path), size: 800 }) })));
/// ```
async fn rewrite_victim_and_bystander(
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &SeededRandom,
) -> Result<(), String> {
    // What: Write the victim's seeded bytes.
    // Why: The victim commit explicitly selects this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'victim.txt', bytes: synthesizeText({ random: context.random.fork('victim.txt'), size: 800 }) });
    // ```
    write_seeded(
        repository,
        ledger,
        random,
        "victim.txt",
        "victim.txt",
        800.0,
    )
    .await?;
    // What: Write the bystander's seeded bytes.
    // Why: The bystander commits its own explicit path beside the victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'bystander.txt', bytes: synthesizeText({ random: context.random.fork('bystander.txt'), size: 800 }) });
    // ```
    return write_seeded(
        repository,
        ledger,
        random,
        "bystander.txt",
        "bystander.txt",
        800.0,
    )
    .await;
}

/// What:
///  Start the bystander commit beside the victim.
/// Why:
///  Queued kills need the bystander queued behind the frozen victim and the others commit explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bystander = point === 'queued'
///   ? (await startQueued({ context, label: 'bystander', paths: ['bystander.txt'] })).attempt
///   : await startAttempt({ ...context, label: 'bystander', paths: ['bystander.txt'], mode: 'explicit' });
/// ```
async fn start_bystander<L>(
    point: KillPoint,
    repository: &ScenarioRepository,
    process: &dyn ConcurrentWorkerProcess,
    launcher: &L,
) -> Result<StartedAttempt, String>
where
    L: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
{
    // What: Name the bystander's only explicit path.
    // Why: Both queued and plain starts select the same file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['bystander.txt'];
    // ```
    let paths = vec![String::from("bystander.txt")];
    // What: Queue the bystander behind the frozen victim when the point is queued.
    // Why: The test shapes the queue order for that point only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point === 'queued') return (await startQueued({ context, label: 'bystander', paths })).attempt;
    // ```
    if point == KillPoint::Queued {
        let queued =
            start_queued(launcher, repository, "bystander", paths.as_slice(), None).await?;
        return Ok(queued.attempt);
    }
    // What: Start an explicit-path bystander commit.
    // Why: Every other kill point starts the bystander with a plain wrapper commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await startAttempt({ ...context, label: 'bystander', paths, mode: 'explicit' });
    // ```
    let empty_environment = std::collections::BTreeMap::new();
    return start_attempt(
        process,
        repository,
        "bystander",
        paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &[],
    )
    .await;
}

/// What:
///  Run one SIGKILL scenario end to end for its kill point.
/// Why:
///  The five names differ only in where the victim is killed and what its outcome allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await killAndRecover({ context, point });
/// ```
pub(crate) async fn run_kill_scenario<L, S>(
    point: KillPoint,
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &mut SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    launcher: &L,
) -> Result<Expectations, String>
where
    L: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
    S: ClientDeathService + ?Sized,
{
    // What: Rewrite both worktree paths before starting the victim.
    // Why: The victim and bystander captures must see the new seeded bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rewriteVictimAndBystander();
    // ```
    rewrite_victim_and_bystander(repository, ledger, random).await?;
    // What: Start the victim and wait until its kill point is reached.
    // Why: The victim handle and point expectations come from the shared kill-point helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { victim, bystander: startBystander, expectations } = await reachPoint({ context, point });
    // ```
    let reached: ReachedPoint =
        reach_point(point, repository, random, process, service, launcher).await?;
    // What: Start the bystander while the victim is still at its point.
    // Why: The scenario exercises one agent's death beside another agent's commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bystander = await startBystander();
    // ```
    let bystander: StartedAttempt = start_bystander(point, repository, process, launcher).await?;
    // What: Unpack the victim and its expectations.
    // Why: The victim is killed next and both attempts settle together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { victim, expectations } = reached;
    // ```
    let ReachedPoint {
        victim,
        mut expectations,
    } = reached;
    // What: Kill the victim at its point.
    // Why: A settled victim keeps its outcome, and an in-flight one is signalled as killed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // victim.kill();
    // ```
    victim.kill().await?;
    // What: Resume the frozen service for queued and after-landing points.
    // Why: The victim and bystander requests can only finish after the service runs again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point === 'queued' || point === 'after-landing') context.repository.service.resume();
    // ```
    if point == KillPoint::Queued || point == KillPoint::AfterLanding {
        service.resume()?;
    }
    // What: Settle both attempts and record their ledger entries.
    // Why: Process waits overlap while the ledger receives one record per attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [victimRecord, bystanderRecord] = await Promise.all([victim.finished, bystander.finished]);
    // ```
    let attempts = [victim, bystander];
    let records = finish_all(attempts.as_slice(), ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    let victim_record = records[0].clone();
    let bystander_record = records[1].clone();
    // What: Age abandoned scratch trees so the follow-up commit's sweep collects them.
    // Why: A killed client leaves its scratch tree until the age sweep removes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await ageAbandonedScratchTrees(context.repository);
    // ```
    age_abandoned_scratch_trees(repository.common_dir.as_path()).await?;
    // What: Run the recovery status through the wrapper.
    // Why: The next wrapped command recovers stale state and records an auxiliary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runWrapper({ ...context, label: 'recovery status', args: ['status', '--short'], mustSucceed: true });
    // ```
    let status_arguments = vec![String::from("status"), String::from("--short")];
    let _status = run_wrapper(
        process,
        repository,
        ledger,
        "recovery status",
        status_arguments.as_slice(),
        true,
    )
    .await?;
    // What: Write the follow-up path with seeded bytes.
    // Why: The recovery commit should carry fresh content after the kill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'follow-up.txt', bytes: synthesizeText({ random: context.random.fork('follow-up'), size: 400 }) });
    // ```
    write_seeded(
        repository,
        ledger,
        random,
        "follow-up.txt",
        "follow-up",
        400.0,
    )
    .await?;
    // What: Start and settle the follow-up explicit commit.
    // Why: A successful follow-up shows the repository recovered from the killed client.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const followUp = await (await startAttempt({ ...context, label: 'follow-up', paths: ['follow-up.txt'], mode: 'explicit' })).finished;
    // ```
    let follow_up_paths = vec![String::from("follow-up.txt")];
    let empty_environment = std::collections::BTreeMap::new();
    let follow_up_attempt = start_attempt(
        process,
        repository,
        "follow-up",
        follow_up_paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &[],
    )
    .await?;
    let follow_up = follow_up_attempt.finish(ledger).await?;
    // What: Wait until the repository scratch directories hold no abandoned tree.
    // Why: The service sweep must collect what the killed client left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForScratchTreesCollected(context.repository);
    // ```
    let _trees = wait_for_scratch_trees_collected(repository.common_dir.as_path()).await?;
    // What: Add the bystander success expectation.
    // Why: The bystander commit must succeed beside the killed victim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(allSucceeded({ name: 'bystander-succeeds', attempts: [bystanderRecord] }));
    // ```
    expectations.push(all_succeeded(
        "bystander-succeeds",
        std::slice::from_ref(&bystander_record),
    ));
    // What: Add the follow-up success expectation.
    // Why: The follow-up commit shows ordinary recovery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(allSucceeded({ name: 'follow-up-commit-succeeds', attempts: [followUp] }));
    // ```
    expectations.push(all_succeeded(
        "follow-up-commit-succeeds",
        std::slice::from_ref(&follow_up),
    ));
    // What: Add the victim landed-commit expectation.
    // Why: Its hold rule depends on the kill point's allowed outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(await victimOutcome({ context, outcome: OUTCOMES[point], victim: victimRecord }));
    // ```
    expectations.push(victim_outcome(process, repository, point.outcome(), &victim_record).await?);
    // What: Add the killed flag expectation for every point except the seeded offset.
    // Why: A deterministic point must kill the still-alive victim; the offset may land first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point !== 'offset') expectations.push({ name: 'victim-was-killed', holds: victimRecord.killed, detail: `the victim exited ${String(victimRecord.outcome.exitCode)} before the kill reached it` });
    // ```
    if point != KillPoint::Offset {
        let exit_text = javascript_number_to_string(victim_record.outcome.exit_code);
        expectations.push(ExpectationObservation {
            name: String::from("victim-was-killed"),
            holds: victim_record.killed,
            detail: format!("the victim exited {exit_text} before the kill reached it"),
        });
    }
    // What: Return every expectation in TypeScript order.
    // Why: Report and observation comparisons read that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expectations;
    // ```
    return Ok(expectations);
}
