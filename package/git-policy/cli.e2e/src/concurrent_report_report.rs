//! What:
//!  Plain-text formatting of scenario results,
//!  summaries and pass verdicts.
//! Why:
//!  The concurrent consumer prints these lines and the captured report cases pin every branch of their layout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { formatResult, summarize, runPassed } from './report-fixture.ts';
//! ```

/// Import the scenario result and status records this formatter prints.
/// What:
///     `ScenarioResult` and `ScenarioStatus` carry the fields and verdict.
/// Why:
///     Formatting and pass checking read the same model as the report fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioResult } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_report_model::{
    ScenarioResult,
    ScenarioStatus,
};

/// Import JavaScript-compatible number spelling and UTF-16 prefix slicing.
/// What:
///     `js_number_text` prints numbers as TypeScript `String(number)` does,
///     and `utf16_prefix` mirrors `slice(0, 12)`.
/// Why:
///     The report prints durations,
/// exit codes and workload prefixes that must match the TypeScript formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(number); workload.slice(0, 12)
/// ```
use git_policy_cli::reviewing_landed_commits_against_standards::text_rules_of_the_review_log::{
    js_number_text,
    utf16_prefix,
};

/// What:
///  Status label width so report columns align.
/// Why:
///  TypeScript pads status words to five characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_WIDTH = 5;
/// ```
const STATUS_WIDTH: usize = 5;

/// What:
///  Workload digest prefix length in the report.
/// Why:
///  TypeScript slices the workload digest to twelve UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKLOAD_PREFIX = 12;
/// ```
const WORKLOAD_PREFIX: usize = 12;

/// What:
///  Detail lines shown per result.
/// Why:
///  TypeScript keeps an error message and its top frames at eight lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_DETAIL_LINES = 8;
/// ```
const MAX_DETAIL_LINES: usize = 8;

/// What:
///  Formats one scenario result with attempts,
///  notes,
///  violations and detail.
/// Why:
///  The captured report cases check status padding,
///  workload prefixing,
///  notes,
///  violation ordering and detail truncation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatResult(result): readonly string[]
/// ```
pub fn format_result(result: &ScenarioResult) -> Vec<String> {
    // What: Build the attempt exit summary tokens before joining them.
    // Why:  An empty attempt list omits the `exits:` section entirely.
    let mut attempt_parts: Vec<String> = Vec::new();
    for attempt in &result.attempts {
        let outcome: String = if attempt.killed {
            String::from("killed")
        } else {
            js_number_text(attempt.exit_code)
        };
        attempt_parts.push(format!("{}={}", attempt.label, outcome));
    }
    // What: Build the first line with padded status, version, name and duration.
    // Why:  The report header is the only line present for every result.
    let status_upper: String = result.status.as_str().to_uppercase();
    let mut first_line: String = format!(
        "{:<width$} git {} {} ({} ms)",
        status_upper,
        result.git_version,
        result.name,
        js_number_text(result.duration_ms),
        width = STATUS_WIDTH
    );
    if let Some(workload) = &result.workload {
        first_line.push_str(" workload ");
        first_line.push_str(utf16_prefix(workload, WORKLOAD_PREFIX).as_str());
    }
    if !attempt_parts.is_empty() {
        first_line.push_str(" exits: ");
        first_line.push_str(attempt_parts.join(" ").as_str());
    }
    // What: Start the line list with the result header.
    // Why:  Notes, violations and detail follow it in that order.
    let mut lines: Vec<String> = vec![first_line];
    for attempt in &result.attempts {
        if let Some(note) = &attempt.note {
            lines.push(format!("      {}: {}", attempt.label, note));
        }
    }
    for violation in &result.violations {
        lines.push(format!(
            "      {} [{}]: {}",
            violation.invariant, violation.subject, violation.detail
        ));
    }
    if let Some(detail) = &result.detail {
        let detail_lines: Vec<&str> = detail.split('\n').take(MAX_DETAIL_LINES).collect();
        for line in detail_lines {
            lines.push(format!("      {line}"));
        }
    }
    return lines;
}

/// What:
///  Order summary count entries by their group and status key.
/// Why:
///  The summary prints keys in sorted order after counting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ([left]: readonly [string, number], [right]: readonly [string, number]) => left.localeCompare(right)
/// ```
fn summary_key_order(
    left: &(String, usize),
    right: &(String, usize),
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
///  Summarizes result counts per group and status.
/// Why:
///  The summary prints one sorted line per key preceded by the total run count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// summarize(results): readonly string[]
/// ```
pub fn summarize(results: &[ScenarioResult]) -> Vec<String> {
    // What: Count results by the `group status` key in encounter order.
    // Why:  Keys are sorted after counting, as the TypeScript Map sort does.
    let mut counts: Vec<(String, usize)> = Vec::new();
    for result in results {
        let key: String = format!("{} {}", result.group.as_str(), result.status.as_str());
        let mut found: bool = false;
        for entry in &mut counts {
            if entry.0.as_str() == key.as_str() {
                entry.1 += 1;
                found = true;
                break;
            }
        }
        if !found {
            counts.push((key, 1));
        }
    }
    counts.sort_by(summary_key_order);
    let mut lines: Vec<String> = vec![format!("summary: {} scenario runs", results.len())];
    for (key, value) in counts {
        lines.push(format!("  {key}: {value}"));
    }
    return lines;
}

/// What:
///  Reports whether every result passed or skipped.
/// Why:
///  The consumer exits nonzero when any result failed or errored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runPassed(results): boolean
/// ```
pub fn run_passed(results: &[ScenarioResult]) -> bool {
    for result in results {
        let accepted: bool =
            result.status == ScenarioStatus::Pass || result.status == ScenarioStatus::Skip;
        if !accepted {
            return false;
        }
    }
    return true;
}

/// What:
///  Unit controls for the report formatter and captured report cases.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_report_report_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_report_report_tests.rs"]
mod tests;
