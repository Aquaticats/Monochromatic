//! What:
//!  The replay degradation workloads:
//!  a commit held in its editor while another lands,
//!  and a burst of disjoint commits on Git without replay plumbing.
//! Why:
//!  Both scenarios prove a commit that loses a landing race fails fast with
//!  `concurrent-commit/head-moved` and exit 1 instead of corrupting state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-replay-degradation-fixture.ts: failedFast, landedOrFailedFast, failsFast, burst
//! ```

/// Import marker path construction.
/// What:
///     `marker_path` builds `<markers>/<token>.<event>` for the editor barrier.
/// Why:
///     The wait polls the exact marker path the wrapper editor writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.markerDir, `${token}.${event}`)
/// ```
use crate::commit_helper_marker_barrier::marker_path;
/// Import the scenario expectation record.
/// What:
///     `ExpectationObservation` is one named holds and detail record.
/// Why:
///     Each scenario returns these exact expectation records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = RunObservation['expectations'][number];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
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
/// Import the barrier release helper and its timeout bound.
/// What:
///     `release_at` writes the release marker and `BARRIER_TIMEOUT_MILLISECONDS`
///     is the sixty second marker wait bound.
/// Why:
///     The held commit waits for its editor release and the barrier waits with the shared bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { releaseAt, BARRIER_TIMEOUT_MS } from './barrier-fixture';
/// ```
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    release_at,
};
/// Import the marker wait result.
/// What:
///     `MarkerWait` is the marker,
///     settled or timeout outcome of the bounded wait.
/// Why:
///     The held commit's expectation compares its barrier outcome with `marker`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerWait = 'marker' | 'settled' | 'timeout';
/// ```
use crate::concurrent_process_markers::{
    MarkerWait,
    wait_for_marker,
};
/// Import policy event extraction.
/// What:
///     `extract_policy_events` decodes the JSONL event lines from wrapper stderr.
/// Why:
///     Fast failure requires exactly one `core-finding:concurrent-commit/head-moved` event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extractPolicyEvents } from './jsonl-event-fixture';
/// ```
use crate::concurrent_report_jsonl_events::extract_policy_events;
/// Import the mutable scenario ledger.
/// What:
///     `WorkloadLedger` records writes and finished attempts.
/// Why:
///     Workloads write seeded files and settle attempts into the caller's ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the attempt and outcome records and JavaScript number spelling.
/// What:
///     `AttemptMode` selects explicit commits,
///     `AttemptRecord` holds a settled attempt and `javascript_number_to_string`
///     prints exit codes as TypeScript's `String(exitCode)` does.
/// Why:
///     The expectations quote the exit code and inspect attempt outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(attempt.outcome.exitCode)
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
};
/// Import the scenario repository model and path spelling.
/// What:
///     `ScenarioRepository` carries the worktree,
///     marker directory and editor program,
///     and `path_text` spells a path for the environment.
/// Why:
///     The held commit sets `GIT_EDITOR` to the repository's editor program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture';
/// ```
use crate::concurrent_repository_model::{
    ScenarioRepository,
    path_text,
};
/// Import real-Git output and worker launch actions.
/// What:
///     `real_git_output` answers `rev-parse HEAD`,
///     `start_attempt` launches explicit commits,
///     `write_worktree` records file writes and `run_disjoint_workers` rewrites and commits disjoint worker files.
/// Why:
///     Both replay degradation scenarios use these exact worker operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture';
/// import { startAttempt, writeWorktree } from './worker-fixture';
/// import { runDisjointWorkers } from './scenario-helper-fixture';
/// ```
use crate::concurrent_worker_attempt_launch::start_attempt;
/// Import the worker process boundary.
/// What:
///     `ConcurrentWorkerProcess` starts commands and answers checked queries.
/// Why:
///     The workloads start attempts and read `HEAD` only through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './worker-process';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
///     `real_git_output` runs a real-Git command through the injected process boundary and returns its standard output.
/// Why:
///     the degraded replay checks read `HEAD` before and after the winner's commit.
use crate::concurrent_worker_repository::real_git_output;
/// What:
///     `write_worktree` writes one file's replacement bytes into the worktree and records them in the ledger.
/// Why:
///     the fails-fast scenario writes its synthesized bytes into both held files.
use crate::concurrent_worker_worktree::write_worktree;
/// Import worker plan and disjoint run helpers.
/// What:
///     `disjoint_plans`,
/// `run_disjoint_workers` and `SEED_TEXT_BYTES` start the burst's committed files and rewrite them with seeded text.
/// Why:
///     The burst scenario uses the shared disjoint worker helper directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { disjointPlans, runDisjointWorkers } from './scenario-helper-fixture';
/// ```
use crate::scenario_worker_plans::{
    disjoint_plans,
    run_disjoint_workers,
};
/// Import the deterministic seeded source.
/// What:
///     `SeededRandom` forks per path and draws the burst worker count.
/// Why:
///     Every seeded decision derives from the scenario's workload generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
///     `javascript_number_to_string` prints a number the way JavaScript does,
/// and `trim_javascript_whitespace` trims the whitespace JavaScript's trim() trims.
/// Why:
///     the degradation expectations report exit codes and stderr text exactly as the captured JavaScript run did.
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import seeded synthetic text generation.
/// What:
///     `synthesize_text` generates canonical text bytes of a target size.
/// Why:
///     The fails-fast scenario writes 400 target bytes to both tracked files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import the ordered environment and duration types.
/// What:
///     `BTreeMap<String, String>` is the sorted environment map and `Duration` carries the barrier wait bound.
/// Why:
///     The held attempt passes `GIT_EDITOR` and the marker wait uses a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { GIT_EDITOR: repository.editorProgram };
/// ```
use std::collections::BTreeMap;
/// What:
///     `Duration` is a span of time used here for the marker wait bound;
///     its sibling a bare millisecond integer would lose the unit.
/// Why:
///     the held attempt waits for its marker with a bounded duration.
use std::time::Duration;

/// What:
///  Finding a commit that cannot replay reports.
/// Why:
///  The fast-failure check requires this exact finding code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAD_MOVED = 'concurrent-commit/head-moved';
/// ```
const HEAD_MOVED: &str = "concurrent-commit/head-moved";

/// What:
///  Smallest worker count the burst scenario draws.
/// Why:
///  The seeded range draws between four and eight agents inclusive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_RANGE = { min: 4, max: 8 };
/// ```
const REPLAY_BURST_MIN_WORKERS: f64 = 4.0;

/// What:
///  Largest worker count the burst scenario draws.
/// Why:
///  Repository seed files always hold this many worker paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKER_RANGE = { min: 4, max: 8 };
/// ```
pub(crate) const REPLAY_BURST_MAX_WORKERS: f64 = 8.0;

/// What:
///  Largest worker start offset in milliseconds.
/// Why:
///  The burst spreads worker starts over this seeded jitter bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_JITTER_MS = 40;
/// ```
const REPLAY_BURST_MAX_JITTER_MILLISECONDS: f64 = 40.0;

/// What:
///  Text size of the rewritten files in the fails-fast scenario.
/// Why:
///  Both tracked files receive 400 target bytes of seeded text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// size: 400
/// ```
const REPLAY_FILE_BYTES: f64 = 400.0;

/// What:
///  Whether an attempt failed exactly as a commit that cannot replay must.
/// Why:
///  It requires exit 1,
///  one `head-moved` core finding and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedFast(attempt) {
///   const events = extractPolicyEvents(attempt.outcome.stderr).events.map((event) => `${event.type}:${event.code ?? ''}`);
///   return attempt.outcome.exitCode === 1 && events.length === 1 && events[0] === `core-finding:${HEAD_MOVED}`;
/// }
/// ```
fn failed_fast(attempt: &AttemptRecord) -> bool {
    let extraction = extract_policy_events(attempt.outcome.stderr.as_str());
    let mut described: Vec<String> = Vec::with_capacity(extraction.events.len());
    for event in &extraction.events {
        let code: &str = event.code.as_deref().unwrap_or_default();
        described.push(format!("{}:{code}", event.event_type));
    }
    let expected: String = format!("core-finding:{HEAD_MOVED}");
    return attempt.outcome.exit_code == 1.0 && described.len() == 1 && described[0] == expected;
}

/// What:
///  The last two trimmed stderr lines joined with a pipe.
/// Why:
///  Failure details quote the bounded tail of each unexpected attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stderr.trim().split('\n').slice(-2).join(' | ')
/// ```
fn tail_two_lines(text: &str) -> String {
    let trimmed: &str = trim_javascript_whitespace(text);
    let lines: Vec<&str> = trimmed.split('\n').collect();
    let start: usize = lines.len().saturating_sub(2);
    return lines[start..].join(" | ");
}

/// What:
///  Expectation that every attempt landed or failed fast.
/// Why:
///  Any other exit is an unexpected outcome the burst must report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function landedOrFailedFast(attempts) {
///   const other = attempts.filter((attempt) => attempt.outcome.exitCode !== 0 && !failedFast(attempt));
///   return { name: 'landed-or-failed-fast', holds: other.length === 0, detail: other.map(...).join('; ') };
/// }
/// ```
fn landed_or_failed_fast(attempts: &[AttemptRecord]) -> ExpectationObservation {
    let mut details: Vec<String> = Vec::new();
    for attempt in attempts {
        if attempt.outcome.exit_code == 0.0 || failed_fast(attempt) {
            continue;
        }
        let exit_text: String = javascript_number_to_string(attempt.outcome.exit_code);
        details.push(format!(
            "{} exited {exit_text}: {}",
            attempt.label,
            tail_two_lines(attempt.outcome.stderr.as_str())
        ));
    }
    return ExpectationObservation {
        name: String::from("landed-or-failed-fast"),
        holds: details.is_empty(),
        detail: details.join("; "),
    };
}

/// What:
///  Run the replay degradation scenario that holds one commit in its editor.
/// Why:
///  The held commit loses the landing race and must fail fast without moving the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewrite both files; const held = await startAttempt({ ... -e, GIT_EDITOR });
/// const inEditor = await reached({ ... }); const winner = await (await startAttempt(...)).finished;
/// const headAfterWinner = ...; await releaseAt(...); const heldRecord = await held.finished;
/// const headAfterHeld = ...; return [held-reached-editor, winner-lands, held-fails-fast-with-head-moved, held-lands-nothing];
/// ```
pub(crate) async fn run_replay_fails_fast(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
) -> Result<Expectations, String> {
    // What: Rewrite both tracked files with 400 target bytes of seeded text.
    // Why: Both attempts must capture fresh bytes before their commits start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of ['held.txt', 'winner.txt']) {
    //   await writeWorktree({ repository, ledger, path, bytes: synthesizeText({ random: random.fork(path), size: 400 }) });
    // }
    // ```
    for path in ["held.txt", "winner.txt"] {
        let mut child: SeededRandom = random.fork(path);
        let bytes: Vec<u8> = synthesize_text(&mut child, REPLAY_FILE_BYTES)
            .map_err(|error| return error.message().to_owned())?;
        write_worktree(repository, ledger, path, Some(bytes.as_slice())).await?;
    }
    // What: Build the held commit's editor environment and extra argument.
    // Why: `-e` with `GIT_EDITOR` makes the wrapper hold the commit in the editor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { GIT_EDITOR: repository.editorProgram };
    // const extraArgs = ['-e'];
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("GIT_EDITOR"),
        path_text(repository.editor_program.as_path()),
    );
    let extra_arguments: Vec<String> = vec![String::from("-e")];
    let held_paths: Vec<String> = vec![String::from("held.txt")];
    // What: Start the commit that waits in its editor.
    // Why: The held attempt's token and running handle drive the barrier and release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = await startAttempt({ repository, ledger, label: 'held', paths: ['held.txt'], mode: 'explicit', extraArgs: ['-e'], env });
    // ```
    let held = start_attempt(
        process,
        repository,
        "held",
        held_paths.as_slice(),
        AttemptMode::Explicit,
        &environment,
        &extra_arguments,
    )
    .await?;
    // What: Wait until the held commit reaches its editor marker or settles.
    // Why: The winner starts only after the held commit entered its editor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const settled = () => held.running.isSettled();
    // const inEditor = await waitForMarker({ path: join(repository.markerDir, `${held.token}.editor`), timeoutMs: BARRIER_TIMEOUT_MS, isSettled: settled });
    // ```
    let marker: std::path::PathBuf =
        marker_path(repository.marker_dir.as_path(), held.token(), "editor");
    let in_editor: MarkerWait = {
        let settled = || return held.running().is_settled();
        let is_settled: &dyn Fn() -> bool = &settled;
        wait_for_marker(
            marker.as_path(),
            Duration::from_millis(BARRIER_TIMEOUT_MILLISECONDS),
            Some(is_settled),
        )
        .await?
    };
    // What: Start and settle the winner while the held commit waits.
    // Why: The winner moves the branch the held commit later tries to land on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const winner = await (await startAttempt({ repository, ledger, label: 'winner', paths: ['winner.txt'], mode: 'explicit' })).finished;
    // ```
    let empty_environment: BTreeMap<String, String> = BTreeMap::new();
    let empty_arguments: Vec<String> = Vec::new();
    let winner_paths: Vec<String> = vec![String::from("winner.txt")];
    let winner_started = start_attempt(
        process,
        repository,
        "winner",
        winner_paths.as_slice(),
        AttemptMode::Explicit,
        &empty_environment,
        &empty_arguments,
    )
    .await?;
    let winner: AttemptRecord = winner_started.finish(ledger).await?;
    // What: Read the branch after the winner landed.
    // Why: The held commit must leave this exact branch position unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const headAfterWinner = (await realGit({ repository, args: ['rev-parse', 'HEAD'] })).trim();
    // ```
    let head_after_winner: String = real_git_output(process, repository, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    // What: Release the held commit's editor barrier.
    // Why: The held commit now attempts to land on the moved branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await releaseAt({ repository, token: held.token, event: 'editor' });
    // ```
    release_at(repository.marker_dir.as_path(), held.token(), "editor").await?;
    // What: Settle the held commit and read the branch again.
    // Why: The result decides both fast-failure and unchanged-branch expectations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldRecord = await held.finished;
    // const headAfterHeld = (await realGit({ repository, args: ['rev-parse', 'HEAD'] })).trim();
    // ```
    let held_record: AttemptRecord = held.finish(ledger).await?;
    let head_after_held: String = real_git_output(process, repository, &["rev-parse", "HEAD"])
        .await?
        .trim()
        .to_owned();
    // What: Build the four named expectation records.
    // Why: They pin the barrier arrival,
    // winner landing,
    // fast failure and unchanged branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   { name: 'held-reached-editor', holds: inEditor === 'marker', detail: `the held commit's editor barrier ended with ${inEditor}` },
    //   { name: 'winner-lands', holds: winner.outcome.exitCode === 0, detail: `winner exited ...` },
    //   { name: 'held-fails-fast-with-head-moved', holds: failedFast(heldRecord), detail: `held exited ...` },
    //   { name: 'held-lands-nothing', holds: headAfterHeld === headAfterWinner, detail: `HEAD moved from ... to ...` },
    // ];
    // ```
    let winner_exit: String = javascript_number_to_string(winner.outcome.exit_code);
    let winner_error: &str = trim_javascript_whitespace(winner.outcome.stderr.as_str());
    let held_exit: String = javascript_number_to_string(held_record.outcome.exit_code);
    let held_error: &str = trim_javascript_whitespace(held_record.outcome.stderr.as_str());
    return Ok(vec![
        ExpectationObservation {
            name: String::from("held-reached-editor"),
            holds: in_editor == MarkerWait::Marker,
            detail: format!(
                "the held commit's editor barrier ended with {}",
                in_editor.as_str()
            ),
        },
        ExpectationObservation {
            name: String::from("winner-lands"),
            holds: winner.outcome.exit_code == 0.0,
            detail: format!("winner exited {winner_exit}: {winner_error}"),
        },
        ExpectationObservation {
            name: String::from("held-fails-fast-with-head-moved"),
            holds: failed_fast(&held_record),
            detail: format!("held exited {held_exit}: {held_error}"),
        },
        ExpectationObservation {
            name: String::from("held-lands-nothing"),
            holds: head_after_held == head_after_winner,
            detail: format!("HEAD moved from {head_after_winner} to {head_after_held}"),
        },
    ]);
}

/// What:
///  Run the replay degradation burst of disjoint commits.
/// Why:
///  Each agent must land or fail fast and at least one commit must land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = await runDisjointWorkers({ context, plans: disjointPlans(context.random.integer(WORKER_RANGE)), maxJitterMs: 40 });
/// return [landedOrFailedFast(attempts), { name: 'some-commit-lands', holds: attempts.some((a) => a.outcome.exitCode === 0), detail: 'no commit landed' }];
/// ```
pub(crate) async fn run_replay_burst(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &mut SeededRandom,
) -> Result<Expectations, String> {
    // What: Draw the worker count in the inclusive seeded range.
    // Why: Each seed fixes how many disjoint agents commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = context.random.integer({ min: 4, max: 8 });
    // ```
    let worker_count: i64 = random
        .integer(REPLAY_BURST_MIN_WORKERS, REPLAY_BURST_MAX_WORKERS)
        .map_err(|error| return error.message().to_owned())?;
    // What: Build one explicit plan per disjoint worker file.
    // Why: Plans label `w<index>` and own `w-<index>.txt` in seeded order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = disjointPlans(count);
    // ```
    let plans = disjoint_plans(worker_count as f64);
    // What: Rewrite every path and run all workers with seeded jitter.
    // Why: The helper owns rewrites,
    // offsets and concurrent settlement through the process trait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await runDisjointWorkers({ context, plans, maxJitterMs: 40 });
    // ```
    let attempts: Vec<AttemptRecord> = run_disjoint_workers(
        process,
        repository,
        random,
        ledger,
        plans.as_slice(),
        REPLAY_BURST_MAX_JITTER_MILLISECONDS,
    )
    .await
    .map_err(|error| return error.message().to_owned())?;
    // What: Report landed-or-failed-fast and some-commit-lands expectations.
    // Why: A burst where every commit fails fast still violates the accepted design.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   landedOrFailedFast(attempts),
    //   { name: 'some-commit-lands', holds: attempts.some((a) => a.outcome.exitCode === 0), detail: 'no commit landed' },
    // ];
    // ```
    let some_lands: ExpectationObservation = ExpectationObservation {
        name: String::from("some-commit-lands"),
        holds: attempts
            .iter()
            .any(|attempt| return attempt.outcome.exit_code == 0.0),
        detail: String::from("no commit landed"),
    };
    return Ok(vec![landed_or_failed_fast(attempts.as_slice()), some_lands]);
}
