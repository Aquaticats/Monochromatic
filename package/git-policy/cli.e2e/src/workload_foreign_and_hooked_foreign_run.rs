//! What:
//! Foreign unproven index-lock workload.
//! Why:
//! Runs a real-Git editor hold while three explicit agents commit and judges their outcomes.

/// Import the scenario's shared constants from its parent module.
///
/// What:
///     `FOREIGN_BYSTANDERS` is the number of explicit-path agents running beside the foreign holder,
///     `FOREIGN_FILE_BYTES` the text size of their foreign file,
///     `FOREIGN_FILE_NAME` the tracked path the foreign commit changes,
///     and `FOREIGN_HOLD_MILLISECONDS` how long the holder keeps `index.lock` after the bystanders start;
///     their sibling literals here would drift from the scenario's own fixture values.
/// Why:
///     the scenario seeds that file and holds the lock for that time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOREIGN_BYSTANDERS, FOREIGN_FILE_BYTES, FOREIGN_FILE_NAME, FOREIGN_HOLD_MILLISECONDS } from './workload-foreign-and-hooked.ts';
/// ```
use super::{
    FOREIGN_BYSTANDERS,
    FOREIGN_FILE_BYTES,
    FOREIGN_FILE_NAME,
    FOREIGN_HOLD_MILLISECONDS,
};
/// Import the marker path builder.
///
/// What:
///     `marker_path` builds the path of one named marker for a commit token;
///     its sibling a literal path here would drift from where the fake writes its markers.
/// Why:
///     the scenario waits for and releases the foreign holder's editor marker by this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markerPath } from './commit-helper-marker-barrier.ts';
/// ```
use crate::commit_helper_marker_barrier::marker_path;
/// Import the record of one named expectation and its verdict.
///
/// What:
///     `ExpectationObservation` holds one expectation's name,
///     whether it held and a detail text;
///     its sibling a bare boolean would lose the name and the deciding detail.
/// Why:
///     the scenario answers its three named expectations in this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExpectationObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the scenario expectation list type.
///
/// What:
///     `Expectations` is the named expectation list a workload answers;
///     its sibling a single observation would lose the other expectations.
/// Why:
///     `run_foreign_unproven` returns its three expectations as one list of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expectations } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the barrier deadline and release helper.
///
/// What:
///     `BARRIER_TIMEOUT_MILLISECONDS` is the bound in milliseconds a marker wait may take,
///     and `release_at` writes the marker file that ends a hold;
///     their sibling literals here would drift from the shared barrier rules.
/// Why:
///     the scenario waits for the editor marker under that bound and releases the holder through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BARRIER_TIMEOUT_MILLISECONDS, releaseAt } from './concurrent-leftovers-barrier.ts';
/// ```
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    release_at,
};
/// Import the marker wait helper and its result.
///
/// What:
///     `wait_for_marker` waits until one marker file exists,
///     checking an optional settled predicate beside it,
///     and `MarkerWait` names how the wait ended (marker seen or process settled);
///     their sibling a fixed sleep would make the scenario slow and flaky.
/// Why:
///     the scenario waits for the foreign editor's marker and records how that wait ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MarkerWait, waitForMarker } from './concurrent-process-markers.ts';
/// ```
use crate::concurrent_process_markers::{
    MarkerWait,
    wait_for_marker,
};
/// Import the policy event extractor the bystander judgement reads.
///
/// What:
///     `extract_policy_events` reads each JSONL policy event line out of a process's standard error;
///     its sibling a substring search would miss a line with extra fields.
/// Why:
///     `bystander_problem` needs each failure event's code to judge a bystander's exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extractPolicyEvents } from './concurrent-report-jsonl-events.ts';
/// ```
use crate::concurrent_report_jsonl_events::extract_policy_events;
/// Import the ledger the workload writes its harness intents to.
///
/// What:
///     `WorkloadLedger` records harness writes and attempts for one scenario run;
///     its sibling a plain list would lose the attempt records.
/// Why:
///     the scenario records the foreign file write and the bystander attempts through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the finished attempt record.
///
/// What:
///     `AttemptRecord` holds one attempt's label,
///     mode and process outcome;
///     its sibling a process outcome alone would lose the label and mode.
/// Why:
///     `bystander_problem` reads a finished attempt's label and outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AttemptRecord } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the scenario repository record.
///
/// What:
///     `ScenarioRepository` supplies the worktree,
///     common directory,
///     marker folder and environment for one scenario run;
///     its sibling a bare path would lose the rest of the record.
/// Why:
///     the scenario writes its foreign file and starts its holds against this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScenarioRepository } from './concurrent-repository-model.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;
/// Import the starter of a real-Git commit held in the editor.
///
/// What:
///     `start_foreign_commit` starts a real-Git commit that opens a scripted editor and holds there;
///     its sibling `start_attempt` would go through the wrapper whose index lock this scenario tests.
/// Why:
///     the scenario needs a real-Git commit holding `index.lock` to test the bystanders against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startForeignCommit } from './concurrent-worker-foreign-commit.ts';
/// ```
use crate::concurrent_worker_foreign_commit::start_foreign_commit;
/// Import the injectable process boundary the scenario starts commits through.
///
/// What:
///     `ConcurrentWorkerProcess` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the scenario untestable without Git.
/// Why:
///     the scenario starts its foreign and bystander commits through the passed boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess } from './concurrent-worker-process.ts';
/// ```
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Import the worktree writer that records its intent in the ledger.
///
/// What:
///     `write_worktree` writes bytes to a worktree path and records the harness intent in the ledger;
///     its sibling `std::fs::write` would leave the ledger without the write's record.
/// Why:
///     the scenario writes its foreign file through it so observation can compare against that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeWorktree } from './concurrent-worker-worktree.ts';
/// ```
use crate::concurrent_worker_worktree::write_worktree;
/// Import the worker plan and launch helpers.
///
/// What:
///     `disjoint_plans` builds one plan per worker with disjoint paths,
///     `finish_all` settles every started attempt and records them in the ledger,
///     `rewrite_paths` rewrites each plan's paths with seeded text,
///     `start_workers` starts every plan's worker,
///     and `WorkerPlan` holds one worker's label and paths;
///     their sibling starting workers here would repeat the shared plan rules.
/// Why:
///     the scenario builds,
///     rewrites,
///     starts and finishes its bystander workers through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   WorkerPlan, disjointPlans, finishAll, rewritePaths, startWorkers,
/// } from './scenario-worker-plans-workers.ts';
/// ```
use crate::scenario_worker_plans_workers::{
    WorkerPlan,
    disjoint_plans,
    finish_all,
    rewrite_paths,
    start_workers,
};
/// Import the seeded random source the scenario forks its texts from.
///
/// What:
///     `SeededRandom` is the reproducible random stream a scenario forks labelled sub-streams from;
///     its sibling a global random source would make the captured expectations unreplayable.
/// Why:
///     the scenario forks its foreign text and its bystander plans from this source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import the JavaScript-compatible number printer.
///
/// What:
///     `javascript_number_to_string` prints a number the way TypeScript's `String(number)` does;
///     its sibling Rust's default formatting would print `0` as `0` where TypeScript prints `0`
///     and print whole floats without the decimal TypeScript shows for some values.
/// Why:
///     the scenario's detail texts quote exit codes in the captured TypeScript form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: String(exitCode)
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the deterministic text generator.
///
/// What:
///     `synthesize_text` builds fixed-length seeded bytes from a random source;
///     its sibling a fresh random string would make the captured expectations unreplayable.
/// Why:
///     the scenario writes the seeded foreign file through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './trace-replay-content.ts';
/// ```
use crate::trace_replay_content::synthesize_text;
/// Import the duration type for the waits and hold.
///
/// What:
///     `Duration` is a span of time the async runtime's wait and sleep take;
///     its sibling a bare integer would lose the unit of the millisecond bounds.
/// Why:
///     the scenario sleeps for the foreign hold and gives the marker wait its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout(resolve, ms)
/// ```
use std::time::Duration;

/// What:
/// Describe an unacceptable bystander outcome.
/// Why:
/// Exit zero or exit two naming `index-lock-unproven-owner` alone is accepted.
pub(super) fn bystander_problem(attempt: &AttemptRecord) -> String {
    if attempt.outcome.exit_code == 0.0 {
        return String::new();
    }
    let extraction = extract_policy_events(attempt.outcome.stderr.as_str());
    let mut codes: Vec<String> = Vec::new();
    for event in extraction.events {
        if event.event_type.as_str() == "engine-failure" {
            codes.push(event.code.unwrap_or_default());
        }
    }
    if attempt.outcome.exit_code == 2.0 && codes.join(",").as_str() == "index-lock-unproven-owner" {
        return String::new();
    }
    let exit_text: String = javascript_number_to_string(attempt.outcome.exit_code);
    return format!(
        "{} exited {exit_text} with engine failures [{}]",
        attempt.label,
        codes.join(", ")
    );
}

/// What:
/// Run the foreign unproven-lock scenario.
/// Why:
/// A real-Git editor holds `index.lock` while three explicit agents commit beside it.
pub(super) async fn run_foreign_unproven(
    process: &dyn ConcurrentWorkerProcess,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    max_jitter_ms: f64,
) -> Result<Expectations, String> {
    let mut foreign_random: SeededRandom = random.fork("foreign");
    let bytes: Vec<u8> = synthesize_text(&mut foreign_random, FOREIGN_FILE_BYTES)
        .map_err(|error| return error.to_string())?;
    write_worktree(
        repository,
        ledger,
        FOREIGN_FILE_NAME,
        Some(bytes.as_slice()),
    )
    .await?;
    let foreign_paths: Vec<String> = vec![String::from(FOREIGN_FILE_NAME)];
    let foreign = start_foreign_commit(process, repository, "foreign", &foreign_paths, false).await?;
    let token: String = String::from(foreign.token());
    let marker = marker_path(&repository.marker_dir, token.as_str(), "editor");
    let editor = {
        let settled = || return foreign.running().is_settled();
        let is_settled: &dyn Fn() -> bool = &settled;
        wait_for_marker(
            marker.as_path(),
            Duration::from_millis(BARRIER_TIMEOUT_MILLISECONDS),
            Some(is_settled),
        )
        .await?
    };
    let plans = disjoint_plans(FOREIGN_BYSTANDERS);
    rewrite_paths(repository, ledger, random, plans.as_slice())
        .await
        .map_err(|error| return error.to_string())?;
    let bystanders = start_workers(
        process,
        repository,
        random,
        plans.as_slice(),
        max_jitter_ms,
    )
    .await
    .map_err(|error| return error.to_string())?;
    tokio::time::sleep(Duration::from_millis(FOREIGN_HOLD_MILLISECONDS)).await;
    release_at(repository.marker_dir.as_path(), token.as_str(), "editor").await?;
    let mut all_attempts = bystanders;
    all_attempts.push(foreign);
    let finished = finish_all(all_attempts.as_slice(), ledger)
        .await
        .map_err(|error| return error.to_string())?;
    let mut problems: Vec<String> = Vec::new();
    for attempt in finished.iter().take(finished.len().saturating_sub(1)) {
        let problem: String = bystander_problem(attempt);
        if !problem.is_empty() {
            problems.push(problem);
        }
    }
    let foreign_record = finished.last();
    let foreign_holds: bool = match foreign_record {
        Some(record) => record.outcome.exit_code == 0.0,
        None => false,
    };
    let foreign_detail: String = match foreign_record {
        Some(record) => format!(
            "foreign exited {}",
            javascript_number_to_string(record.outcome.exit_code)
        ),
        None => String::from("foreign exited undefined"),
    };
    let mut expectations: Expectations = Vec::new();
    expectations.push(ExpectationObservation {
        name: String::from("foreign-holder-started"),
        holds: editor == MarkerWait::Marker,
        detail: format!("editor wait ended with {}", editor.as_str()),
    });
    expectations.push(ExpectationObservation {
        name: String::from("foreign-commit-succeeds"),
        holds: foreign_holds,
        detail: foreign_detail,
    });
    expectations.push(ExpectationObservation {
        name: String::from("bystanders-land-or-report-unproven-owner"),
        holds: problems.is_empty(),
        detail: problems.join("; "),
    });
    return Ok(expectations);
}
