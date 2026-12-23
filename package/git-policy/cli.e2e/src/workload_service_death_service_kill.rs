//! What:
//!  The external service-kill workloads:
//!  the seeded in-batch offset and the claimed after-commit work kills.
//! Why:
//!  The offset scenario queues six agents at a frozen service and kills it inside the batch;
//!  the during-work scenarios kill it while it holds a landed commit's claims and wait out the lease.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { killServiceAtOffset, killServiceDuringWork } from './scenario-service-kill-fixture.ts';
//! ```

/// Import the ledger,
/// seeded source and scenario context types.
/// What:
///     `WorkloadLedger`,
/// `SeededRandom`,
/// `ScenarioContext` and `Expectations` are the shared workload shapes.
/// Why:
///     The service-kill flows write seeded files and settle attempts in the caller's ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the queue helpers and request type.
/// What:
///     `QueuedAttempt`,
/// `QueuedAttemptLauncher`,
/// `queued_expectation` and `start_queued` pin queue order.
/// Why:
///     The offset scenario starts every commit under a frozen service and checks that each connected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { queuedExpectation, startQueued } from './scenario-queue-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttempt,
    QueuedAttemptLauncher,
    queued_expectation,
    start_queued,
};
/// Import the expectation observation record.
/// What:
///     `ExpectationObservation` is one named holds flag and detail sentence.
/// Why:
///     The kill flows build their expectation list from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = Readonly<{ name: string; holds: boolean; detail: string }>;
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the work-record readers and wait helpers.
/// What:
///     `WorkRecordRepository`,
/// `PushRecordObservation`,
/// `PushRecordWait`,
///     `wait_for_push_record`,
/// `read_branch_tip` and `claims_at_kill`,
///     `claims_run_expectation`,
/// `wait_for_service_work`.
/// Why:
///     The during-work kill observes the claim,
///     the branch tip and the successor settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBranchTip, waitForPushRecord } from './work-record-fixture.ts';
/// import { claimsAtKill, claimsRunExpectation } from './scenario-claim-recovery-fixture.ts';
/// import { waitForServiceWork } from './service-settle-fixture.ts';
/// ```
use crate::concurrent_report_work_record::{
    WorkRecordRepository,
    read_branch_tip,
};
/// What:
/// `PushRecordObservation` is the observation the push-record wait polls,
/// `PushRecordWait` is its verdict and `wait_for_push_record` runs that bounded wait.
/// Why:
/// the service-kill scenario waits until its push record appears or its claim is observed.
use crate::concurrent_report_work_record_wait::{
    PushRecordObservation,
    PushRecordWait,
    wait_for_push_record,
};
/// What:
/// `claims_at_kill` lists the claims present at the kill time,
/// `claims_run_expectation` builds the claim-run expectation and `wait_for_service_work` waits for successor work to settle.
/// Why:
/// the during-work kill observes its claim,
/// the branch tip and the successor settlement through these helpers.
use crate::scenario_claim_settlement::{
    claims_at_kill,
    claims_run_expectation,
    wait_for_service_work,
};
/// Import the worker helpers and plan helpers.
/// What:
///     `disjoint_plans`,
/// `rewrite_paths`,
/// `finish_all` and `plan_fault_offset`.
/// Why:
///     The offset flow rewrites six disjoint worker files and settles every queued attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans, rewritePaths, finishAll } from './scenario-helper-fixture.ts';
/// import { planFaultOffset } from './seeded-schedule-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    disjoint_plans,
    finish_all,
    rewrite_paths,
};
/// What:
/// `plan_fault_offset` draws a seeded fault offset inside a window;
/// its sibling a fixed offset would not vary with the printed seed.
/// Why:
/// the offset flow draws its seeded fault offset from this helper.
use crate::seeded_schedule::plan_fault_offset;
/// Import the scenario repository record.
/// What:
///     `ScenarioRepository` is the live repository and the queue launcher context.
/// Why:
///     The workload is bound to this exact repository model.
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the worker process boundary and started attempt type.
/// What:
///     `ConcurrentWorkerProcess` starts commits and `StartedAttempt` is the settled attempt handle.
/// Why:
///     The kill flows start victim and queued attempts through the process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::StartedAttempt;
/// What:
/// `ConcurrentWorkerProcess` is the injectable process boundary that starts wrapper commands;
/// its sibling the production supervisor would spawn real programs.
/// Why:
/// the kill flows start victim and queued attempts through this boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the recovery helper and path rewriter from the phase-kill sibling.
/// What:
///     `recover_and_commit` and `rewrite_path` are shared by both service-death scenarios.
/// Why:
///     The offset and during-work kills reuse the same recovery and seeded write behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recoverAndCommit, FILE_BYTES } from './scenario-phase-kill-fixture.ts';
/// ```
use crate::workload_service_death_operations::{
    CLAIM_LEASE_MS,
    CLAIM_RECOVERY_BUDGET_MS,
    CLAIM_RECOVERY_MARGIN_MS,
    KILLED_SERVICE_AGENTS,
    SERVICE_KILL_WINDOW_MAX_MS,
    SERVICE_KILL_WINDOW_MIN_MS,
};
/// What:
/// `ServiceDeathService` is the service boundary trait the kill flows call through.
/// Why:
/// both kill flows are generic over this trait so controls can pass a recording service.
use crate::workload_service_death_operations::ServiceDeathService;
/// What:
/// `recover_and_commit` runs the shared recovery commit and `rewrite_path` rewrites one seeded path;
/// their sibling a per-scenario copy would drift between the two kill flows.
/// Why:
/// the offset and during-work kills reuse the same recovery and seeded write behavior.
use crate::workload_service_death_phase_kill::{
    recover_and_commit,
    rewrite_path,
};
/// Import the shared success expectation.
/// What:
///     `all_succeeded` checks every returned attempt exited zero.
/// Why:
///     Both kill flows report agents succeed after restart and the follow-up commit succeeds.
use crate::concurrent_catalog_scenario_outcome::all_succeeded;
/// Import the time types for the kill timestamp and deadline.
/// What:
///     `Instant` measures elapsed time and `Duration` bounds the service-work wait.
/// Why:
///     The recovery budget is clamped by time already spent after the kill.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Build the borrowed work-record repository view.
/// Why:
///  The during-work flow reads the branch tip,
///  the claim wait and claim placements through this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { gitDir: repository.gitDir, commonDir: repository.commonDir, branch: repository.branch }
/// ```
fn work_repository(repository: &ScenarioRepository) -> WorkRecordRepository<'_> {
    return WorkRecordRepository {
        git_dir: repository.git_dir.as_path(),
        common_dir: repository.common_dir.as_path(),
        branch: repository.branch.as_str(),
    };
}

/// What:
///  Run the seeded offset service-kill scenario.
/// Why:
///  Six queued attempts land in one batch after the frozen service resumes,
///  and the kill arrives at a seeded offset while agents still wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await killServiceAtOffset(context);
/// ```
///
/// # Errors
///  Returns the first rejected stall,
///  resume,
///  offset draw,
///  kill,
///  restart,
///  settlement or recovery operation.
pub(crate) async fn run_service_offset<S, Q>(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    queue_launcher: &Q,
) -> Result<Expectations, String>
where
    S: ServiceDeathService + ?Sized,
    Q: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
{
    let repository: &ScenarioRepository = context.repository;
    let ledger: &mut crate::concurrent_report_ledger::WorkloadLedger = context.ledger;
    let random: &mut crate::seeded_random::SeededRandom = context.random;
    let plans: Vec<WorkerPlan> = disjoint_plans(KILLED_SERVICE_AGENTS);
    rewrite_paths(repository, ledger, random, plans.as_slice())
        .await
        .map_err(|error| return error.message().to_owned())?;
    service.stall()?;
    let mut queued: Vec<QueuedAttempt<StartedAttempt>> = Vec::with_capacity(plans.len());
    for plan in &plans {
        let entry = start_queued(
            queue_launcher,
            repository,
            plan.label.as_str(),
            plan.paths.as_slice(),
            None,
        )
        .await?;
        queued.push(entry);
    }
    service.resume()?;
    let mut kill_random = random.fork("kill");
    let offset: i64 = plan_fault_offset(
        &mut kill_random,
        SERVICE_KILL_WINDOW_MIN_MS,
        SERVICE_KILL_WINDOW_MAX_MS,
    )
    .map_err(|error| return error.message().to_owned())?;
    tokio::time::sleep(Duration::from_millis(offset as u64)).await;
    let waiting: usize = queued
        .iter()
        .filter(|entry| return !entry.attempt.running().is_settled())
        .count();
    service.kill().await?;
    service.restart(None).await?;
    let queued_expectation_value: ExpectationObservation =
        queued_expectation(queued.as_slice());
    let attempts: Vec<StartedAttempt> = queued
        .into_iter()
        .map(|entry| return entry.attempt)
        .collect();
    let settled = finish_all(attempts.as_slice(), ledger)
        .await
        .map_err(|error| return error.message().to_owned())?;
    let mut expectations: Expectations = Vec::new();
    expectations.push(queued_expectation_value);
    expectations.push(ExpectationObservation {
        name: String::from("service-killed-with-agents-waiting"),
        holds: waiting > 0,
        detail: format!(
            "every agent had its answer before the service was killed {offset} ms after it ran again"
        ),
    });
    expectations.push(all_succeeded(
        "agents-succeed-after-restart",
        settled.as_slice(),
    ));
    let recovered: Expectations =
        recover_and_commit(repository, ledger, random, process).await?;
    expectations.extend(recovered);
    return Ok(expectations);
}

/// What:
///  Run one kill while the service holds a landed commit's after-commit claim.
/// Why:
///  The follow-up flag controls whether a recovery commit wakes the restarted service;
///  without one the successor must recover the claims on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await killServiceDuringWork({ context, followUp: 'commits' | 'none' });
/// ```
///
/// # Errors
///  Returns the first rejected write,
///  launch,
///  claim wait,
///  branch read,
///  kill,
///  restart,
///  settlement wait or claim expectation operation.
pub(crate) async fn run_kill_during_work<S>(
    follow_up_commits: bool,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
) -> Result<Expectations, String>
where
    S: ServiceDeathService + ?Sized,
{
    let repository: &ScenarioRepository = context.repository;
    let ledger: &mut crate::concurrent_report_ledger::WorkloadLedger = context.ledger;
    let random: &mut crate::seeded_random::SeededRandom = context.random;
    rewrite_path(repository, ledger, random, "victim", "victim.txt").await?;
    let victim_paths: Vec<String> = vec![String::from("victim.txt")];
    let environment: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    let extra_arguments: Vec<String> = Vec::new();
    let victim: StartedAttempt = crate::concurrent_worker_attempt_launch::start_attempt(
        process,
        repository,
        "victim",
        victim_paths.as_slice(),
        crate::concurrent_report_ledger_model::AttemptMode::Explicit,
        &environment,
        &extra_arguments,
    )
    .await?;
    let work_repo: WorkRecordRepository<'_> = work_repository(repository);
    let arrival = wait_for_push_record(
        &work_repo,
        &PushRecordObservation::UntilClaimed,
    )
    .map_err(|error| return error.to_string())?;
    let commit: String = read_branch_tip(&work_repo)
        .map_err(|error| return error.to_string())?;
    service.kill().await?;
    let killed_at: Instant = Instant::now();
    let held = claims_at_kill(repository, commit.as_str())
        .map_err(|error| return error.to_string())?;
    service.restart(None).await?;
    let recovered: Expectations = if follow_up_commits {
        recover_and_commit(repository, ledger, random, process).await?
    } else {
        Vec::new()
    };
    let elapsed_before_wait: u64 =
        u64::try_from(killed_at.elapsed().as_millis()).unwrap_or(u64::MAX);
    let remaining_milliseconds: u64 =
        CLAIM_RECOVERY_BUDGET_MS.saturating_sub(elapsed_before_wait);
    let unfinished: Vec<String> = wait_for_service_work(
        repository.git_dir.as_path(),
        Duration::from_millis(remaining_milliseconds),
    )
    .await
    .map_err(|error| return error.to_string())?;
    let recovered_after: u64 =
        u64::try_from(killed_at.elapsed().as_millis()).unwrap_or(u64::MAX);
    let settled_attempt = victim.finish(ledger).await?;
    let attempts: Vec<_> = vec![settled_attempt];
    let unfinished_text: String = if unfinished.is_empty() {
        String::from("nothing")
    } else {
        unfinished.join(", ")
    };
    let claim_settlement = claims_run_expectation(
        repository,
        commit.as_str(),
        held.claimed.as_slice(),
    )
    .map_err(|error| return error.to_string())?;
    let mut expectations: Expectations = Vec::new();
    expectations.push(ExpectationObservation {
        name: String::from("service-killed-with-work-claimed"),
        holds: arrival == PushRecordWait::Record,
        detail: format!(
            "push observation ended with {} before a live claim was seen",
            arrival.as_str()
        ),
    });
    expectations.push(held.expectation);
    expectations.push(all_succeeded(
        "agent-succeeds",
        attempts.as_slice(),
    ));
    expectations.extend(recovered);
    expectations.push(ExpectationObservation {
        name: String::from("killed-service-claims-recovered-within-lease"),
        holds: unfinished.is_empty()
            && recovered_after <= CLAIM_RECOVERY_BUDGET_MS,
        detail: format!(
            "{unfinished_text} unfinished {recovered_after} ms after the kill, a lease of {CLAIM_LEASE_MS} ms and {CLAIM_RECOVERY_MARGIN_MS} ms of margin"
        ),
    });
    expectations.push(claim_settlement);
    return Ok(expectations);
}
