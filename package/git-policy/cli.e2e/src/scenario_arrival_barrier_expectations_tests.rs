//! What:
//!  Captured-fixture controls for preparation arrival and captured text expectations.
//! Why:
//!  The TypeScript expectation functions are the oracle for expectation names,
//!  holds flags and failure details in the shared-file and adjacent-edit scenarios.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepared_commit_barrier_cases.json expectation controls
//! ```

use super::{
    AGENTS_PREPARED_NAME,
    captured_text_expectation,
    prepared_attempts_expectation,
};
use crate::scenario_arrival_barrier_prepared_commit::PreparedArrivalEntry;
use crate::scenario_arrival_barrier_reference_fixtures::{
    arrival_from_word,
    prepared_fixture,
};

/// What:
///  Check that the prepared fixture names the tests that exercise these expectations.
/// Why:
///  The oracle must name its captured source and the unit tests whose controls it covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.files).toContain('scenario-shared-file-fixture.unit.test.ts');
/// ```
#[test]
fn expectation_fixture_names_covering_tests() {
    let fixture = prepared_fixture();
    for expected_file in [
        "package/git-policy/cli/e2e/scenario-shared-file-fixture.unit.test.ts",
        "package/git-policy/cli/e2e/scenario-subsumption-fixture.unit.test.ts",
    ] {
        assert!(
            fixture
                .source
                .files
                .iter()
                .any(|file| return file.as_str() == expected_file),
            "the fixture names {expected_file}"
        );
    }
    assert_eq!(AGENTS_PREPARED_NAME, "agents-prepared-before-either-landed");
}

/// What:
///  Replay every captured preparedAttemptsExpectation case.
/// Why:
///  Holds flags,
///  names and joined failure details must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(preparedAttemptsExpectation(input)).toEqual(output);
/// ```
#[test]
fn prepared_attempts_expectation_matches_capture() {
    let fixture = prepared_fixture();
    for test_case in &fixture.prepared_attempts_expectation {
        let arrivals: Vec<PreparedArrivalEntry> = test_case
            .input
            .iter()
            .map(|entry| {
                return PreparedArrivalEntry {
                    label: entry.label.clone(),
                    arrival: arrival_from_word(entry.arrival.as_str()),
                };
            })
            .collect();
        let actual = prepared_attempts_expectation(arrivals.as_slice());
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Replay every captured capturedTextExpectation case.
/// Why:
///  Match,
///  mismatch,
///  missing bytes,
///  unknown labels and UTF-8 decoding must match the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(capturedTextExpectation(input)).toEqual(output);
/// ```
#[test]
fn captured_text_expectation_matches_capture() {
    let fixture = prepared_fixture();
    for test_case in &fixture.captured_text_expectation {
        let actual = captured_text_expectation(
            test_case.input.name.as_str(),
            test_case.input.path.as_str(),
            &test_case.input.attempts,
            &test_case.input.intended_by_label,
        );
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}
