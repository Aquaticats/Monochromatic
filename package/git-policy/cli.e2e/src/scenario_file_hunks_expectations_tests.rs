//! What:
//!  Captured-fixture controls for shared-file scenario expectations.
//! Why:
//!  The Rust expectation helpers must reproduce the TypeScript unit controls and captured runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('shared-file expectations')
//! ```

use super::{
    prepared_content_expectation,
    shared_non_overlapping_expectations,
    shared_overlap_expectations,
};
use crate::commit_invariants_observation::ExpectationObservation;
use crate::scenario_file_hunks::{
    SHARED_PATH,
    SharedHunkContent,
    shared_hunk_content,
};
use crate::scenario_file_hunks_expectations::SharedHunkRun;
use crate::scenario_file_hunks_test_support::{
    CapturedTextCall,
    ExpectationFixture,
    ExpectationRunFixture,
    RecordedPreparationChecks,
    build_arrivals,
    build_attempt_pair,
    build_attempts,
    find_run_case,
    load_expectation_fixture,
};
use std::collections::BTreeMap;

/// What:
///  Names of the expectations that did not hold.
/// Why:
///  The TypeScript unit controls assert failing expectation names in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectations.filter(expectation => !expectation.holds).map(expectation => expectation.name)
/// ```
fn failed_names(expectations: &[ExpectationObservation]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for expectation in expectations {
        if !expectation.holds {
            names.push(expectation.name.clone());
        }
    }
    return names;
}

/// What:
///  Assert exactly which captured expectations fail.
/// Why:
///  Each mirrored unit control names the failing checks it expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectFailures(expectations, expected) {
///   expect(failedNames(expectations)).toEqual(expected);
/// }
/// ```
fn assert_failures(
    expectations: &[ExpectationObservation],
    expected: &[&str],
) {
    let mut expected_names: Vec<String> = Vec::new();
    for name in expected {
        expected_names.push((*name).to_owned());
    }
    assert_eq!(failed_names(expectations), expected_names);
}

/// What:
///  Build the intended-text map one captured run expects.
/// Why:
///  The recorded barrier call must map the first and second prepared texts by agent label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map([[FIRST_AGENT_LABEL, content.first], [SECOND_AGENT_LABEL, content.second]])
/// ```
fn intended_for(content: &SharedHunkContent) -> BTreeMap<String, String> {
    let mut intended: BTreeMap<String, String> = BTreeMap::new();
    intended.insert(
        String::from(crate::scenario_file_hunks::FIRST_AGENT_LABEL),
        content.first.clone(),
    );
    intended.insert(
        String::from(crate::scenario_file_hunks::SECOND_AGENT_LABEL),
        content.second.clone(),
    );
    return intended;
}

/// What:
///  Assert one recorded captured-text call carried the expected arguments.
/// Why:
///  The module under test must pass the expectation name,
///  shared path,
///  attempt order and intended map unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(call).toEqual({ name: 'prepared-content-matches-intended', path: SHARED_PATH, attemptLabels, intendedByLabel });
/// ```
fn assert_captured_call(
    call: &CapturedTextCall,
    expected_labels: &[String],
    content: &SharedHunkContent,
) {
    assert_eq!(call.name, "prepared-content-matches-intended");
    assert_eq!(call.path, SHARED_PATH);
    assert_eq!(&call.attempt_labels, expected_labels);
    assert_eq!(call.intended_by_label, intended_for(content));
}

/// What:
///  Replay one captured run through the Rust expectation helper.
/// Why:
///  Mirrors the TypeScript positive controls and planted-failure cases in one shared check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expectations = sharedNonOverlappingExpectations(run);
/// expectFailures(expectations, expected);
/// ```
fn check_run(
    base_lines: &[String],
    case: &ExpectationRunFixture,
) -> Vec<ExpectationObservation> {
    let content = shared_hunk_content(base_lines, case.first_from, case.second_from);
    assert_eq!(content, case.content.to_content(), "{}", case.id);
    let attempts = build_attempt_pair(case.attempts.as_slice());
    let arrivals = build_arrivals(case.arrivals.as_slice());
    let checks = RecordedPreparationChecks::new(
        Some(case.prepared_attempts_expectation.clone()),
        Some(case.captured_text_expectation.clone()),
    );
    let run = SharedHunkRun {
        attempts,
        arrivals,
        tip: case.tip.clone(),
        content: content.clone(),
    };
    let expectations = match case.kind.as_str() {
        "nonOverlapping" => shared_non_overlapping_expectations(&checks, &run),
        "overlap" => shared_overlap_expectations(&checks, &run),
        other => panic!("unknown shared-file expectation kind {other}"),
    };
    assert_eq!(expectations, case.expected, "{}", case.id);
    let prepared_calls = checks.prepared_arrival_calls();
    assert_eq!(prepared_calls.len(), 1, "{}", case.id);
    let mut expected_arrivals: Vec<(String, String)> = Vec::new();
    for entry in &case.arrivals {
        expected_arrivals.push((entry.label.clone(), entry.arrival.clone()));
    }
    assert_eq!(prepared_calls[0], expected_arrivals, "{}", case.id);
    let captured_calls = checks.captured_text_calls();
    assert_eq!(captured_calls.len(), 1, "{}", case.id);
    let mut expected_labels: Vec<String> = Vec::new();
    for attempt in &case.attempts {
        expected_labels.push(attempt.label.clone());
    }
    assert_captured_call(&captured_calls[0], expected_labels.as_slice(), &content);
    return expectations;
}

/// What:
///  Run one named fixture case from the shared expectation corpus.
/// Why:
///  The mirrored TypeScript unit controls each name one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = sharedHunkRunFor('non-overlapping-both-land');
/// ```
fn run_case_named(
    fixture: &ExpectationFixture,
    id: &str,
) -> Vec<ExpectationObservation> {
    let case = find_run_case(fixture, id);
    return check_run(fixture.shared_base_lines.as_slice(), case);
}

/// What:
///  Accept two far-apart independent hunks that both land.
/// Why:
///  Mirrors the TypeScript positive control for the non-overlapping pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedNonOverlappingExpectations(run), []);
/// ```
#[test]
fn accepts_two_far_apart_independent_hunks_that_both_land() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "non-overlapping-both-land");
    assert_failures(expectations.as_slice(), &[]);
}

/// What:
///  Reject a tip that lost the first agent hunk.
/// Why:
///  Mirrors the TypeScript planted wrong tip control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedNonOverlappingExpectations(run), ['tip-holds-both-hunks']);
/// ```
#[test]
fn rejects_a_tip_that_lost_the_first_agent_hunk() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "non-overlapping-tip-lost-first-hunk");
    assert_failures(expectations.as_slice(), &["tip-holds-both-hunks"]);
}

/// What:
///  Reject a second agent that captured the first agent hunk too.
/// Why:
///  Mirrors the TypeScript planted non-independent second preparation control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedNonOverlappingExpectations(run), ['prepared-content-matches-intended']);
/// ```
#[test]
fn rejects_a_second_agent_that_captured_the_first_agent_hunk_too() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "non-overlapping-second-captured-combined");
    assert_failures(
        expectations.as_slice(),
        &["prepared-content-matches-intended"],
    );
}

/// What:
///  Accept overlapping independent hunks with the first landing and the second conflicted.
/// Why:
///  Mirrors the TypeScript positive control for the overlapping pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedOverlapExpectations(run), []);
/// ```
#[test]
fn accepts_overlapping_independent_hunks_with_the_first_landing_and_the_second_conflicted() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "overlap-first-lands-second-conflict");
    assert_failures(expectations.as_slice(), &[]);
}

/// What:
///  Reject an already-committed finding where a replay conflict is required.
/// Why:
///  Mirrors the TypeScript planted wrong finding control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedOverlapExpectations(run), ['conflict-reported']);
/// ```
#[test]
fn rejects_an_already_committed_finding_where_a_replay_conflict_is_required() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "overlap-second-reports-already-committed");
    assert_failures(expectations.as_slice(), &["conflict-reported"]);
}

/// What:
///  Reject overlapping hunks that both land instead of reporting a conflict.
/// Why:
///  Mirrors the TypeScript planted both-land control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedOverlapExpectations(run), ['first-lands', 'one-lands', 'conflict-reported']);
/// ```
#[test]
fn rejects_overlapping_hunks_that_both_land_instead_of_reporting_a_conflict() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "overlap-both-land");
    assert_failures(
        expectations.as_slice(),
        &["first-lands", "one-lands", "conflict-reported"],
    );
}

/// What:
///  Reject overlapping hunks whose tip is not the first agent edit.
/// Why:
///  Mirrors the TypeScript planted wrong tip control for the overlapping pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(sharedOverlapExpectations(run), ['tip-holds-first-hunk']);
/// ```
#[test]
fn rejects_overlapping_hunks_whose_tip_is_not_the_first_agent_edit() {
    let fixture = load_expectation_fixture();
    let expectations = run_case_named(&fixture, "overlap-tip-is-second");
    assert_failures(expectations.as_slice(), &["tip-holds-first-hunk"]);
}

/// What:
///  Check every captured run against its full expectation list.
/// Why:
///  Covers arrival timeout,
///  both-failed,
///  first-failed and stderr-detail cases beyond the mirrored unit controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) expect(sharedExpectations(run)).toEqual(testCase.expected);
/// ```
#[test]
fn every_captured_run_matches_its_expectation_list() {
    let fixture = load_expectation_fixture();
    for case in &fixture.cases {
        check_run(fixture.shared_base_lines.as_slice(), case);
    }
}

/// What:
///  Check every captured standalone prepared-content expectation case.
/// Why:
///  The exported helper maps agent labels to prepared text before delegating to the barrier check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preparedContentExpectation({ attempts, content })).toEqual(testCase.expected);
/// ```
#[test]
fn prepared_content_expectation_matches_captured_cases() {
    let fixture = load_expectation_fixture();
    for case in &fixture.prepared_content_cases {
        let content = case.content.to_content();
        let attempts = build_attempts(case.attempts.as_slice());
        let checks =
            RecordedPreparationChecks::new(None, Some(case.captured_text_expectation.clone()));
        let actual = prepared_content_expectation(&checks, attempts.as_slice(), &content);
        assert_eq!(actual, case.expected, "{}", case.id);
        assert_eq!(checks.prepared_arrival_calls().len(), 0, "{}", case.id);
        let captured_calls = checks.captured_text_calls();
        assert_eq!(captured_calls.len(), 1, "{}", case.id);
        let mut expected_labels: Vec<String> = Vec::new();
        for attempt in &case.attempts {
            expected_labels.push(attempt.label.clone());
        }
        assert_captured_call(&captured_calls[0], expected_labels.as_slice(), &content);
    }
}
