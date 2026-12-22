//! What:
//!  The service-death concurrent workloads:
//!  phase-kill recovery and external service kills.
//! Why:
//!  The port must keep the TypeScript scenarios' seeded repository options,
//!  expectations and observed service claims while using the shared Rust helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { PHASE_KILL_SCENARIOS } from './scenario-phase-kill-fixture.ts';
//! import { SERVICE_KILL_SCENARIOS } from './scenario-service-kill-fixture.ts';
//! ```

/// Import the scenario entry,
/// context and expectation types.
/// What:
///     `ScenarioDefinition`,
/// `ScenarioContext` and `Expectations` are the catalog and workload shapes.
/// Why:
///     This module exposes definitions and runs one named workload through the shared context type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectation, ScenarioContext, ScenarioDefinition } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
    ScenarioDefinition,
};
/// Import the queue launcher trait and the started attempt type.
/// What:
///     `QueuedAttemptLauncher` starts queued commits and `StartedAttempt` is the live attempt handle.
/// Why:
///     The offset scenario receives the coordinator's typed queue adapter and settles its attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { QueuedLauncher } from './scenario-queue-fixture.ts';
/// import type { StartedAttempt } from './worker-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_queue::QueuedAttemptLauncher;
/// Import the scenario category value and replay dependency word.
/// What:
///     `ScenarioGroup::Concurrency` and `ReplayPlumbingDependency::Unused` fill scenario metadata.
/// Why:
///     The captured catalog rows give each service-death scenario these two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// group: 'concurrency', replayPlumbing: 'unused'
/// ```
use crate::concurrent_catalog_git_version::ReplayPlumbingDependency;
/// Import the shared repository option records and helper types.
/// What:
///     `RepositoryOptions`,
/// `RepositoryOverrides`,
/// `RepositoryHooks`,
/// `RepositoryWorktree`,
///     `seed_texts` and `repository_options` build complete repository options.
/// Why:
///     Every scenario uses main worktree,
///     no hooks,
///     unsigned commits,
///     after-commit records and seeded files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, seedTexts, workerPaths } from './scenario-helper-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
};
/// Import the scenario service type for the public run boundary.
/// What:
///     `ScenarioService` supplies restart,
///     restartAfterExit,
///     log,
///     stall,
///     resume and kill for the live wrapper service.
/// Why:
///     The coordinator passes the live service beside the workload's worker process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// context.repository.service
/// ```
use crate::concurrent_service::ScenarioService;
/// Import the seeded source and worker helpers used by each scenario.
/// What:
///     `SeededRandom`,
/// `worker_paths`,
/// `repository_options`,
/// `seed_texts`,
///     `WatchedRealGitRunner` and the operation runner are the shared building blocks.
/// Why:
///     This entry keeps only names,
///     constants,
///     definitions and dispatch.
use crate::concurrent_worker_attempt_launch::StartedAttempt;
/// Import the process boundary used to start wrapper commands.
/// What:
///     `ConcurrentWorkerProcess` starts commands and checked queries.
/// Why:
///     Workloads never own a concrete process table.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the real-Git runner used by the production entry point.
/// What:
///     `WatchedRealGitRunner` runs plain Git queries through the shared supervisor.
/// Why:
///     Kept-evidence reads need a runner and production always uses the watched runner.
use crate::concurrent_git_read_target::WatchedRealGitRunner;
/// Import the repository option helpers.
/// What:
///     `RepositoryOverrides` and `repository_options` build defaults from overrides,
///     and `seed_texts` synthesizes exact seed bytes.
/// Why:
///     The repository options mirror the TypeScript helper call for every scenario.
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as build_repository_options,
    seed_texts,
};
/// Import the worker path generator.
/// What:
///     `worker_paths("w", 6.0)` yields `w-0.txt` to `w-5.txt`.
/// Why:
///     The offset scenario seeds six agents and one follow-up path.
use crate::scenario_worker_plans_workers::worker_paths;
/// Import the seeded random source.
/// What:
///     `SeededRandom` forks independent children for each seeded path.
/// Why:
///     The caller passes the scenario's repository fork to `repository_options`.
use crate::seeded_random::SeededRandom;
/// Import the scenario family enum for metadata rows.
/// What:
///     `ScenarioGroup::Concurrency` is the group word every service-death scenario reports.
/// Why:
///     The catalog metadata stays typed.
use crate::concurrent_report_model::ScenarioGroup;

/// What:
///  Text size of rewritten files in the phase-kill workload.
/// Why:
///  TypeScript writes victim,
///  bystander and follow-up files at this exact size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FILE_BYTES = 400;
/// ```
pub const FILE_BYTES: f64 = 400.0;

/// What:
///  Agents queued at the frozen service in the offset scenario.
/// Why:
///  The TypeScript constant is six and the seed paths and worker plans depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KILLED_SERVICE_AGENTS = 6;
/// ```
pub const KILLED_SERVICE_AGENTS: f64 = 6.0;

/// What:
///  Earliest offset in milliseconds of the seeded external kill window.
/// Why:
///  The offset scenario draws one inclusive integer in this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_KILL_WINDOW = { minMs: 0, maxMs: 5 };
/// ```
pub const SERVICE_KILL_WINDOW_MIN_MS: f64 = 0.0;

/// What:
///  Latest offset in milliseconds of the seeded external kill window.
/// Why:
///  The offset scenario draws one inclusive integer in this window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_KILL_WINDOW = { minMs: 0, maxMs: 5 };
/// ```
pub const SERVICE_KILL_WINDOW_MAX_MS: f64 = 5.0;

/// What:
///  Lease duration in milliseconds of a killed service's claim.
/// Why:
///  The wrapper's Rust declaration is the source of truth and the TypeScript fixture's
///  `service-kill-lease.unit.test.ts` holds this number to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_LEASE_MS = 120_000;
/// ```
pub const CLAIM_LEASE_MS: u64 = 120_000;

/// What:
///  Extra wait in milliseconds beyond the claim lease.
/// Why:
///  A recovery scenario allows the successor service this margin to requeue and run claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_RECOVERY_MARGIN_MS = 30_000;
/// ```
pub const CLAIM_RECOVERY_MARGIN_MS: u64 = 30_000;

/// What:
///  Total wait in milliseconds for a killed service's claims to be run.
/// Why:
///  The lease plus the margin stays under the scenario timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CLAIM_RECOVERY_BUDGET_MS = CLAIM_LEASE_MS + CLAIM_RECOVERY_MARGIN_MS;
/// ```
pub const CLAIM_RECOVERY_BUDGET_MS: u64 = CLAIM_LEASE_MS + CLAIM_RECOVERY_MARGIN_MS;

/// What:
///  Fault points of a landing batch in the order the service reaches them.
/// Why:
///  Scenario names and armed fault points follow this exact order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAULT_POINTS = [
///   { point: 'after-objects', instant: '...' },
///   { point: 'after-intent', instant: '...' },
///   { point: 'after-ref', instant: '...' },
///   { point: 'after-index', instant: '...' },
///   { point: 'before-ack', instant: '...' },
/// ] as const;
/// ```
pub const FAULT_POINTS: [(&str, &str); 5] = [
    (
        "after-objects",
        "the batch's objects exist and nothing is journaled",
    ),
    (
        "after-intent",
        "the intent is journaled and the branch has not moved",
    ),
    (
        "after-ref",
        "the branch moved and the real index is not updated",
    ),
    (
        "after-index",
        "the real index is updated and the intent is open",
    ),
    ("before-ack", "everything is done and no client is told"),
];

/// What:
///  Build the error for a name outside this module's eight scenarios.
/// Why:
///  Both repository setup and workload dispatch refuse unknown names with one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown scenario ${name}`);
/// ```
pub(crate) fn unknown_scenario_message(name: &str) -> String {
    return format!("unknown service-death scenario: {name}");
}

/// What:
///  Return the eight service-death scenario definitions with captured metadata.
/// Why:
///  The coordinator owns catalog wiring while this module states each scenario's exact
///  name,
///  group,
///  summary and replay plumbing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...PHASE_KILL_SCENARIOS, ...SERVICE_KILL_SCENARIOS]
/// ```
pub fn scenario_definitions() -> Vec<ScenarioDefinition> {
    let mut definitions: Vec<ScenarioDefinition> = Vec::new();
    for (point, instant) in FAULT_POINTS {
        definitions.push(ScenarioDefinition {
            name: format!("sigkill-service-{point}"),
            group: ScenarioGroup::Concurrency,
            summary: format!(
                "SIGKILL the commit service at {point} ({instant}) while two agents commit, restart it, recover"
            ),
            minimum_git: None,
            replay_plumbing: Some(ReplayPlumbingDependency::Unused),
            expected_violations: None,
        });
    }
    definitions.push(ScenarioDefinition {
        name: String::from("sigkill-service-offset"),
        group: ScenarioGroup::Concurrency,
        summary: format!(
            "SIGKILL the commit service at a seeded offset inside a batch of {} queued commits, restart it, recover",
            KILLED_SERVICE_AGENTS
        ),
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    });
    definitions.push(ScenarioDefinition {
        name: String::from("sigkill-service-during-work"),
        group: ScenarioGroup::Concurrency,
        summary: String::from(
            "SIGKILL the commit service once it claimed a landed commit's push record, restart it, recover, and wait out the claim's lease",
        ),
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    });
    definitions.push(ScenarioDefinition {
        name: String::from("sigkill-service-then-idle"),
        group: ScenarioGroup::Concurrency,
        summary: String::from(
            "SIGKILL the commit service once it claimed a landed commit's push record, restart it, send it nothing, and wait out the claim's lease",
        ),
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    });
    return definitions;
}

/// What:
///  Return the seeded seed paths of one named service-death scenario.
/// Why:
///  Phase kills seed the victim,
///  bystander and follow-up paths,
///  the offset seeds six workers and a follow-up,
///  and the during-work scenarios seed victim and follow-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random).seedFiles.map((file) => file.path)
/// ```
fn seed_paths_for(name: &str) -> Result<Vec<String>, String> {
    if name == "sigkill-service-offset" {
        let mut paths: Vec<String> = worker_paths("w", KILLED_SERVICE_AGENTS);
        paths.push(String::from("follow-up.txt"));
        return Ok(paths);
    }
    if name == "sigkill-service-during-work" || name == "sigkill-service-then-idle" {
        return Ok(vec![
            String::from("victim.txt"),
            String::from("follow-up.txt"),
        ]);
    }
    for (point, _instant) in FAULT_POINTS {
        if name == format!("sigkill-service-{point}") {
            return Ok(vec![
                String::from("victim.txt"),
                String::from("bystander.txt"),
                String::from("follow-up.txt"),
            ]);
        }
    }
    return Err(unknown_scenario_message(name));
}

/// What:
///  Build the complete repository options of one named service-death scenario.
/// Why:
///  Repository setup receives the suite's repository fork and must get the exact seeded
///  files and after-commit-record flag TypeScript passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles: seedTexts({ random, paths }), afterCommitRecords: true })
/// ```
///
/// # Errors
///  Returns an error for an unknown scenario name or a rejected seeded fork.
pub fn repository_options(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    let paths: Vec<String> = seed_paths_for(name)?;
    let seed_files = seed_texts(random, paths.as_slice())
        .map_err(|error| return error.message().to_owned())?;
    let overrides: RepositoryOverrides = RepositoryOverrides {
        worktree: Some(RepositoryWorktree::Main),
        hooks: Some(RepositoryHooks::None),
        hook_events: None,
        hook_mode: None,
        signing: Some(false),
        editor_trailer: None,
        after_commit_records: Some(true),
        seed_files,
    };
    return Ok(build_repository_options(overrides));
}

/// What:
///  Run one named service-death workload through the shared production boundaries.
/// Why:
///  The coordinator calls this entry with the scenario context,
///  worker process,
///  live service and queue adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenario = [...PHASE_KILL_SCENARIOS, ...SERVICE_KILL_SCENARIOS].find(s => s.name === name);
/// return await scenario.run(context);
/// ```
///
/// # Errors
///  Returns an unknown-name error or the first rejected workload operation.
pub async fn run<Q>(
    name: &str,
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    service: &ScenarioService,
    queue_launcher: &Q,
) -> Result<Expectations, String>
where
    Q: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
{
    let runner: WatchedRealGitRunner = WatchedRealGitRunner;
    return crate::workload_service_death_operations::run_with_operations(
        name,
        context,
        process,
        service,
        queue_launcher,
        &runner,
    )
    .await;
}
