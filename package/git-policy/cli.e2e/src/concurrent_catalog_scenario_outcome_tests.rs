//! What:
//!  Captured-fixture controls for outcome predicates,
//!  expectations and amend verdicts.
//! Why:
//!  These pure decisions mirror the assigned TypeScript unit test and outcome module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('scenario model') and describe('scenario outcome')
//! ```

use super::{
    ALL_COMMITS_SUCCEED_NAME,
    AmendLandingFacts,
    all_succeeded,
    amend_landing_verdict,
    is_already_committed,
    is_branch_kept_changing,
    is_pruned_before_landing,
    is_reported_conflict,
    landed_or_conflicted,
};
use crate::commit_invariants_observation::ExpectationObservation;
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    ProcessOutcome,
};
use serde_json::Value;

/// What:
///  Read the behavior fixture document.
/// Why:
///  It holds the captured predicate grids and amend verdict cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = JSON.parse(await readFile('behavior-cases.json', 'utf8'));
/// ```
fn behavior_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/behavior-cases.json"
    ))
    .expect("the concurrent catalog behavior fixture is JSON");
}

/// What:
///  Read the expectation fixture document.
/// Why:
///  It holds the captured allSucceeded and landedOrConflicted outputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = JSON.parse(await readFile('expectation-cases.json', 'utf8'));
/// ```
fn expectation_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-catalog/expectation-cases.json"
    ))
    .expect("the concurrent catalog expectation fixture is JSON");
}

/// What:
///  Build the attempt one predicate fixture row describes.
/// Why:
///  The captured predicates read selected paths and a settled process outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attemptOf({ exitCode, stderr, selectedPaths })
/// ```
fn attempt_from_input(input: &Value) -> AttemptRecord {
    let exit_code: f64 = input["exitCode"].as_f64().expect("exitCode is numeric");
    let stderr: String = input["stderr"]
        .as_str()
        .expect("stderr is text")
        .to_owned();
    let selected_paths: Vec<String> = input["selectedPaths"]
        .as_array()
        .expect("selectedPaths is a list")
        .iter()
        .map(|path| {
            return path.as_str().expect("a selected path is text").to_owned();
        })
        .collect();
    return AttemptRecord {
        label: String::from("probe"),
        token: String::from("probe-token"),
        mode: AttemptMode::Explicit,
        selected_paths,
        captured: Vec::new(),
        started_at: 0.0,
        head_before: String::from("0000000000000000000000000000000000000000"),
        expected_branch: String::from("main"),
        outcome: ProcessOutcome {
            exit_code,
            signal: None,
            stdout: String::new(),
            stderr,
            duration_ms: 1.0,
        },
        killed: false,
        requires_remote: false,
    };
}

/// What:
///  Check one captured predicate case list.
/// Why:
///  One helper serves all four predicates and reports the failing row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of rows) expect(check(attemptOf(row.input))).toBe(row.expected);
/// ```
fn check_predicate_cases(
    rows: &[Value],
    name: &str,
    check: fn(&AttemptRecord) -> bool,
) {
    for row in rows {
        let attempt: AttemptRecord = attempt_from_input(&row["input"]);
        let expected: bool = row["expected"].as_bool().expect("expected is a boolean");
        assert_eq!(check(&attempt), expected, "{name} row {row}");
    }
}

/// What:
///  Check every captured outcome predicate case.
/// Why:
///  The grid covers exit codes,
///  finding texts,
///  bounded retry texts,
///  prune texts and selected path lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe(isReportedConflict.name), describe(isAlreadyCommitted.name), ...
/// ```
#[test]
fn outcome_predicates_match_captured_cases() {
    let root: Value = behavior_fixture();
    let predicates: &Value = &root["predicates"];
    check_predicate_cases(
        predicates["isReportedConflict"]
            .as_array()
            .expect("isReportedConflict rows"),
        "isReportedConflict",
        is_reported_conflict,
    );
    check_predicate_cases(
        predicates["isAlreadyCommitted"]
            .as_array()
            .expect("isAlreadyCommitted rows"),
        "isAlreadyCommitted",
        is_already_committed,
    );
    check_predicate_cases(
        predicates["isBranchKeptChanging"]
            .as_array()
            .expect("isBranchKeptChanging rows"),
        "isBranchKeptChanging",
        is_branch_kept_changing,
    );
    check_predicate_cases(
        predicates["isPrunedBeforeLanding"]
            .as_array()
            .expect("isPrunedBeforeLanding rows"),
        "isPrunedBeforeLanding",
        is_pruned_before_landing,
    );
}

/// What:
///  Check every captured amend landing verdict.
/// Why:
///  The cases pin parent checks,
///  changed path checks,
///  landed bytes,
///  deduplication and failure detail order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of amendLandingVerdict) expect(amendLandingVerdict(row.facts)).toEqual(row.expected);
/// ```
#[test]
fn amend_landing_verdict_matches_captured_cases() {
    let root: Value = behavior_fixture();
    let rows: &Vec<Value> = root["amendLandingVerdict"]
        .as_array()
        .expect("amend verdict rows are a list");
    for row in rows {
        let id: &str = row["id"].as_str().expect("case id is text");
        let facts: AmendLandingFacts = serde_json::from_value(row["facts"].clone())
            .expect("amend facts parse");
        let expected_holds: bool = row["expected"]["holds"]
            .as_bool()
            .expect("holds is a boolean");
        let expected_detail: &str = row["expected"]["detail"]
            .as_str()
            .expect("detail is text");
        let verdict = amend_landing_verdict(&facts);
        assert_eq!(verdict.holds, expected_holds, "{id}");
        assert_eq!(verdict.detail, expected_detail, "{id}");
    }
}

/// What:
///  Check every captured expectation helper result.
/// Why:
///  allSucceeded and landedOrConflicted format failures and filter accepted outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of cases) expect(allSucceeded(...)).toEqual(row.allSucceeded);
/// ```
#[test]
fn expectation_helpers_match_captured_cases() {
    let root: Value = expectation_fixture();
    let cases: &Vec<Value> = root["cases"].as_array().expect("expectation cases are a list");
    for test_case in cases {
        let id: &str = test_case["id"].as_str().expect("case id is text");
        let attempts: Vec<AttemptRecord> = test_case["attempts"]
            .as_array()
            .expect("attempts are a list")
            .iter()
            .map(|attempt| {
                return serde_json::from_value(attempt.clone())
                    .expect("a captured attempt parses");
            })
            .collect();
        let expected_all: ExpectationObservation = serde_json::from_value(
            test_case["allSucceeded"].clone(),
        )
        .expect("allSucceeded output parses");
        let expected_landed: ExpectationObservation = serde_json::from_value(
            test_case["landedOrConflicted"].clone(),
        )
        .expect("landedOrConflicted output parses");
        assert_eq!(
            all_succeeded(ALL_COMMITS_SUCCEED_NAME, attempts.as_slice()),
            expected_all,
            "{id}"
        );
        assert_eq!(
            landed_or_conflicted(ALL_COMMITS_SUCCEED_NAME, attempts.as_slice()),
            expected_landed,
            "{id}"
        );
    }
}
