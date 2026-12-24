//! What:
//!  Kill points,
//!  reaching them and the victim's landed-commit outcome for the SIGKILL scenarios.
//! Why:
//!  The TypeScript kill-point module holds the victim start,
//!  barrier waits,
//!  queued start and outcome expectation in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { reachPoint, victimOutcome, OUTCOMES } from './scenario-sigkill-fixture-the-kill-points.ts';
//! ```

/// Import the real-Git runner over the process boundary.
use super::git_runner::ProcessRealGitRunner;
/// Import the service control boundary.
use super::service::ClientDeathService;
/// Import the shared marker path and existence check.
/// What:
///     `marker_path` builds the marker file name and `path_exists` checks it.
/// Why:
///     The workload polls the same marker files the hook and editor helpers write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathExists } from './process-fixture.ts';
/// ```
use crate::commit_helper_marker_barrier::marker_path;
/// Import expectation and observation records.
use crate::commit_invariants_observation::ExpectationObservation;
/// Import queued attempt helpers and launcher contract.
use crate::concurrent_catalog_scenario_queue::{
    QueuedAttemptLauncher,
    queued_expectation,
    start_queued,
};
/// Import the scenario expectation type.
use crate::concurrent_catalog_scenario_types::Expectations;
/// What:
/// `landed_commit` reads the commit a wrapper push landed from the target's Git.
/// Why:
/// the kill scenario looks up which commit landed before it kills the client.
use crate::concurrent_git_read_landed_commit::landed_commit;
/// Import the real-Git read target and landed commit lookup.
use crate::concurrent_git_read_target::GitReadTarget;
/// Import the barrier marker wait result and held marker helper.
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    MarkerWait,
    hold_at,
};
/// What:
/// `path_exists` says whether a marker path is present on disk.
/// Why:
/// the workload polls the same marker files the hook and editor helpers write,
/// and an absent one means the point has not been reached yet.
use crate::concurrent_process_markers::path_exists;
/// Import the attempt launch and attempt mode.
use crate::concurrent_report_ledger_model::AttemptMode;
/// Import the process outcome record for victim outcome formatting.
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import work-record branch tip and landing kill helpers.
use crate::concurrent_report_work_record::{
    WorkRecordRepository,
    read_branch_tip,
};
/// Import the scenario repository record.
use crate::concurrent_repository_model::ScenarioRepository;
/// What:
/// `StartedAttempt` is one launched wrapper commit with its token and process handle,
/// and `start_attempt` launches it.
/// Why:
/// the workload starts its victim and bystander attempts through this helper and reads their attempt mode as explicit.
use crate::concurrent_worker_attempt_launch::{
    StartedAttempt,
    start_attempt,
};
/// Import editor options for a victim held in its editor.
use crate::concurrent_worker_editor_attempt::editor_attempt_for_worker;
/// Import the worker process boundary.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
/// `kill_when_landed` kills the victim at the moment its commit lands on the branch.
/// Why:
/// the task-pinned kill point lands a commit and then stops the client.
use crate::scenario_arrival_barrier_landing_kill::kill_when_landed;
/// Import seeded schedule and text synthesis.
use crate::seeded_random::SeededRandom;
/// What:
/// `plan_fault_offset` draws a seeded fault offset inside a window,
/// and `synthesize_text` builds seeded file bytes.
/// Why:
/// the kill offset and the attempt files come from the scenario's seeded source,
/// so one seed replays the same schedule and content.
use crate::seeded_schedule::plan_fault_offset;
/// What:
/// `synthesize_text` builds deterministic file bytes from a seeded source.
/// Why:
/// the victim and bystander files carry synthesized bytes,
/// so the workload writes them with this helper.
use crate::trace_replay_content::synthesize_text;

/// What:
///  The seeded kill window after start,
///  in milliseconds.
/// Why:
///  The TypeScript `KILL_WINDOW` draws an inclusive offset from 20 through 600.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KILL_WINDOW = { minMs: 20, maxMs: 600 };
/// ```
const KILL_WINDOW_MIN_MS: f64 = 20.0;
/// What:
/// `KILL_WINDOW_MAX_MS` is the upper end of the seeded kill window,
/// `600` milliseconds,
/// drawn as `f64` because the offset is fractional.
/// Why:
/// the TypeScript `KILL_WINDOW` draws an inclusive offset from 20 through 600,
/// and this bound closes that interval.
const KILL_WINDOW_MAX_MS: f64 = 600.0;

/// What:
///  Pause between marker polls,
///  in milliseconds.
/// Why:
///  Mirrors the shared process marker poll interval so the Send-safe wait times out like the barrier helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER_POLL_MS = 10;
/// ```
const MARKER_POLL_MILLIS: u64 = 10;

/// What:
///  The points a victim client is killed at.
/// Why:
///  Scenario names,
///  barrier events and outcome rules all key on this closed set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KillPoint = 'after-landing' | 'editor-open' | 'editor-written' | 'offset' | 'queued';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KillPoint {
    /// The victim's commit landed and its service exchange was frozen.
    AfterLanding,
    /// The victim's message editor is open.
    EditorOpen,
    /// The victim's message editor wrote the final message.
    EditorWritten,
    /// A seeded delay after the victim started.
    Offset,
    /// The prepared victim waits at the frozen service.
    Queued,
}

/// Methods for kill point words and their victim outcomes.
impl KillPoint {
    /// What:
    ///  Return the TypeScript point word.
    /// Why:
    ///  Marker file names and report details use this exact spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// point
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::AfterLanding => "after-landing",
            Self::EditorOpen => "editor-open",
            Self::EditorWritten => "editor-written",
            Self::Offset => "offset",
            Self::Queued => "queued",
        };
    }

    /// What:
    ///  Return the scenario name for this kill point.
    /// Why:
    ///  Repository option capture and dispatch match the TypeScript `sigkill-<point>` names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `sigkill-${point}`
    /// ```
    pub fn scenario_name(self) -> String {
        return format!("sigkill-{}", self.as_str());
    }

    /// What:
    ///  Return what the kill leaves of the victim's commit.
    /// Why:
    ///  Points before the service never land and the seeded offset allows either.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// OUTCOMES[point]
    /// ```
    pub fn outcome(self) -> VictimOutcome {
        return match self {
            Self::AfterLanding => VictimOutcome::Landed,
            Self::EditorOpen | Self::EditorWritten | Self::Queued => VictimOutcome::Nothing,
            Self::Offset => VictimOutcome::Either,
        };
    }
}

/// What:
///  What the kill leaves of the victim's commit.
/// Why:
///  The victim outcome expectation compares landed commit count against this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VictimOutcome = 'either' | 'landed' | 'nothing';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VictimOutcome {
    /// At most one commit carries the victim token.
    Either,
    /// Exactly one commit carries the victim token.
    Landed,
    /// No commit carries the victim token.
    Nothing,
}

/// Methods for victim outcome words and hold rules.
impl VictimOutcome {
    /// What:
    ///  Return the TypeScript outcome word.
    /// Why:
    ///  Expectation names embed this exact word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Either => "either",
            Self::Landed => "landed",
            Self::Nothing => "nothing",
        };
    }

    /// What:
    ///  Whether a landed count satisfies this outcome.
    /// Why:
    ///  The expectation holds rule mirrors the TypeScript ternary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome === 'either' ? count <= 1 : count === (outcome === 'landed' ? 1 : 0)
    /// ```
    pub fn holds(
        self,
        count: usize,
    ) -> bool {
        return match self {
            Self::Either => count <= 1,
            Self::Landed => count == 1,
            Self::Nothing => count == 0,
        };
    }
}

/// What:
///  The kill point outcome table exported by the TypeScript module.
/// Why:
///  Fixture controls compare every point's outcome word without re-deriving the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OUTCOMES = { 'after-landing': 'landed', ... };
/// ```
pub const OUTCOMES: [(KillPoint, VictimOutcome); 5] = [
    (KillPoint::AfterLanding, VictimOutcome::Landed),
    (KillPoint::EditorOpen, VictimOutcome::Nothing),
    (KillPoint::EditorWritten, VictimOutcome::Nothing),
    (KillPoint::Offset, VictimOutcome::Either),
    (KillPoint::Queued, VictimOutcome::Nothing),
];

/// What:
///  Wait for one marker event while watching whether the attempt settled.
/// Why:
///  The shared barrier `reached` future is not `Send`,
///  so this wait keeps the same marker path,
///  timeout bound and settlement rule in a `Send` future for the lifecycle runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reached({ repository, token, running, event });
/// ```
pub(crate) async fn reached_at(
    repository: &ScenarioRepository,
    token: &str,
    event: &str,
    running: &dyn crate::concurrent_worker_process::RunningWorkerProcess,
) -> Result<MarkerWait, String> {
    // What: Build the exact marker file path from the shared name helper.
    // Why: The helper program writes this same `<token>.<event>` name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = join(repository.markerDir, `${token}.${event}`);
    // ```
    let marker = marker_path(repository.marker_dir.as_path(), token, event);
    // What: Compute the shared barrier deadline before the first poll.
    // Why: The TypeScript wait polls at most BARRIER_TIMEOUT_MS.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + BARRIER_TIMEOUT_MS;
    // ```
    let deadline = tokio::time::Instant::now()
        + std::time::Duration::from_millis(BARRIER_TIMEOUT_MILLISECONDS);
    // What: Poll the marker, settlement and deadline in that order.
    // Why: A marker found first wins over settlement and timeout just like the barrier helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { if (await pathExists(marker)) return 'marker'; if (running.isSettled()) return 'settled'; if (performance.now() >= deadline) return 'timeout'; await sleep(MARKER_POLL_MS); }
    // ```
    loop {
        if path_exists(marker.as_path())? {
            return Ok(MarkerWait::Marker);
        }
        if running.is_settled() {
            return Ok(MarkerWait::Settled);
        }
        if tokio::time::Instant::now() >= deadline {
            return Ok(MarkerWait::Timeout);
        }
        tokio::time::sleep(std::time::Duration::from_millis(MARKER_POLL_MILLIS)).await;
    }
}

/// What:
///  Synthesize seeded file bytes under a forked label.
/// Why:
///  Workload rewrites use `context.random.fork(label)` and the TypeScript text sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// synthesizeText({ random: random.fork(label), size })
/// ```
pub(crate) fn forked_text(
    random: &SeededRandom,
    label: &str,
    size: f64,
) -> Result<Vec<u8>, String> {
    // What: Fork an independent source for the path label.
    // Why: Drawing text must not advance the scenario's shared random source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = random.fork(label);
    // ```
    let mut child: SeededRandom = random.fork(label);
    // What: Synthesize the canonical text bytes.
    // Why: Seed and rewrite bytes match the TypeScript generator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return synthesizeText({ random: child, size });
    // ```
    return synthesize_text(&mut child, size).map_err(|error| return error.message().to_owned());
}

/// What:
///  Write one seeded worktree path and record it in the ledger.
/// Why:
///  The kill and lock workloads rewrite files with fresh seeded bytes before starting commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeWorktree({ repository, ledger, path, bytes: synthesizeText({ random: random.fork(label), size }) });
/// ```
pub(crate) async fn write_seeded(
    repository: &ScenarioRepository,
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    random: &SeededRandom,
    path: &str,
    label: &str,
    size: f64,
) -> Result<(), String> {
    // What: Build the seeded bytes for this write.
    // Why: Every path gets its own fork label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = synthesizeText({ random: context.random.fork(label), size });
    // ```
    let bytes: Vec<u8> = forked_text(random, label, size)?;
    // What: Write the bytes and record the intent in the ledger.
    // Why: Observation compares the worktree against this record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ repository, ledger, path, bytes });
    // ```
    return crate::concurrent_worker_worktree::write_worktree(
        repository,
        ledger,
        path,
        Some(bytes.as_slice()),
    )
    .await;
}

/// What:
///  The started victim and expectations from reaching one kill point.
/// Why:
///  The scenario continues with the bystander,
///  kill,
///  resume and recovery after this helper returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { victim: StartedAttempt; expectations: Expectations[number][] }
/// ```
pub(crate) struct ReachedPoint {
    /// The victim started at or before its kill point.
    pub victim: StartedAttempt,
    /// Marker or queued expectations reached before the kill.
    pub expectations: Expectations,
}

/// What:
///  Start the victim and bring it to the named kill point.
/// Why:
///  The kill scenarios share editor,
///  queued,
///  landing and offset preparations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await reachPoint({ context, point });
/// ```
pub(crate) async fn reach_point<L, S>(
    point: KillPoint,
    repository: &ScenarioRepository,
    random: &mut SeededRandom,
    process: &dyn ConcurrentWorkerProcess,
    service: &S,
    launcher: &L,
) -> Result<ReachedPoint, String>
where
    L: QueuedAttemptLauncher<Context = ScenarioRepository, Started = StartedAttempt>,
    S: ClientDeathService + ?Sized,
{
    // What: Hold the victim at one of its editor points.
    // Why: Editor points start a commit with `-e` and the scripted editor environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point === 'editor-open' || point === 'editor-written') { ... }
    // ```
    if point == KillPoint::EditorOpen || point == KillPoint::EditorWritten {
        let editor =
            editor_attempt_for_worker(repository.scripted_editor_program.as_path(), false)?;
        let paths = vec![String::from("victim.txt")];
        let victim: StartedAttempt = start_attempt(
            process,
            repository,
            "victim",
            paths.as_slice(),
            AttemptMode::Explicit,
            &editor.environment,
            &editor.extra_arguments,
        )
        .await?;
        hold_at(
            repository.marker_dir.as_path(),
            victim.token(),
            point.as_str(),
        )
        .await?;
        let arrival: MarkerWait =
            reached_at(repository, victim.token(), point.as_str(), victim.running()).await?;
        let detail = format!(
            "victim {} before its editor reached {}",
            arrival.as_str(),
            point.as_str()
        );
        return Ok(ReachedPoint {
            victim,
            expectations: vec![ExpectationObservation {
                name: String::from("victim-reached-point"),
                holds: arrival == MarkerWait::Marker,
                detail,
            }],
        });
    }
    // What: Queue the victim behind a frozen service.
    // Why: The queued point freezes first so the prepared client waits at the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point === 'queued') { service.stall(); const victim = await startQueued(...); ... }
    // ```
    if point == KillPoint::Queued {
        service.stall()?;
        let paths = vec![String::from("victim.txt")];
        let victim = start_queued(launcher, repository, "victim", paths.as_slice(), None).await?;
        let expectations: Expectations = vec![queued_expectation(std::slice::from_ref(&victim))];
        let victim_attempt: StartedAttempt = victim.attempt;
        return Ok(ReachedPoint {
            victim: victim_attempt,
            expectations,
        });
    }
    // What: Read the branch tip before starting a plain victim commit.
    // Why: The landing wait compares that tip against the branch after the victim starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = await readBranchTip(repository);
    // ```
    let work_repository = WorkRecordRepository {
        git_dir: repository.git_dir.as_path(),
        common_dir: repository.common_dir.as_path(),
        branch: repository.branch.as_str(),
    };
    let head: String =
        read_branch_tip(&work_repository).map_err(|error| return error.to_string())?;
    // What: Start a plain explicit-path victim commit.
    // Why: Both the offset and after-landing points use an unedited commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const victim = await startAttempt({ ...context, label: 'victim', paths: ['victim.txt'], mode: 'explicit' });
    // ```
    let paths = vec![String::from("victim.txt")];
    let empty_environment = std::collections::BTreeMap::new();
    let victim: StartedAttempt = start_attempt(
        process,
        repository,
        "victim",
        paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &[],
    )
    .await?;
    // What: Sleep the seeded fault offset for the offset point.
    // Why: The delay is drawn from `random.fork('kill')` within the kill window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (point === 'offset') { await sleep(planFaultOffset({ random: context.random.fork('kill'), ...KILL_WINDOW })); return { victim, expectations: [] }; }
    // ```
    if point == KillPoint::Offset {
        let mut kill_random: SeededRandom = random.fork("kill");
        let offset: i64 =
            plan_fault_offset(&mut kill_random, KILL_WINDOW_MIN_MS, KILL_WINDOW_MAX_MS)
                .map_err(|error| return error.message().to_owned())?;
        tokio::time::sleep(std::time::Duration::from_millis(offset as u64)).await;
        return Ok(ReachedPoint {
            victim,
            expectations: Vec::new(),
        });
    }
    // What: Wait for the branch to move,
    // freeze the service and kill the victim at that landed instant.
    // Why: The after-landing point kills the still-alive client in its exchange with the service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = await killWhenLanded({ context, victim, from: head });
    // ```
    let arrival = kill_when_landed(repository, service, &victim, head.as_str()).await?;
    let detail = format!("victim {} before its commit landed", arrival.as_str());
    return Ok(ReachedPoint {
        victim,
        expectations: vec![ExpectationObservation {
            name: String::from("victim-reached-point"),
            holds: arrival == crate::concurrent_report_work_record_wait::BranchMoveWait::Moved,
            detail,
        }],
    });
}

/// What:
///  Expectation that the victim's commit is on the branch as often as its kill point allows.
/// Why:
///  Landed commit lookup uses the victim's message token and the shared real-Git read path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await victimOutcome({ context, outcome, victim });
/// ```
pub async fn victim_outcome(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    outcome: VictimOutcome,
    victim: &AttemptRecord,
) -> Result<ExpectationObservation, String> {
    // What: Build the real-Git runner over the injected process boundary.
    // Why: The landed commit lookup runs through the typed read seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = realGit;
    // ```
    let runner = ProcessRealGitRunner::new(process);
    // What: Name the worktree, real Git and environment for the lookup.
    // Why: The read target carries exactly the repository fields the command needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
    // ```
    let target = GitReadTarget {
        worktree: repository.worktree.clone(),
        real_git: repository.real_git.clone(),
        real_env: repository.real_env.clone(),
    };
    // What: Ask real Git which local-branch commits carry the victim token.
    // Why: The landed count is the only fact this expectation judges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landed = (await landedCommit({ context, attempt: victim })).split('\n').filter(line => line !== '');
    // ```
    let landed: String = landed_commit(&runner, &target, victim).await?;
    let count: usize = landed
        .split('\n')
        .filter(|line| return !line.is_empty())
        .count();
    // What: Return the named expectation with the TypeScript detail text.
    // Why: Reports compare expectation names and sentences exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: `victim-commit-${outcome}`, holds: outcome === 'either' ? landed.length <= 1 : landed.length === (outcome === 'landed' ? 1 : 0), detail: `${landed.length} commits carry the victim's token` };
    // ```
    return Ok(ExpectationObservation {
        name: format!("victim-commit-{}", outcome.as_str()),
        holds: outcome.holds(count),
        detail: format!("{count} commits carry the victim's token"),
    });
}
