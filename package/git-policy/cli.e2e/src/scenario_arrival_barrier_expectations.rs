//! What:
//!  Expectations that both agents reached the preparation marker and that each captured its intended bytes.
//! Why:
//!  The shared-file and adjacent-edit scenarios check these two facts before judging their landing,
//!  and the TypeScript fixture exports both records with exact names and failure details.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
//! ```

/// Import the preparation arrival record and marker outcome.
/// What:
///     `PreparedArrivalEntry` holds one agent's label and `PreparedArrival` outcome,
///     which `MarkerWait::Marker` matches for a reached marker.
/// Why:
///     The arrival expectation accepts the same ordered entries the scenarios collect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedArrivalEntry, PreparedArrival } from './prepared-commit-barrier-fixture.ts';
/// ```
use crate::concurrent_process_markers::MarkerWait;
/// What:
///  `PreparedArrivalEntry` is one entry of a scenario's prepared arrival list:
///  its attempt and the waits that attempt's markers ended in.
///  Its sibling `MarkerWait` above is the wait result one entry holds.
/// Why:
///  the arrival expectation below walks these entries in order and checks each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrivalEntry = { attempt: string; waits: MarkerWait[] };
/// ```
use crate::scenario_arrival_barrier_prepared_commit::PreparedArrivalEntry;

/// Import the expectation observation record.
/// What:
///     `ExpectationObservation` holds the expectation name,
/// holds flag and failure detail.
/// Why:
///     Both helpers return the scenario runner's expectation shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Expectations } from './scenario-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;

/// Import the recorded attempt and captured path types.
/// What:
///     `AttemptRecord` carries the agent label and captured entries,
///     and `CapturedPath` carries one path's optional bytes.
/// Why:
///     The captured text expectation compares one path's captured bytes with the intended preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    CapturedPath,
};

/// Import the sorted map type for intended text by label.
/// What:
///     `BTreeMap<String, String>` maps agent labels to intended UTF-8 text (siblings `HashMap` and `Vec`).
/// Why:
///     The TypeScript function takes a read-only map keyed by agent label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, string>
/// ```
use std::collections::BTreeMap;

/// What:
///  Expectation name that both agents reached the preparation marker before either landed.
/// Why:
///  Reports and controls compare this exact expectation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'agents-prepared-before-either-landed'
/// ```
pub const AGENTS_PREPARED_NAME: &str = "agents-prepared-before-either-landed";

/// What:
///  Check whether every agent reached the preparation marker.
/// Why:
///  Agents that settled or timed out before the marker did not prepare against the base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// preparedAttemptsExpectation([{ label: 'first', arrival: 'marker' }]);
/// ```
pub fn prepared_attempts_expectation(
    arrivals: &[PreparedArrivalEntry],
) -> ExpectationObservation {
    // What: Collect the agents whose wait did not end at the marker.
    // Why:  Only a marker arrival proves the wrapper reached the preparation phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missed = arrivals.filter(entry => entry.arrival !== 'marker');
    // ```
    let mut missed: Vec<&PreparedArrivalEntry> = Vec::new();
    for entry in arrivals {
        if entry.arrival != MarkerWait::Marker {
            missed.push(entry);
        }
    }
    // What: Describe each missed agent in arrival order.
    // Why:  Failure detail names which agent settled or timed out before preparing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // detail: missed.map(entry => `${entry.label} ended as ${entry.arrival} before the preparation marker`).join('; ')
    // ```
    let mut details: Vec<String> = Vec::with_capacity(missed.len());
    for entry in &missed {
        details.push(format!(
            "{} ended as {} before the preparation marker",
            entry.label,
            entry.arrival.as_str()
        ));
    }
    // What: Report the expectation with its exact name, holds flag and joined detail.
    // Why:  The scenario runner reports this record without translating it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'agents-prepared-before-either-landed', holds: missed.length === 0, detail: missed.map(...).join('; ') };
    // ```
    return ExpectationObservation {
        name: AGENTS_PREPARED_NAME.to_owned(),
        holds: missed.is_empty(),
        detail: details.join("; "),
    };
}

/// What:
///  Check whether one attempt captured exactly the intended text for one path.
/// Why:
///  Each agent must have captured the bytes its own preparation wrote,
///  not another agent's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attempt.captured.find(entry => entry.path === path)?.bytes?.toString('utf8') === intended
/// ```
fn captured_text_matches(
    attempt: &AttemptRecord,
    path: &str,
    intended: &str,
) -> bool {
    // What: Find the first captured entry with the requested repository path.
    // Why:  Repeated entries are resolved by the same first-match rule as Array.prototype.find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = attempt.captured.find(entry => entry.path === path);
    // ```
    let mut captured_entry: Option<&CapturedPath> = None;
    for entry in &attempt.captured {
        if entry.path.as_str() == path {
            captured_entry = Some(entry);
            break;
        }
    }
    // What: Treat a missing captured entry or missing bytes as a mismatch.
    // Why:  A deletion capture has no bytes and cannot equal intended text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (captured?.bytes === undefined) return false;
    // ```
    let Some(captured) = captured_entry else {
        return false;
    };
    let Some(bytes) = captured.bytes.as_ref() else {
        return false;
    };
    // What: Decode captured bytes as UTF-8 with replacement characters.
    // Why:  Node Buffer.toString('utf8') replaces invalid byte sequences instead of failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = captured.bytes.toString('utf8');
    // ```
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: Compare the decoded text with the intended text.
    // Why:  The expectation holds only when the exact prepared text was captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text === intended;
    // ```
    return text == intended;
}

/// What:
///  Expectation that each attempt captured the bytes its agent prepared.
/// Why:
///  Shared-file and adjacent-edit scenarios verify preparation independence with this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// capturedTextExpectation({ name, path, attempts, intendedByLabel });
/// ```
pub fn captured_text_expectation(
    name: &str,
    path: &str,
    attempts: &[AttemptRecord],
    intended_by_label: &BTreeMap<String, String>,
) -> ExpectationObservation {
    // What: Collect attempts whose label is unknown or whose captured bytes differ.
    // Why:  An unexpected agent label cannot prove the intended preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mismatched = attempts.filter(attempt => {
    //   const intended = intendedByLabel.get(attempt.label);
    //   return intended === undefined || !capturedTextMatches({ attempt, path, intended });
    // });
    // ```
    let mut mismatched: Vec<&AttemptRecord> = Vec::new();
    for attempt in attempts {
        let intended: Option<&String> = intended_by_label.get(attempt.label.as_str());
        let matches: bool = match intended {
            Some(text) => captured_text_matches(attempt, path, text.as_str()),
            None => false,
        };
        if !matches {
            mismatched.push(attempt);
        }
    }
    // What: Describe each mismatched attempt in order.
    // Why:  The failure detail names the agent whose capture failed the check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // detail: mismatched.map(attempt => `${attempt.label} captured bytes other than the intended content`).join('; ')
    // ```
    let mut details: Vec<String> = Vec::with_capacity(mismatched.len());
    for attempt in &mismatched {
        details.push(format!(
            "{} captured bytes other than the intended content",
            attempt.label
        ));
    }
    // What: Report the expectation under the caller's name.
    // Why:  Different callers reuse the same check under their own expectation name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, holds: mismatched.length === 0, detail: mismatched.map(...).join('; ') };
    // ```
    return ExpectationObservation {
        name: name.to_owned(),
        holds: mismatched.is_empty(),
        detail: details.join("; "),
    };
}

/// What:
///  Captured-fixture controls for preparation arrival and capture expectations.
/// Why:
///  The cases replay the TypeScript expectation functions and their planted failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepared_commit_barrier_cases.json expectation controls
/// ```
#[cfg(test)]
#[path = "scenario_arrival_barrier_expectations_tests.rs"]
mod tests;
