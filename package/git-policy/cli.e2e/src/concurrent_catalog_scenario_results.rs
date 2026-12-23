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

/// What:
///  `AttemptObservation` is one observed attempt:
///  its label,
///  exit code,
///  killed flag,
///  landings,
///  event issues,
///  optional landed event id and its two boolean flags.
///  Its sibling `AttemptRecord` in another module is the ledger's own record of a finished attempt.
/// Why:
///  `summarize_attempts` below walks the observed attempts and turns each into one report summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::AttemptObservation;
/// What:
///  `ConcurrentCatalogClock` is the trait answering the current reading of a monotonic clock in milliseconds.
///  Its sibling `ElapsedMillisecondsClock` in the same module is the monotonic implementation.
/// Why:
///  `elapsed_milliseconds` and `error_result` below read the clock through this trait,
///  so a test can pass a clock that answers fixed readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentCatalogClock } from './concurrent-catalog-scenario-runtime.ts';
/// ```
use crate::concurrent_catalog_scenario_runtime::ConcurrentCatalogClock;
/// What:
///  `ScenarioDefinition` is one catalog entry's metadata,
///  and `NOTE_LENGTH` is the `400` bound of a failure note in UTF-16 code units.
///  Its sibling `ScenarioContext` in the same module is what a workload receives instead.
/// Why:
///  `error_result` below copies the name and group out of the definition,
///  and `summarize_attempts` below cuts each note to this length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOTE_LENGTH, type ScenarioDefinition } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    NOTE_LENGTH,
    ScenarioDefinition,
};
/// What:
///  `WorkloadLedger` is the mutable per-scenario ledger a workload records its attempts in,
///  and `workload_digest` is the digest of one attempt list.
///  Its sibling `AttemptRecord` in another module is one attempt inside that ledger.
/// Why:
///  `error_result` below snapshots the ledger for the attempt list and computes its digest for the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type WorkloadLedger, workloadDigest } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    workload_digest,
};
/// What:
///  `AttemptRecord` is the ledger's record of one finished attempt:
///  its label,
///  its outcome with both streams and the exit code,
///  and whether it was killed.
///  Its sibling `AttemptObservation` above is the observed shape the report reads.
/// Why:
///  `summarize_attempts` below looks up the matching record by label to read its standard error for the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// What:
///  `ScenarioResult` is one scenario's row in the report:
///  name,
///  group,
///  Git version,
///  status,
///  violations,
///  duration,
///  detail,
///  workload digest and attempt summaries.
///  `ScenarioStatus` is that row's word,
///  such as `Error`,
///  and `AttemptSummary` is one attempt's label,
///  exit code,
///  killed flag and optional note.
///  Their siblings in the same module are the suite-level outcome record and the report writer.
/// Why:
///  the two builders below answer these report types,
///  which the suite prints and returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptSummary, ScenarioResult, ScenarioStatus } from './concurrent-report-model.ts';
/// ```
use crate::concurrent_report_model::{
    AttemptSummary,
    ScenarioResult,
    ScenarioStatus,
};
/// What:
///  `trim_javascript_whitespace` removes from both ends of a string the whitespace
///  JavaScript's `String.prototype.trim` removes,
///  and it is visible across this crate only.
///  Its sibling `trim_javascript` in the wrapper library trims the same characters.
/// Why:
///  `summarize_attempts` below trims a failed attempt's standard error before it builds the one-line note,
///  as the TypeScript report did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimJavascriptWhitespace } from './seeded-random-number-text.ts';
/// ```
use crate::seeded_random_number_text::trim_javascript_whitespace;
/// What:
///  `utf16_prefix` cuts a text to the first given number of UTF-16 code units and
///  keeps whole scalar values at that boundary.
///  Its sibling in the wrapper library is `utf16_length`,
///  which measures a whole text's width instead of cutting it.
/// Why:
///  `summarize_attempts` below cuts each note to `NOTE_LENGTH` code units so a long
///  standard error cannot dominate the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(0, NOTE_LENGTH)
/// ```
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
