//! What:
//!  Expectations of the shared-file scenario pair.
//! Why:
//!  Far-apart independent hunks must merge without losing either edit,
//!  while overlapping independent hunks leave the first edit in place and the second reports a replay conflict.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sharedNonOverlappingExpectations, sharedOverlapExpectations, preparedContentExpectation
//! ```

/// Import the sorted map type used for intended text by agent label.
/// What:
///     `BTreeMap` is a deterministic keyed map and a sibling of `HashMap` and `Vec`.
/// Why:
///     The helper lookup by agent label needs one keyed record with stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IntendedByLabel = ReadonlyMap<string, string>;
/// ```
use std::collections::BTreeMap;

/// Import the expectation record returned to the scenario runner.
/// What:
///     `ExpectationObservation` holds one named holds flag and its failure detail.
/// Why:
///     Every helper in this module returns the same record shape the observation checker reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the outcome predicates and shared success-expectation name.
/// What:
///     `all_succeeded` builds the every-attempt-exited-zero expectation,
///     and `is_reported_conflict` recognizes the replay-conflict finding.
/// Why:
///     The non-overlapping pair asserts all commits land,
///     and the overlapping pair accepts only a reported replay conflict on the failed attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded, isReportedConflict } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
    is_reported_conflict,
};
/// Import the expectation list type used by scenario workloads.
/// What:
///     `Expectations` is the scenario runner's alias for a list of expectation records.
/// Why:
///     The shared-file helpers return this list directly to the scenario definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the attempt record read by the expectation helpers.
/// What:
///     `AttemptRecord` carries the label,
///     selected paths and settled process outcome.
/// Why:
///     Captured content,
///     exit codes and stderr are all read from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the shared hunk content record and fixed names.
/// What:
///     `SharedHunkContent` holds the intended prepared texts,
///     and the constants name the path and both agent labels.
/// Why:
///     The expectations compare captured attempts and the tip against these prepared texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_AGENT_LABEL, SECOND_AGENT_LABEL, SHARED_PATH, type SharedHunkContent } from './shared-file-hunk-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    FIRST_AGENT_LABEL,
    SECOND_AGENT_LABEL,
    SHARED_PATH,
    SharedHunkContent,
};
/// Import JavaScript number spelling for exit code failure details.
/// What:
///     `javascript_number_to_string` formats a number as ECMAScript `String(value)` does.
/// Why:
///     Failure details print `${String(attempt.outcome.exitCode)}` exactly as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(attempt.outcome.exitCode);
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  Expectation name for captured attempt content matching each agent's preparation.
/// Why:
///  Scenario reports and observation checks name this expectation exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'prepared-content-matches-intended'
/// ```
const PREPARED_CONTENT_MATCHES_NAME: &str = "prepared-content-matches-intended";

/// What:
///  The preparation barrier expectations this module composes into scenario expectations.
/// Why:
///  The barrier module is owned by another group,
///  so this trait is the typed integration point for its two expectation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // preparedAttemptsExpectation(arrivals) and capturedTextExpectation({ name, path, attempts, intendedByLabel })
/// ```
pub trait SharedFilePreparationChecks {
    /// What:
    ///  The arrival entry type recorded by the preparation barrier.
    /// Why:
    ///  `SharedHunkRun` carries the caller's concrete arrival records without this module duplicating their type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Arrival = PreparedArrivalEntry;
    /// ```
    type Arrival;

    /// What:
    ///  Build the expectation that both agents reached the preparation marker.
    /// Why:
    ///  The shared-file expectations begin with this barrier check in agent order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedAttemptsExpectation(arrivals);
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[Self::Arrival],
    ) -> ExpectationObservation;

    /// What:
    ///  Build the expectation that each attempt captured its intended text for one path.
    /// Why:
    ///  `preparedContentExpectation` delegates the per-attempt byte comparison to this barrier helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextExpectation({ name, path, attempts, intendedByLabel });
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &BTreeMap<String, String>,
    ) -> ExpectationObservation;
}

/// What:
///  Outcomes of one shared-file pair run.
/// Why:
///  The expectations read both finished attempts,
///  the preparation arrivals,
///  the tip bytes and the intended content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedHunkRun = Readonly<{
///   attempts: readonly [AttemptRecord, AttemptRecord];
///   arrivals: readonly PreparedArrivalEntry[];
///   tip: string;
///   content: SharedHunkContent;
/// }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SharedHunkRun<Arrival> {
    /// What:
    ///  First agent's finished attempt followed by the second agent's.
    /// Why:
    ///  The overlap expectations read the first and second exits and filter failed attempts in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempts: readonly [AttemptRecord, AttemptRecord];
    /// ```
    pub attempts: [AttemptRecord; 2],
    /// What:
    ///  Preparation marker waits in agent order.
    /// Why:
    ///  The barrier expectation checks these entries for marker arrival.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arrivals: readonly PreparedArrivalEntry[];
    /// ```
    pub arrivals: Vec<Arrival>,
    /// What:
    ///  `shared.txt` text at the branch tip after both agents finished.
    /// Why:
    ///  The tip checks compare these bytes with the combined or first-agent prepared text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tip: string;
    /// ```
    pub tip: String,
    /// What:
    ///  Intended content of both preparations.
    /// Why:
    ///  Captured attempts and tip checks compare against these prepared texts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// content: SharedHunkContent;
    /// ```
    pub content: SharedHunkContent,
}

/// What:
///  Build intended captured text by agent label.
/// Why:
///  `capturedTextExpectation` looks one agent's intended text up by its attempt label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function intendedByAgent(content: SharedHunkContent): ReadonlyMap<string, string> {
///   return new Map([[FIRST_AGENT_LABEL, content.first], [SECOND_AGENT_LABEL, content.second]]);
/// }
/// ```
fn intended_by_agent(content: &SharedHunkContent) -> BTreeMap<String, String> {
    // What: Allocate the keyed intended-text map.
    // Why: The barrier expectation helper reads one intended string per attempt label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intended = new Map();
    // ```
    let mut intended: BTreeMap<String, String> = BTreeMap::new();
    // What: Insert the first agent's prepared text under its label.
    // Why: The first attempt is looked up by `first`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // intended.set(FIRST_AGENT_LABEL, content.first);
    // ```
    intended.insert(String::from(FIRST_AGENT_LABEL), content.first.clone());
    // What: Insert the second agent's prepared text under its label.
    // Why: The second attempt is looked up by `second`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // intended.set(SECOND_AGENT_LABEL, content.second);
    // ```
    intended.insert(String::from(SECOND_AGENT_LABEL), content.second.clone());
    // What: Return the populated map.
    // Why: The barrier helper compares each attempt's captured bytes against its intended text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return intended;
    // ```
    return intended;
}

/// What:
///  Expectation that each attempt captured the bytes its agent independently prepared.
/// Why:
///  A second preparation that already includes the first agent's edit must fail this check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// preparedContentExpectation({ attempts, content }): Expectations[number] {
///   return capturedTextExpectation({ name: 'prepared-content-matches-intended', path: SHARED_PATH, attempts, intendedByLabel: intendedByAgent(content) });
/// }
/// ```
pub fn prepared_content_expectation<C: SharedFilePreparationChecks>(
    checks: &C,
    attempts: &[AttemptRecord],
    content: &SharedHunkContent,
) -> ExpectationObservation {
    // What: Build the intended captured text for each agent label.
    // Why: The barrier helper compares every attempt's captured bytes with its agent's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intendedByLabel = intendedByAgent(content);
    // ```
    let intended_by_label: BTreeMap<String, String> = intended_by_agent(content);
    // What: Delegate the per-attempt byte comparison to the barrier helper.
    // Why: The comparison and failure detail belong to the barrier module's captured-text check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return capturedTextExpectation({ name: 'prepared-content-matches-intended', path: SHARED_PATH, attempts, intendedByLabel });
    // ```
    return checks.captured_text_expectation(
        PREPARED_CONTENT_MATCHES_NAME,
        SHARED_PATH,
        attempts,
        &intended_by_label,
    );
}

/// What:
///  Expectations for far-apart hunks in one shared file.
/// Why:
///  Both agents must reach the marker,
///  capture their own prepared text,
///  land successfully and leave both hunks at the tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedNonOverlappingExpectations(run): Expectations {
///   const { combined: combinedText } = run.content;
///   return [
///     preparedAttemptsExpectation(run.arrivals),
///     preparedContentExpectation({ attempts: run.attempts, content: run.content }),
///     allSucceeded({ name: 'all-commits-succeed', attempts: run.attempts }),
///     { name: 'tip-holds-both-hunks', holds: run.tip === combinedText, detail: `the tip's ${SHARED_PATH} is not the base with both agents' hunks` },
///   ];
/// }
/// ```
pub fn shared_non_overlapping_expectations<C: SharedFilePreparationChecks>(
    checks: &C,
    run: &SharedHunkRun<C::Arrival>,
) -> Expectations {
    // What: Start the expectation list in the reference order.
    // Why: Scenario reports compare expectations by position and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectations = [];
    // ```
    let mut expectations: Expectations = Vec::new();
    // What: Add the barrier arrival expectation first.
    // Why: Both agents must have prepared before either landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedAttemptsExpectation(run.arrivals));
    // ```
    expectations.push(checks.prepared_attempts_expectation(run.arrivals.as_slice()));
    // What: Add the captured-content expectation second.
    // Why: Each attempt's captured bytes must equal its independent preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedContentExpectation({ attempts: run.attempts, content: run.content }));
    // ```
    expectations.push(prepared_content_expectation(
        checks,
        run.attempts.as_slice(),
        &run.content,
    ));
    // What: Add the every-commit-succeeded expectation third.
    // Why: Both far-apart independent hunks must land.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(allSucceeded({ name: 'all-commits-succeed', attempts: run.attempts }));
    // ```
    expectations.push(all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        run.attempts.as_slice(),
    ));
    // What: Compare the branch tip text with the combined prepared text.
    // Why: Both independently prepared hunks must survive the replay onto the branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = run.tip === run.content.combined;
    // ```
    let tip_holds_both: bool = run.tip == run.content.combined;
    // What: Build the failure detail sentence for a tip that lost a hunk.
    // Why: The record carries the same detail whether it holds or fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const detail = `the tip's ${SHARED_PATH} is not the base with both agents' hunks`;
    // ```
    let tip_detail: String =
        format!("the tip's {SHARED_PATH} is not the base with both agents' hunks");
    // What: Add the tip content expectation fourth.
    // Why: It closes the non-overlapping scenario's checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'tip-holds-both-hunks', holds, detail });
    // ```
    expectations.push(ExpectationObservation {
        name: String::from("tip-holds-both-hunks"),
        holds: tip_holds_both,
        detail: tip_detail,
    });
    // What: Return the expectation list.
    // Why: The scenario runner attaches these records to its observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expectations;
    // ```
    return expectations;
}

/// What:
///  Return the last non-trimmed line of a failure's stderr text.
/// Why:
///  The overlap failure detail names the last trimmed stderr line after JavaScript `trim()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stderr.trim().split('\n').at(-1) ?? ''
/// ```
fn last_trimmed_line(text: &str) -> String {
    // What: Trim the text by JavaScript whitespace rules before splitting.
    // Why: `String.prototype.trim()` removes leading and trailing whitespace before the last line is taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(text);
    // What: Take the last newline-separated line, or the empty string.
    // Why: Split always yields at least one piece, and the reference's `at(-1) ?? ''` keeps it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = trimmed.split('\n').at(-1) ?? '';
    // ```
    let last: &str = trimmed.split('\n').next_back().unwrap_or("");
    // What: Return an owned copy of the last line.
    // Why: The detail string outlives the borrowed input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return last;
    // ```
    return last.to_owned();
}

/// What:
///  Describe a failed attempt that lacked a replay-conflict finding naming its path.
/// Why:
///  The overlap failure detail shows the attempt label,
///  exit code and last stderr line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describedConflictFailure(attempt: AttemptRecord): string {
///   return `${attempt.label} exited ${String(attempt.outcome.exitCode)} without a replay-conflict finding naming its path: ${attempt.outcome.stderr.trim().split('\n').at(-1) ?? ''}`;
/// }
/// ```
fn described_conflict_failure(attempt: &AttemptRecord) -> String {
    // What: Spell the attempt's exit code as JavaScript `String` does.
    // Why: Exit codes in failure details keep the reference's number spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exitText = String(attempt.outcome.exitCode);
    // ```
    let exit_text: String = javascript_number_to_string(attempt.outcome.exit_code);
    // What: Read the last trimmed stderr line.
    // Why: The detail quotes where the wrapper's failure ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLine = attempt.outcome.stderr.trim().split('\n').at(-1) ?? '';
    // ```
    let last_line: String = last_trimmed_line(attempt.outcome.stderr.as_str());
    // What: Format the diagnostic line.
    // Why: It names the attempt's exit and what its stderr last said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${attempt.label} exited ${exitText} without a replay-conflict finding naming its path: ${lastLine}`;
    // ```
    return format!(
        "{} exited {exit_text} without a replay-conflict finding naming its path: {last_line}",
        attempt.label
    );
}

/// What:
///  Expectations for overlapping independent hunks in one shared file.
/// Why:
///  The first agent must land and hold the tip,
///  while the second must fail with the replay-conflict finding naming its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sharedOverlapExpectations(run): Expectations { ... }
/// ```
pub fn shared_overlap_expectations<C: SharedFilePreparationChecks>(
    checks: &C,
    run: &SharedHunkRun<C::Arrival>,
) -> Expectations {
    // What: Read the first and second attempt exit codes.
    // Why: The first must land and the second must not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstExit = run.attempts[0].outcome.exitCode;
    // const secondExit = run.attempts[1].outcome.exitCode;
    // ```
    let first_exit: f64 = run.attempts[0].outcome.exit_code;
    let second_exit: f64 = run.attempts[1].outcome.exit_code;
    // What: Collect the attempts whose exit code is non-zero.
    // Why: Exactly one failed attempt must carry the reported replay conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = run.attempts.filter(attempt => attempt.outcome.exitCode !== 0);
    // ```
    let mut failed: Vec<&AttemptRecord> = Vec::new();
    for attempt in &run.attempts {
        if attempt.outcome.exit_code != 0.0 {
            failed.push(attempt);
        }
    }
    // What: Count the failed and total attempts.
    // Why: The failure details print both counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attemptCount = run.attempts.length;
    // ```
    let failed_count: usize = failed.len();
    let attempt_count: usize = run.attempts.len();
    // What: Start the expectation list in the reference order.
    // Why: Scenario reports compare expectations by position and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectations = [];
    // ```
    let mut expectations: Expectations = Vec::new();
    // What: Add the barrier arrival expectation first.
    // Why: Both agents must have prepared before either landed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedAttemptsExpectation(run.arrivals));
    // ```
    expectations.push(checks.prepared_attempts_expectation(run.arrivals.as_slice()));
    // What: Add the captured-content expectation second.
    // Why: Each attempt's captured bytes must equal its independent preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedContentExpectation({ attempts: run.attempts, content: run.content }));
    // ```
    expectations.push(prepared_content_expectation(
        checks,
        run.attempts.as_slice(),
        &run.content,
    ));
    // What: Decide whether the first landed and the second failed.
    // Why: Overlapping hunks must produce one first landing and one failed replay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLands = (firstExit === 0) && (secondExit !== 0);
    // ```
    let first_lands: bool = (first_exit == 0.0) && (second_exit != 0.0);
    // What: Spell both exit codes for the first-lands failure detail.
    // Why: The detail prints what the two attempts actually returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstLandsDetail = `first exited ${String(firstExit)} and second exited ${String(secondExit)}; expected first to land and second to report a conflict`;
    // ```
    let first_exit_text: String = javascript_number_to_string(first_exit);
    let second_exit_text: String = javascript_number_to_string(second_exit);
    let first_lands_detail: String = format!(
        "first exited {first_exit_text} and second exited {second_exit_text}; expected first to land and second to report a conflict"
    );
    // What: Add the first-lands expectation third.
    // Why: It pins which agent must land.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'first-lands', holds: firstLands, detail: firstLandsDetail });
    // ```
    expectations.push(ExpectationObservation {
        name: String::from("first-lands"),
        holds: first_lands,
        detail: first_lands_detail,
    });
    // What: Decide whether exactly one attempt failed.
    // Why: One landing and one reported conflict means exactly one non-zero exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneLands = failed.length === 1;
    // ```
    let one_lands: bool = failed_count == 1;
    // What: Build the one-lands failure detail with both counts.
    // Why: The detail shows how many of the pair failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneLandsDetail = `${String(failed.length)} of ${String(attemptCount)} attempts failed; expected exactly one landing and one reported conflict`;
    // ```
    let one_lands_detail: String = format!(
        "{failed_count} of {attempt_count} attempts failed; expected exactly one landing and one reported conflict"
    );
    // What: Add the one-lands expectation fourth.
    // Why: It pins the failed-attempt count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'one-lands', holds: oneLands, detail: oneLandsDetail });
    // ```
    expectations.push(ExpectationObservation {
        name: String::from("one-lands"),
        holds: one_lands,
        detail: one_lands_detail,
    });
    // What: Check that every failed attempt reported the replay conflict.
    // Why: A failure with another finding must not pass as a conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allReportConflict = failed.every(attempt => isReportedConflict(attempt));
    // ```
    let mut all_report_conflict: bool = true;
    for attempt in &failed {
        if !is_reported_conflict(attempt) {
            all_report_conflict = false;
        }
    }
    // What: Decide whether the conflict expectation holds.
    // Why: It requires exactly one failed attempt and that attempt's reported conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const conflictReported = (failed.length === 1) && allReportConflict;
    // ```
    let conflict_reported: bool = (failed_count == 1) && all_report_conflict;
    // What: Build the conflict-reported failure detail.
    // Why: No failure says so plainly, and failures that missed the finding are described in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const conflictDetail = failed.length === 0 ? 'no attempt failed' : failed.map(describedConflictFailure).join('; ');
    // ```
    let conflict_detail: String = if failed.is_empty() {
        String::from("no attempt failed")
    } else {
        // What: Describe every failed attempt in agent order.
        // Why: The detail names each attempt's exit and last stderr line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptions = failed.map(describedConflictFailure);
        // ```
        let mut descriptions: Vec<String> = Vec::with_capacity(failed.len());
        for attempt in &failed {
            descriptions.push(described_conflict_failure(attempt));
        }
        // What: Join the descriptions with a semicolon.
        // Why: One detail sentence still names every failed attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // descriptions.join('; ');
        // ```
        descriptions.join("; ")
    };
    // What: Add the conflict-reported expectation fifth.
    // Why: It closes the replay-conflict acceptance check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'conflict-reported', holds: conflictReported, detail: conflictDetail });
    // ```
    expectations.push(ExpectationObservation {
        name: String::from("conflict-reported"),
        holds: conflict_reported,
        detail: conflict_detail,
    });
    // What: Compare the branch tip text with the first agent's prepared text.
    // Why: A failed second attempt must leave the first landing untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tipHoldsFirst = run.tip === run.content.first;
    // ```
    let tip_holds_first: bool = run.tip == run.content.first;
    // What: Build the tip-holds-first failure detail sentence.
    // Why: The record carries the same detail whether it holds or fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tipDetail = `the tip's ${SHARED_PATH} is not the bytes the first agent captured`;
    // ```
    let tip_detail: String =
        format!("the tip's {SHARED_PATH} is not the bytes the first agent captured");
    // What: Add the tip content expectation sixth.
    // Why: It closes the overlap scenario's checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'tip-holds-first-hunk', holds: tipHoldsFirst, detail: tipDetail });
    // ```
    expectations.push(ExpectationObservation {
        name: String::from("tip-holds-first-hunk"),
        holds: tip_holds_first,
        detail: tip_detail,
    });
    // What: Return the expectation list.
    // Why: The scenario runner attaches these records to its observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expectations;
    // ```
    return expectations;
}

/// What:
///  Unit controls for the shared-file expectation helpers.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_file_hunks_expectations_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_file_hunks_expectations_tests.rs"]
mod tests;
