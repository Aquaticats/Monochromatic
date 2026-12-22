//! What:
//!  Expectations of the adjacent-edit subsumption scenario.
//! Why:
//!  Both edits must land,
//!  each attempt must capture the text its agent prepared,
//!  and the branch tip must hold the second agent's captured bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { adjacentExpectations, preparedContentExpectation } from './subsumption-adjacent-edits-expectations-fixture.ts';
//! ```

/// Import the named expectation record shared by every workload.
/// What:
///     `ExpectationObservation` carries the invariant name,
///     a holds flag and the failure detail.
/// Why:
///     The adjacent expectations build the same record shape the runner reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the shared succeeded-attempt expectation.
/// What:
///     `all_succeeded` returns the expectation that every attempt exited zero,
///     and `ALL_COMMITS_SUCCEED_NAME` is the captured name `all-commits-succeed`.
/// Why:
///     The adjacent scenario reuses the existing outcome helper instead of copying its detail format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allSucceeded } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_outcome::{
    ALL_COMMITS_SUCCEED_NAME,
    all_succeeded,
};
/// Import the workload expectation list alias.
/// What:
///     `Expectations` is a list of named expectation records,
///     a sibling of the single `ExpectationObservation` returned by helpers.
/// Why:
///     The scenario returns the ordered list its run observation appends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::Expectations;
/// Import the marker wait result word type.
/// What:
///     `MarkerWait` has `Marker`,
/// `Settled` and `Timeout` variants,
///     matching the preparation marker wait outcomes.
/// Why:
///     Arrival entries carry the same three words without defining a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrival = 'marker' | 'settled' | 'timeout';
/// ```
use crate::concurrent_leftovers_barrier::MarkerWait;
/// Import the finished attempt record type.
/// What:
///     `AttemptRecord` holds the attempt label,
///     captured bytes and settled process outcome.
/// Why:
///     Prepared-content and success checks read these fields from each agent's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the adjacent-edit content records and labels.
/// What:
///     `AdjacentEditContent`,
/// `AdjacentPlacement`,
/// `SHARED_PATH`,
///     `FIRST_AGENT_LABEL` and `SECOND_AGENT_LABEL` describe both agents' intended text.
/// Why:
///     The expectations compare captured bytes and the branch tip with the same intended content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_AGENT_LABEL, SECOND_AGENT_LABEL, SHARED_PATH } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentEditContent,
    AdjacentPlacement,
    FIRST_AGENT_LABEL,
    SECOND_AGENT_LABEL,
    SHARED_PATH,
};
/// Import JavaScript number spelling for the failure detail's line index.
/// What:
///     `javascript_number_to_string` formats the line index as ECMAScript `String` does.
/// Why:
///     The captured failure detail prints the placement and line number through `String(run.at)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(run.at)
/// ```
use crate::seeded_random_number_text::javascript_number_to_string;

/// What:
///  Expectation name for bytes each attempt captured matching its agent's preparation.
/// Why:
///  The failed-preparation records and reports compare this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'prepared-content-matches-intended'
/// ```
pub const PREPARED_CONTENT_MATCHES_NAME: &str = "prepared-content-matches-intended";

/// What:
///  Expectation name for the branch tip holding the second agent's captured bytes.
/// Why:
///  The planted lost-edit control reports this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'second-landed-as-captured'
/// ```
pub const SECOND_LANDED_AS_CAPTURED_NAME: &str = "second-landed-as-captured";

/// What:
///  One prepared agent and how its marker wait ended.
/// Why:
///  The preparation-marker expectation needs each label with its arrival word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrivalEntry = Readonly<{ label: string; arrival: 'marker' | 'settled' | 'timeout' }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedArrivalEntry {
    /// Agent label.
    pub label: String,
    /// How the wait for the preparation marker ended.
    pub arrival: MarkerWait,
}

/// What:
///  Outcomes of one adjacent-edit run.
/// Why:
///  The expectations read both finished attempts,
///  the marker arrivals,
///  the branch tip and the intended content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AdjacentRun = Readonly<{
///   attempts: readonly [AttemptRecord, AttemptRecord];
///   arrivals: readonly PreparedArrivalEntry[];
///   tip: string;
///   content: AdjacentEditContent;
///   at: number;
///   placement: AdjacentPlacement;
/// }>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct AdjacentRun {
    /// First agent's finished attempt,
    /// then the second agent's.
    pub attempts: [AttemptRecord; 2],
    /// Preparation marker waits in agent order.
    pub arrivals: Vec<PreparedArrivalEntry>,
    /// `shared.txt` bytes at the branch tip after both agents finished.
    pub tip: String,
    /// Intended content of both preparations.
    pub content: AdjacentEditContent,
    /// Line the first agent edited.
    pub at: i64,
    /// Placement of the second agent's edit.
    pub placement: AdjacentPlacement,
}

/// What:
///  The preparation-barrier checks this scenario needs from the preparation module.
/// Why:
///  Another module owns the marker and captured-text expectations,
///  so this typed boundary lets the parent supply its implementation without duplicating it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
/// ```
pub trait PreparedBarrierExpectations {
    /// What:
    ///  Check that both agents reached the preparation marker before landing.
    /// Why:
    ///  The adjacent scenario requires both preparations to wait at the same phase.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedAttemptsExpectation(arrivals): Expectations[number]
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[PreparedArrivalEntry],
    ) -> ExpectationObservation;

    /// What:
    ///  Check that each attempt captured the intended text for one path.
    /// Why:
    ///  The adjacent scenario compares each agent's captured bytes with its prepared content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextExpectation({ name, path, attempts, intendedByLabel }): Expectations[number]
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &[(&str, &str)],
    ) -> ExpectationObservation;
}

/// What:
///  Return the first and second intended texts keyed by agent label.
/// Why:
///  The captured-text helper receives the same two label-to-text entries the TypeScript Map holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map([[FIRST_AGENT_LABEL, content.first], [SECOND_AGENT_LABEL, content.second]])
/// ```
fn intended_by_agent(content: &AdjacentEditContent) -> [(&'static str, &str); 2] {
    // What: Pair each agent label with its intended captured text.
    // Why: The preparation check compares attempt labels against these two entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [[FIRST_AGENT_LABEL, content.first], [SECOND_AGENT_LABEL, content.second]];
    // ```
    return [
        (FIRST_AGENT_LABEL, content.first.as_str()),
        (SECOND_AGENT_LABEL, content.second.as_str()),
    ];
}

/// What:
///  Expectation that each attempt captured the content its agent prepared.
/// Why:
///  A planted second attempt holding only the first edit must fail this named check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function preparedContentExpectation({ attempts, content }) {
///   return capturedTextExpectation({
///     name: 'prepared-content-matches-intended',
///     path: SHARED_PATH,
///     attempts,
///     intendedByLabel: intendedByAgent(content),
///   });
/// }
/// ```
pub fn prepared_content_expectation<C: PreparedBarrierExpectations + ?Sized>(
    attempts: &[AttemptRecord],
    content: &AdjacentEditContent,
    checks: &C,
) -> ExpectationObservation {
    // What: Build the two agent label to intended text entries.
    // Why: The shared preparation helper compares every attempt's capture against its agent's entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intendedByLabel = intendedByAgent(content);
    // ```
    let intended: [(&'static str, &str); 2] = intended_by_agent(content);
    // What: Delegate the path and captured-byte comparison to the preparation helper.
    // Why: This module keeps the scenario name and intended content while the helper owns byte comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return capturedTextExpectation({ name, path: SHARED_PATH, attempts, intendedByLabel });
    // ```
    return checks.captured_text_expectation(
        PREPARED_CONTENT_MATCHES_NAME,
        SHARED_PATH,
        attempts,
        &intended,
    );
}

/// What:
///  Expectations for adjacent edits in one shared file.
/// Why:
///  A successful run must prepare both agents,
///  capture the intended content,
///  succeed both commits and end with the second agent's bytes at the tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function adjacentExpectations(run: AdjacentRun): Expectations {
///   return [
///     preparedAttemptsExpectation(run.arrivals),
///     preparedContentExpectation({ attempts: run.attempts, content: run.content }),
///     allSucceeded({ name: 'all-commits-succeed', attempts: run.attempts }),
///     {
///       name: 'second-landed-as-captured',
///       holds: run.tip === run.content.second,
///       detail: `the tip's ${SHARED_PATH} is not the bytes the second agent captured (${run.placement} line ${String(run.at)})`,
///     },
///   ];
/// }
/// ```
pub fn adjacent_expectations<C: PreparedBarrierExpectations + ?Sized>(
    run: &AdjacentRun,
    checks: &C,
) -> Expectations {
    // What: Allocate the ordered expectation list the run observation will hold.
    // Why: The order matches the TypeScript array: preparation, captured content, commits, tip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectations = [];
    // ```
    let mut expectations: Expectations = Vec::new();
    // What: Add the preparation-marker expectation first.
    // Why: A planted settled arrival must fail the first named check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedAttemptsExpectation(run.arrivals));
    // ```
    expectations.push(checks.prepared_attempts_expectation(run.arrivals.as_slice()));
    // What: Add the captured-content expectation second.
    // Why: Each attempt must have captured its agent's intended preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(preparedContentExpectation({ attempts: run.attempts, content: run.content }));
    // ```
    expectations.push(prepared_content_expectation(
        run.attempts.as_slice(),
        &run.content,
        checks,
    ));
    // What: Add the shared all-commits-succeed expectation third.
    // Why: Both attempts must exit zero for the adjacent pair to land.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push(allSucceeded({ name: 'all-commits-succeed', attempts: run.attempts }));
    // ```
    expectations.push(all_succeeded(
        ALL_COMMITS_SUCCEED_NAME,
        run.attempts.as_slice(),
    ));
    // What: Spell the first agent's line number as JavaScript does for the detail text.
    // Why: The captured detail includes `String(run.at)` even when the expectation holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lineText = String(run.at);
    // ```
    let line_text: String = javascript_number_to_string(run.at as f64);
    // What: Build the failure detail with the shared path, placement and line.
    // Why: The planted lost-edit run reports this exact text beside the failing name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const detail = `the tip's ${SHARED_PATH} is not the bytes the second agent captured (${run.placement} line ${lineText})`;
    // ```
    let detail: String = format!(
        "the tip's {SHARED_PATH} is not the bytes the second agent captured ({} line {line_text})",
        run.placement.as_str()
    );
    // What: Add the tip-byte expectation last.
    // Why: The branch must hold the exact bytes the second agent captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectations.push({ name: 'second-landed-as-captured', holds: run.tip === run.content.second, detail });
    // ```
    expectations.push(ExpectationObservation {
        name: SECOND_LANDED_AS_CAPTURED_NAME.to_owned(),
        holds: run.tip == run.content.second,
        detail,
    });
    // What: Return the ordered expectation list.
    // Why: The scenario runner reports these records in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expectations;
    // ```
    return expectations;
}

/// What:
///  Unit controls for the adjacent-edit expectations.
/// Why:
///  Keeps test functions in a sidecar file beside the production module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_neighbor_edits_adjacent_expectations_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_neighbor_edits_adjacent_expectations_tests.rs"]
mod tests;
