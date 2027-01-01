//! What:
//!  Outcomes,
//!  predicates and amend verdicts of one concurrent scenario attempt.
//! Why:
//!  The runner,
//!  the positive controls and the scenario expectations accept landing,
//!  reported replay conflicts,
//!  already committed bytes,
//!  bounded retries and pruned content by these pure rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { isBranchKeptChanging, isPrunedBeforeLanding, amendLandingVerdict } from './scenario-outcome-fixture.ts';
//! import { allSucceeded, isReportedConflict, isAlreadyCommitted, landedOrConflicted } from './scenario-expectation-fixture.ts';
//! ```

/// Import the order in which JavaScript sorts strings.
use monochromatic_javascript_text::javascript_order;

/// Import the expectation record the helpers return.
/// What:
///     `ExpectationObservation` holds one named expectation's holds flag and detail.
/// Why:
///     `allSucceeded` and `landedOrConflicted` return the runner's expectation shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExpectationObservation } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the ledger attempt and process records these predicates read.
/// What:
///     `AttemptRecord` carries selected paths and the settled outcome.
/// Why:
///     Pure decisions read the same typed records the ledger records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import JavaScript-compatible trimming and number spelling.
/// What:
///     `trim_javascript_whitespace` matches `String.prototype.trim`,
///     and `javascript_number_to_string` spells exit codes as `String(number)` does.
/// Why:
///     Failure details and output line tails must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); String(exitCode);
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import serialization for the captured amend landing facts and verdict.
/// What:
///     `Deserialize` reads fixture facts and `Serialize` keeps the verdict shape.
/// Why:
///     The captured verdict cases compare every field by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  The bounded-retry sentence an attempt's stderr carries when the branch kept moving.
/// Why:
///  A scenario accepts that non-zero outcome as one the accepted design allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ' times while this commit was being prepared, so it was not made.'
/// ```
const BRANCH_KEPT_CHANGING_MESSAGE: &str =
    " times while this commit was being prepared, so it was not made.";

/// What:
///  The sentence an attempt's stderr carries when its prepared content was pruned.
/// Why:
///  A scenario accepts that non-zero outcome as one the accepted design allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'were removed from the repository while the commit was being made, so it was not made.'
/// ```
const PRUNED_BEFORE_LANDING_MESSAGE: &str =
    "were removed from the repository while the commit was being made, so it was not made.";

/// What:
///  The core finding code for a commit whose change overlaps what already landed.
/// Why:
///  A replay conflict names one of the attempt's selected paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '"code":"concurrent-commit/replay-conflict"'
/// ```
const REPLAY_CONFLICT_CODE: &str = "\"code\":\"concurrent-commit/replay-conflict\"";

/// What:
///  The core finding code for bytes an earlier commit already put on the branch.
/// Why:
///  Already-committed is the native "nothing to commit" outcome for a raced path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '"code":"concurrent-commit/already-committed"'
/// ```
const ALREADY_COMMITTED_CODE: &str = "\"code\":\"concurrent-commit/already-committed\"";

/// What:
///  The expectation name every commit-sequence check uses.
/// Why:
///  Workloads and tests compare this exact name in reports and observations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'all-commits-succeed'
/// ```
pub const ALL_COMMITS_SUCCEED_NAME: &str = "all-commits-succeed";

/// What:
///  Whether an attempt ended because the branch kept moving during bounded retries.
/// Why:
///  The accepted design lets a commit report this plain exit-1 sentence instead of landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isBranchKeptChanging(attempt)
/// ```
pub fn is_branch_kept_changing(attempt: &AttemptRecord) -> bool {
    return attempt.outcome.exit_code == 1.0
        && attempt
            .outcome
            .stderr
            .contains(BRANCH_KEPT_CHANGING_MESSAGE);
}

/// What:
///  Whether an attempt ended because its prepared content was pruned before landing.
/// Why:
///  The accepted design lets the wrapper report the prune instead of landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isPrunedBeforeLanding(attempt)
/// ```
pub fn is_pruned_before_landing(attempt: &AttemptRecord) -> bool {
    return attempt.outcome.exit_code == 1.0
        && attempt
            .outcome
            .stderr
            .contains(PRUNED_BEFORE_LANDING_MESSAGE);
}

/// What:
///  Whether an attempt reported the replay conflict finding naming one of its paths.
/// Why:
///  Overlapping prepared changes are an accepted design outcome when the finding names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isReportedConflict(attempt)
/// ```
pub fn is_reported_conflict(attempt: &AttemptRecord) -> bool {
    if attempt.outcome.exit_code != 1.0 {
        return false;
    }
    if !attempt.outcome.stderr.contains(REPLAY_CONFLICT_CODE) {
        return false;
    }
    for selected_path in &attempt.selected_paths {
        if attempt.outcome.stderr.contains(selected_path.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether an attempt found its bytes already present from an earlier commit.
/// Why:
///  Already-committed is an accepted design outcome for a raced path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAlreadyCommitted(attempt)
/// ```
pub fn is_already_committed(attempt: &AttemptRecord) -> bool {
    return attempt.outcome.exit_code == 1.0
        && attempt.outcome.stderr.contains(ALREADY_COMMITTED_CODE);
}

/// What:
///  The last two newline-separated lines joined with a pipe.
/// Why:
///  Failure details show the tail of stdout and stderr exactly as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim().split('\n').slice(-2).join(' | ')
/// ```
fn tail_two_lines(text: &str) -> String {
    let trimmed: &str = trim_javascript_whitespace(text);
    let lines: Vec<&str> = trimmed.split('\n').collect();
    let start: usize = lines.len().saturating_sub(2);
    return lines[start..].join(" | ");
}

/// What:
///  Expectation that every listed attempt exited zero.
/// Why:
///  Sequential and landed-or-conflicted workloads share one failure detail format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allSucceeded({ name, attempts })
/// ```
pub fn all_succeeded(
    name: &str,
    attempts: &[AttemptRecord],
) -> ExpectationObservation {
    let mut failed_parts: Vec<String> = Vec::new();
    for attempt in attempts {
        if attempt.outcome.exit_code != 0.0 {
            let exit_text: String = javascript_number_to_string(attempt.outcome.exit_code);
            let standard_error: String = tail_two_lines(attempt.outcome.stderr.as_str());
            let standard_output: String = tail_two_lines(attempt.outcome.stdout.as_str());
            failed_parts.push(format!(
                "{} exited {exit_text}: {standard_error}; stdout: {standard_output}",
                attempt.label
            ));
        }
    }
    return ExpectationObservation {
        name: name.to_owned(),
        holds: failed_parts.is_empty(),
        detail: failed_parts.join("; "),
    };
}

/// What:
///  Whether one attempt ended as an outcome the accepted design lets land or report.
/// Why:
///  Landed-or-conflicted filters these accepted outcomes before checking exit codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [isReportedConflict, isAlreadyCommitted, isBranchKeptChanging].some(fn => fn(attempt))
/// ```
fn is_accepted_non_landing(attempt: &AttemptRecord) -> bool {
    return is_reported_conflict(attempt)
        || is_already_committed(attempt)
        || is_branch_kept_changing(attempt);
}

/// What:
///  Expectation that every attempt landed or ended in an accepted outcome.
/// Why:
///  Concurrent scenarios accept conflicts,
///  already-committed bytes and bounded retries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedOrConflicted({ name, attempts })
/// ```
pub fn landed_or_conflicted(
    name: &str,
    attempts: &[AttemptRecord],
) -> ExpectationObservation {
    let mut remaining: Vec<AttemptRecord> = Vec::new();
    for attempt in attempts {
        if !is_accepted_non_landing(attempt) {
            remaining.push(attempt.clone());
        }
    }
    return all_succeeded(name, remaining.as_slice());
}

/// What:
///  Landed bytes match state for one selected path.
/// Why:
///  The amend verdict reports paths whose bytes differ or were never observed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; matchesCaptured: boolean }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SelectedPathBytes {
    /// Selected repository path.
    pub path: String,
    /// Whether the landed bytes match the bytes the amend captured.
    pub matches_captured: bool,
}

/// What:
///  Facts an amend landing is judged on.
/// Why:
///  The verdict is pure over observed parents,
///  changed paths and landed path bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AmendLandingFacts = { ... };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AmendLandingFacts {
    /// Commit the scenario asked the amend to replace.
    pub requested_base: String,
    /// Base commit the amend recorded at invocation as `HEAD`.
    pub observed_base: String,
    /// Parents of the requested base,
    /// empty for a root commit.
    pub requested_base_parents: Vec<String>,
    /// Parents of the landed commit carrying the amend token.
    pub observed_parents: Vec<String>,
    /// Paths the amend selected.
    pub selected_paths: Vec<String>,
    /// Paths the landed commit changes against its observed parent.
    pub changed_against_parent: Vec<String>,
    /// Paths the landed commit changes against the requested base.
    pub changed_against_requested_base: Vec<String>,
    /// Whether the requested base is an ancestor of the observed parent.
    pub requested_base_is_ancestor_of_parent: bool,
    /// Landed bytes of each selected path,
    /// with match status.
    pub selected_path_bytes: Vec<SelectedPathBytes>,
}

/// What:
///  Verdict on one observed amend landing.
/// Why:
///  The scenario expectation reports the holds flag and joined failure detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AmendLandingVerdict = { holds: boolean; detail: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AmendLandingVerdict {
    /// Whether the landing satisfies the specification.
    pub holds: bool,
    /// What failed,
    /// empty when the landing holds.
    pub detail: String,
}

/// What:
///  Sort strings in JavaScript UTF-16 code-unit order.
/// Why:
///  `Array.prototype.toSorted` compares UTF-16 code units,
///  which differs from Rust byte order for supplementary characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.toSorted()
/// ```
fn sort_javascript_strings(values: &mut [String]) {
    values.sort_by(|left, right| {
        return javascript_order(left.as_str(), right.as_str());
    });
}

/// What:
///  Distinct paths sorted in JavaScript order.
/// Why:
///  Path lists compare without regard to order or duplicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...new Set(paths)].toSorted()
/// ```
fn distinct_sorted_paths(paths: &[String]) -> Vec<String> {
    let mut distinct: Vec<String> = Vec::new();
    for path in paths {
        if !distinct.contains(path) {
            distinct.push(path.clone());
        }
    }
    sort_javascript_strings(distinct.as_mut_slice());
    return distinct;
}

/// What:
///  Whether two path lists name the same distinct paths in any order.
/// Why:
///  An amend changes exactly its selected paths,
///  regardless of report order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// samePaths({ left, right })
/// ```
fn same_paths(
    left: &[String],
    right: &[String],
) -> bool {
    return distinct_sorted_paths(left) == distinct_sorted_paths(right);
}

/// What:
///  Join paths as the TypeScript failure detail prints them.
/// Why:
///  Empty lists use the caller's fallback word while non-empty lists keep duplicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// paths.join(', ') || fallback
/// ```
fn joined_or_fallback(
    paths: &[String],
    separator: &str,
    fallback: &str,
) -> String {
    let joined: String = paths.join(separator);
    if joined.is_empty() {
        return fallback.to_owned();
    }
    return joined;
}

/// What:
///  Decide whether an observed amend landing holds and explain every problem.
/// Why:
///  An amend replaces its base in place or lands on a moved branch,
///  changing only selected paths and keeping captured bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// amendLandingVerdict(facts)
/// ```
pub fn amend_landing_verdict(facts: &AmendLandingFacts) -> AmendLandingVerdict {
    let mut problems: Vec<String> = Vec::new();
    let replaced: bool = facts.observed_parents.len() == facts.requested_base_parents.len()
        && facts
            .requested_base_parents
            .iter()
            .enumerate()
            .all(|(index, parent)| return facts.observed_parents[index] == *parent);
    if facts.observed_base != facts.requested_base {
        problems.push(format!(
            "amend named base {} at invocation, expected requested base {}",
            facts.observed_base, facts.requested_base
        ));
    }
    let observed_parent: Option<&String> = facts.observed_parents.first();
    let moved: bool = facts.observed_parents.len() == 1
        && facts.requested_base_is_ancestor_of_parent
        && observed_parent.is_some_and(|parent| return *parent != facts.requested_base);
    if !replaced && !moved {
        problems.push(format!(
            "amend landed on parent {}, expected {} or a commit after requested base {}",
            joined_or_fallback(facts.observed_parents.as_slice(), " ", "none"),
            joined_or_fallback(facts.requested_base_parents.as_slice(), " ", "none"),
            facts.requested_base
        ));
    }
    let moved_landing: bool = moved && !replaced;
    let changed: &[String] = if moved_landing {
        facts.changed_against_parent.as_slice()
    } else {
        facts.changed_against_requested_base.as_slice()
    };
    if !same_paths(changed, facts.selected_paths.as_slice()) {
        problems.push(format!(
            "amend changed {} against {}, selected only {}",
            joined_or_fallback(changed, ", ", "no paths"),
            if moved_landing {
                "its parent"
            } else {
                "the requested base"
            },
            joined_or_fallback(facts.selected_paths.as_slice(), ", ", "no paths")
        ));
    }
    let mut wrong_bytes: Vec<String> = Vec::new();
    for entry in &facts.selected_path_bytes {
        let selected: bool = facts.selected_paths.contains(&entry.path);
        if !entry.matches_captured || !selected {
            wrong_bytes.push(entry.path.clone());
        }
    }
    let mut unobserved: Vec<String> = Vec::new();
    for path in &facts.selected_paths {
        let observed: bool = facts
            .selected_path_bytes
            .iter()
            .any(|entry| return entry.path == *path);
        if !observed {
            unobserved.push(path.clone());
        }
    }
    let mut wrong: Vec<String> = Vec::new();
    for path in wrong_bytes.into_iter().chain(unobserved) {
        if !wrong.contains(&path) {
            wrong.push(path);
        }
    }
    for path in wrong {
        problems.push(format!(
            "amend holds bytes other than its captured bytes for {path}"
        ));
    }
    if problems.is_empty() {
        return AmendLandingVerdict {
            holds: true,
            detail: String::new(),
        };
    }
    return AmendLandingVerdict {
        holds: false,
        detail: problems.join("; "),
    };
}

/// What:
///  Unit controls for outcome predicates,
///  expectations and amend verdicts.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_scenario_outcome_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_scenario_outcome_tests.rs"]
mod tests;
