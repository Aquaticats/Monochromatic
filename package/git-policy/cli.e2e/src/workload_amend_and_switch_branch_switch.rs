//! What:
//!  The branch-switch-during-commit workload.
//! Why:
//!  The checked-out branch changes while a commit is held in its message editor,
//!  so the held commit must not land on the new branch and the repository must stay consistent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await branchSwitch.run(context)
//! ```

/// Import the expectation record returned by the workload.
/// What:
///     `ExpectationObservation` carries each named expectation's holds flag and detail.
/// Why:
///     The branch-switch scenario builds its three expectations directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExpectationObservation } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the marker path helper and barrier constants.
/// What:
///     `marker_path` builds the `editor-open` marker path,
///     and `BARRIER_TIMEOUT_MILLISECONDS` bounds the wait.
/// Why:
///     The scenario uses the same marker file and timeout as every hook barrier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.markerDir, `${token}.${event}`)
/// ```
use crate::commit_helper_marker_barrier::marker_path;
/// What:
///  `hold_at` and `release_at` create and remove a point's hold file so a barrier can hold a program and let it go,
///  and `BARRIER_TIMEOUT_MILLISECONDS` is the bound such a hold waits,
///  the same value every hook barrier uses.
///  Its sibling `marker_path` above names the marker file each point writes.
/// Why:
///  the branch-switch workload below holds its commit at the editor and later releases it,
///  and waits no longer than this barrier bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdAt({ markers, token, point: 'editor-open' });
/// ```
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    hold_at,
    release_at,
};
/// Import the marker wait helper and result enum.
/// What:
///     `wait_for_marker` polls a path while watching process settlement,
///     and `MarkerWait` names its three outcomes.
/// Why:
///     `reached` waits for `editor-open` or settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForMarker({ path, timeoutMs: BARRIER_TIMEOUT_MS, isSettled: running.isSettled });
/// ```
use crate::concurrent_process::{
    MarkerWait,
    wait_for_marker,
};
/// Import the scenario context and expectation list types.
/// What:
///     `ScenarioContext` carries repository,
///     ledger and seeded source,
///     and `Expectations` is the returned list.
/// Why:
///     The workload runs through the common scenario context contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// Import the repository model and real-Git helpers.
/// What:
///     `ScenarioRepository` is the ready repository,
///     `RealGitTarget` borrows its Git facts,
///     and `real_git` runs checked observation commands.
/// Why:
///     Branch setup and observation bypass the wrapper with real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// What:
///  `RealGitTarget` borrows the real Git executable,
///  environment and worktree of a ready repository,
///  and `real_git` and `git_arguments` run a checked real-Git query with them.
///  Its sibling `ScenarioRepository` above is the ready repository they are read from.
/// Why:
///  the branch setup and observation below talk to real Git,
///  bypassing the wrapper the attempt under test uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_real_git::{
    RealGitTarget,
    git_arguments,
    real_git,
};
/// Import the observation read boundary for amend evidence.
/// What:
///     `ObservationRepositoryReads` is the generic evidence boundary the run signature requires.
/// Why:
///     All amend and branch-switch workloads share one public run signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads } from './concurrent_observations_repository_reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::ObservationRepositoryReads;
/// Import the attempt mode and process boundary.
/// What:
///     `AttemptMode::Explicit` names the held commit's selection and the process starts it.
/// Why:
///     The held commit launches through the shared attempt helper.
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
///  the branch-switch workload below starts its held commit through this boundary,
///  so the test can hold it at the editor point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the attempt launcher and worktree writer.
/// What:
///     `start_attempt` launches the held commit and `write_worktree` writes `a.txt`.
/// Why:
///     The held attempt and worktree edit match the TypeScript scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAttempt, writeWorktree } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// What:
///  `write_worktree` writes one file's replacement bytes into the repository worktree
///  and records them in the ledger,
///  so the held commit captures exactly those bytes.
///  Its sibling `start_attempt` above launches the commit that captures them.
/// Why:
///  the branch-switch workload below writes `a.txt` through it before it starts the held commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeWorktree({ path: 'a.txt', bytes })
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the editor options converted for worker attempts.
/// What:
///     `editor_attempt_for_worker` supplies `-e` and `GIT_EDITOR`.
/// Why:
///     The held commit asks Git to open the suite's scripted editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { editorOptions } from './editor-attempt-fixture.ts';
/// ```
use crate::concurrent_worker_editor_attempt::editor_attempt_for_worker;
/// Import the auxiliary wrapper command helper.
/// What:
///     `run_wrapper` runs the wrapper switch command and records its auxiliary outcome.
/// Why:
///     The scenario checks that the wrapper refuses the switch while files are modified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWrapper } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_attempt_launch::run_wrapper;
/// Import the repository path constant.
/// What:
///     `BRANCH_SWITCH_PATH` names the edited repository path `a.txt`.
/// Why:
///     The workload mutates the same path the options seeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = 'a.txt';
/// ```
use crate::workload_amend_and_switch_repository_options::BRANCH_SWITCH_PATH;
/// Import the process-to-repository command adapter.
/// What:
///     `WorkloadRepositoryRunner` lets real-Git helpers run through the injected process.
/// Why:
///     Branch setup and observation commands use the process boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
/// ```
use crate::workload_amend_and_switch_runner::WorkloadRepositoryRunner;
/// Import deterministic synthetic text generation.
/// What:
///     `synthesize_text` produces the 300-byte `a.txt` bytes.
/// Why:
///     The held attempt captures exactly those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import JavaScript-compatible number and whitespace text helpers.
/// What:
///     `javascript_number_to_string` spells the attempt exit code,
///     and `trim_javascript_whitespace` trims Git output.
/// Why:
///     Expectation details and branch tips match the TypeScript text exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); String(exitCode);
/// ```
use crate::seeded_random_number_text::{
    javascript_number_to_string,
    trim_javascript_whitespace,
};
/// Import the duration type for the marker wait bound.
/// What:
///     `Duration` carries the barrier timeout in milliseconds.
/// Why:
///     `wait_for_marker` takes a duration bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeoutMs: BARRIER_TIMEOUT_MS
/// ```
use std::time::Duration;

/// What:
///  Text size of the branch-switch workload's written bytes.
/// Why:
///  The TypeScript scenario writes 300 bytes of synthesized text for `a.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 300;
/// ```
const BRANCH_SWITCH_FILE_BYTES: f64 = 300.0;

/// What:
///  Expectation name for reaching the editor marker.
/// Why:
///  The captured expectation list uses this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'held-commit-reached-editor'
/// ```
pub const HELD_COMMIT_REACHED_EDITOR_NAME: &str = "held-commit-reached-editor";

/// What:
///  Expectation name for the wrapper's refused branch switch.
/// Why:
///  The captured expectation list uses this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'wrapper-switch-refused'
/// ```
pub const WRAPPER_SWITCH_REFUSED_NAME: &str = "wrapper-switch-refused";

/// What:
///  Expectation name for keeping the commit off the switched branch.
/// Why:
///  The captured expectation list uses this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'commit-not-on-switched-branch'
/// ```
pub const COMMIT_NOT_ON_SWITCHED_BRANCH_NAME: &str = "commit-not-on-switched-branch";

/// What:
///  Run the branch-switch-during-commit workload.
/// Why:
///  Sets up branches,
///  holds a commit at `editor-open`,
///  switches branches through wrapper refusal and real Git,
///  then releases and checks the branch tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await branchSwitch.run(context)
/// ```
///
/// # Errors
///  Returns any failed Git command,
///  write,
///  launch,
///  barrier or settlement message.
pub async fn run_branch_switch_during_commit<Reads: ObservationRepositoryReads + Sync + ?Sized>(
    context: ScenarioContext<'_, ScenarioRepository>,
    process: &dyn ConcurrentWorkerProcess,
    _reads: &Reads,
) -> Result<Expectations, String> {
    // What: Borrow the process boundary as a repository command runner.
    // Why: Every real-Git command runs through the injected process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = { run: (command) => process.start(command).then((r) => r.outcome) };
    // ```
    let runner: WorkloadRepositoryRunner<'_> = WorkloadRepositoryRunner::new(process);
    // What: Borrow the repository's real-Git target.
    // Why: Branch setup and observation commands use the same worktree and environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = { realGit: repository.realGit, realEnv: repository.realEnv, worktree: repository.worktree };
    // ```
    let target: RealGitTarget<'_> = RealGitTarget {
        real_git: context.repository.real_git.as_path(),
        real_env: &context.repository.real_env,
        worktree: context.repository.worktree.as_path(),
    };
    // What: Create the `side` branch and push it upstream.
    // Why: Both branches must have an upstream before the switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository, args: ['branch', 'side'] });
    // await realGit({ repository, args: ['push', '--quiet', '--set-upstream', 'origin', 'side'] });
    // ```
    let _branch = real_git(&runner, &target, &git_arguments(&["branch", "side"]), None).await?;
    let _push = real_git(
        &runner,
        &target,
        &git_arguments(&[
            "push",
            "--quiet",
            "--set-upstream",
            "origin",
            "side",
        ]),
        None,
    )
    .await?;
    // What: Point the main branch at its upstream.
    // Why: The scenario isolates the held commit's branch check from upstream setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository, args: ['branch', '--quiet', '--set-upstream-to=origin/main', 'main'] });
    // ```
    let _upstream = real_git(
        &runner,
        &target,
        &git_arguments(&[
            "branch",
            "--quiet",
            "--set-upstream-to=origin/main",
            "main",
        ]),
        None,
    )
    .await?;
    // What: Fork the `a` label and synthesize the edited bytes.
    // Why: The held attempt captures these exact 300 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = synthesizeText({ random: context.random.fork('a'), size: 300 });
    // ```
    let mut text_random = context.random.fork("a");
    let bytes: Vec<u8> = synthesize_text(&mut text_random, BRANCH_SWITCH_FILE_BYTES)
        .map_err(|error| return error.message().to_owned())?;
    // What: Write the edited bytes into the worktree.
    // Why: The held commit is over a modified tracked file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWorktree({ ...context, path: 'a.txt', bytes });
    // ```
    write_worktree(
        context.repository,
        &mut *context.ledger,
        BRANCH_SWITCH_PATH,
        Some(bytes.as_slice()),
    )
    .await?;
    // What: Build the scripted-editor options for the held attempt.
    // Why: The commit asks Git to open the editor with `-e` and `GIT_EDITOR`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const editor = editorOptions({ repository });
    // ```
    let editor = editor_attempt_for_worker(
        context.repository.scripted_editor_program.as_path(),
        false,
    )?;
    // What: Start the held explicit-path commit.
    // Why: It stays in its editor while the branch changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = await startAttempt({ ...context, label: 'held', paths: ['a.txt'], mode: 'explicit', ...editor });
    // ```
    let held = start_attempt(
        process,
        context.repository,
        "held",
        &[BRANCH_SWITCH_PATH.to_owned()],
        AttemptMode::Explicit,
        &editor.environment,
        &editor.extra_arguments,
    )
    .await?;
    // What: Arm the `editor-open` hold barrier for this attempt token.
    // Why: The scripted editor blocks until the scenario releases it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await holdAt({ repository, token: held.token, event: 'editor-open' });
    // ```
    hold_at(
        context.repository.marker_dir.as_path(),
        held.token(),
        "editor-open",
    )
    .await?;
    // What: Wait for the editor-open marker or the attempt settling.
    // Why: The scenario records whether the editor was reached before settlement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrival = await reached({ repository, token: held.token, running: held.running, event: 'editor-open' });
    // ```
    let open_marker: std::path::PathBuf = marker_path(
        context.repository.marker_dir.as_path(),
        held.token(),
        "editor-open",
    );
    let settled = || return held.running().is_settled();
    let settled_callback: &dyn Fn() -> bool = &settled;
    let arrival: MarkerWait = wait_for_marker(
        open_marker.as_path(),
        Duration::from_millis(BARRIER_TIMEOUT_MILLISECONDS),
        Some(settled_callback),
    )
    .await?;
    // What: Read the side branch tip before the switch.
    // Why: The final expectation compares it with the tip after release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sideBefore = (await realGit({ repository, args: ['rev-parse', 'refs/heads/side'] })).trim();
    // ```
    let side_before_output: String = real_git(
        &runner,
        &target,
        &git_arguments(&["rev-parse", "refs/heads/side"]),
        None,
    )
    .await?;
    let side_before: String = trim_javascript_whitespace(side_before_output.as_str()).to_owned();
    // What: Ask the wrapper to switch branches while files are modified.
    // Why: Its policy must refuse that switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const switched = await runWrapper({ ...context, label: 'switch side', args: ['switch', 'side'], mustSucceed: false });
    // ```
    let switched = run_wrapper(
        process,
        context.repository,
        &mut *context.ledger,
        "switch side",
        &[String::from("switch"), String::from("side")],
        false,
    )
    .await?;
    // What: Switch branches with real Git, as a user bypassing the wrapper would.
    // Why: The held commit must observe the branch change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository, args: ['switch', '--quiet', 'side'] });
    // ```
    let _switched = real_git(
        &runner,
        &target,
        &git_arguments(&["switch", "--quiet", "side"]),
        None,
    )
    .await?;
    // What: Release the held commit from its editor barrier.
    // Why: The attempt can finish and report its outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releaseAt({ repository, token: held.token, event: 'editor-open' });
    // ```
    release_at(
        context.repository.marker_dir.as_path(),
        held.token(),
        "editor-open",
    )
    .await?;
    // What: Await and record the finished held attempt.
    // Why: Its outcome explains whether anything landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await held.finished;
    // ```
    let record = held.finish(&mut *context.ledger).await?;
    // What: Read the side branch tip after the held commit finished.
    // Why: The final expectation requires it unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sideAfter = (await realGit({ repository, args: ['rev-parse', 'refs/heads/side'] })).trim();
    // ```
    let side_after_output: String = real_git(
        &runner,
        &target,
        &git_arguments(&["rev-parse", "refs/heads/side"]),
        None,
    )
    .await?;
    let side_after: String = trim_javascript_whitespace(side_after_output.as_str()).to_owned();
    // What: Build the editor arrival expectation.
    // Why: It requires the marker rather than settlement or timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { name: 'held-commit-reached-editor', holds: arrival === 'marker', detail: `the held commit ${arrival} before its editor opened` }
    // ```
    let arrival_expectation = ExpectationObservation {
        name: String::from(HELD_COMMIT_REACHED_EDITOR_NAME),
        holds: arrival == MarkerWait::Marker,
        detail: format!(
            "the held commit {} before its editor opened",
            arrival.as_str()
        ),
    };
    // What: Build the wrapper refusal expectation.
    // Why: It holds only when the wrapper command exited non-zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { name: 'wrapper-switch-refused', holds: switched.exitCode !== 0, detail: 'the wrapper switched branches while tracked files were modified' }
    // ```
    let refusal_expectation = ExpectationObservation {
        name: String::from(WRAPPER_SWITCH_REFUSED_NAME),
        holds: switched.exit_code != 0.0,
        detail: String::from("the wrapper switched branches while tracked files were modified"),
    };
    // What: Build the unchanged-side-branch expectation.
    // Why: Its detail names both tips and the held attempt exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { name: 'commit-not-on-switched-branch', holds: sideAfter === sideBefore, detail: `the branch switched to moved from ${sideBefore} to ${sideAfter}; the held commit exited ${String(record.outcome.exitCode)}` }
    // ```
    let exit_text: String = javascript_number_to_string(record.outcome.exit_code);
    let tip_expectation = ExpectationObservation {
        name: String::from(COMMIT_NOT_ON_SWITCHED_BRANCH_NAME),
        holds: side_after == side_before,
        detail: format!(
            "the branch switched to moved from {side_before} to {side_after}; the held commit exited {exit_text}"
        ),
    };
    // What: Return the expectations in report order.
    // Why: The suite compares names,
    // holds flags and detail text in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [arrivalExpectation, refusalExpectation, tipExpectation];
    // ```
    return Ok(vec![
        arrival_expectation,
        refusal_expectation,
        tip_expectation,
    ]);
}
