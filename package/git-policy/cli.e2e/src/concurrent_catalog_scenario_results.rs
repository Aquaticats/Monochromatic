//! What:
//!  Scenario result builders shared by lifecycle success and failure paths.
//! Why:
//!  Duration rounding,
//!  error result fields and failed attempt notes follow the TypeScript report model.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function errorResult(...); function summarizeAttempts(...);
//! ```

use crate::commit_invariants_observation::AttemptObservation;
use crate::concurrent_catalog_scenario_runtime::ConcurrentCatalogClock;
use crate::concurrent_catalog_scenario_types::{
    NOTE_LENGTH,
    ScenarioDefinition,
};
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    workload_digest,
};
use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::concurrent_report_model::{
    AttemptSummary,
    ScenarioResult,
    ScenarioStatus,
};
use crate::seeded_random_number_text::trim_javascript_whitespace;
use git_policy_cli::reviewing_landed_commits_against_standards::text_rules_of_the_review_log::utf16_prefix;

/// What:
///  Compute one result duration in whole milliseconds.
/// Why:
///  TypeScript rounds `performance.now() - startedAt` with `Math.round`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.round(performance.now() - startedAt)
/// ```
pub fn elapsed_milliseconds(
    clock: &dyn ConcurrentCatalogClock,
    started_at: f64,
) -> f64 {
    return (clock.now_milliseconds() - started_at).round();
}

/// What:
///  Build the failed run result from the ledger snapshot and a detail sentence.
/// Why:
///  Every error path reports the same base fields,
///  workload digest and attempt exits without notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...base, status: 'error', violations: [], durationMs, detail, workload, attempts }
/// ```
pub fn error_result(
    definition: &ScenarioDefinition,
    git_version: &str,
    ledger: &WorkloadLedger,
    detail: String,
    clock: &dyn ConcurrentCatalogClock,
    started_at: f64,
) -> ScenarioResult {
    let snapshot = ledger.snapshot();
    let mut attempts: Vec<AttemptSummary> = Vec::new();
    for attempt in &snapshot.attempts {
        attempts.push(AttemptSummary {
            label: attempt.label.clone(),
            exit_code: attempt.outcome.exit_code,
            killed: attempt.killed,
            note: None,
        });
    }
    return ScenarioResult {
        name: definition.name.clone(),
        group: definition.group,
        git_version: git_version.to_owned(),
        status: ScenarioStatus::Error,
        violations: Vec::new(),
        duration_ms: elapsed_milliseconds(clock, started_at),
        detail: Some(detail),
        workload: Some(workload_digest(snapshot.attempts.as_slice())),
        attempts,
    };
}

/// What:
///  Build attempt summaries with bounded notes for failed observation attempts.
/// Why:
///  The report shows the first recorded diagnostic for each non-zero,
///  non-killed attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observation.attempts.map(attempt => ({ label, exitCode, killed, note? }))
/// ```
pub fn summarize_attempts(
    observations: &[AttemptObservation],
    recorded: &[AttemptRecord],
) -> Vec<AttemptSummary> {
    let mut summaries: Vec<AttemptSummary> = Vec::new();
    for attempt in observations {
        let mut note: Option<String> = None;
        if attempt.exit_code != 0 && !attempt.killed {
            let matching = recorded
                .iter()
                .find(|entry| return entry.label == attempt.label);
            if let Some(record) = matching {
                let trimmed: &str =
                    trim_javascript_whitespace(record.outcome.stderr.as_str());
                let flattened: String = trimmed.replace('\n', " | ");
                note = Some(utf16_prefix(flattened.as_str(), NOTE_LENGTH));
            }
        }
        summaries.push(AttemptSummary {
            label: attempt.label.clone(),
            exit_code: f64::from(attempt.exit_code),
            killed: attempt.killed,
            note,
        });
    }
    return summaries;
}
