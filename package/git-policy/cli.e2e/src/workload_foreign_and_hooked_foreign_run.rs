//! What:
//! Foreign unproven index-lock workload.
//! Why:
//! Runs a real-Git editor hold while three explicit agents commit and judges their outcomes.

use super::{
    FOREIGN_BYSTANDERS,
    FOREIGN_FILE_BYTES,
    FOREIGN_FILE_NAME,
    FOREIGN_HOLD_MILLISECONDS,
};
use crate::commit_helper_marker_barrier::marker_path;
use crate::commit_invariants_observation::ExpectationObservation;
use crate::concurrent_catalog_scenario_types::Expectations;
use crate::concurrent_leftovers_barrier::{
    BARRIER_TIMEOUT_MILLISECONDS,
    release_at,
};
use crate::concurrent_process_markers::{
    MarkerWait,
    wait_for_marker,
};
use crate::concurrent_report_jsonl_events::extract_policy_events;
use crate::concurrent_report_ledger::WorkloadLedger;
use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::concurrent_repository_model::ScenarioRepository;
use crate::concurrent_worker_foreign_commit::start_foreign_commit;
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
use crate::concurrent_worker_worktree::write_worktree;
use crate::scenario_worker_plans_workers::{
    disjoint_plans,
    finish_all,
    rewrite_paths,
    start_workers,
};
use crate::seeded_random::SeededRandom;
use crate::seeded_random_number_text::javascript_number_to_string;
use crate::trace_replay_content::synthesize_text;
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
