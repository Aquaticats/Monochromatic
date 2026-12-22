//! What:
//!  Captured-fixture controls for one attempt observation.
//! Why:
//!  The TypeScript corpus pins explicit,
//!  in-place amend,
//!  moved amend,
//!  other-branch,
//!  killed,
//!  foreign and rejected attempts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) expect(run(testCase)).toEqual(testCase.expected);
//! ```

/// Import ordered maps for hook record counts.
/// What:
///     `BTreeMap` holds settled push-record counts keyed by commit object name.
/// Why:
///     Attempt input captures that lookup map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, number>
/// ```
use std::collections::BTreeMap;

/// Import the shared ledger attempt and auxiliary records.
/// What:
///     `AttemptRecord` and `AuxiliaryRecord` are deserialized from fixture inputs.
/// Why:
///     Attempt observation consumes the existing ledger records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
};

/// Import the repository history record.
/// What:
///     `HistoryCommit` is deserialized from fixture history.
/// Why:
///     Attempt landings are commits carrying the attempt token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::HistoryCommit;

/// Import fixture loading,
/// replay and result comparison helpers.
/// What:
///     `FixtureReads`,
///     `FixtureDocument`,
///     `Cap...` and `assert_fixture_result` run captured cases.
/// Why:
///     Tests replay captures and compare semantic JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture } from './fixture-cases.ts';
/// ```
use crate::concurrent_observations_fixture_cases::{
    CapturedResult,
    FixtureCase,
    FixtureDocument,
    assert_fixture_result,
    load_fixture,
};
use crate::concurrent_observations_fixture_reads::FixtureReads;

/// Import the attempt fixture and its hook-check type under test.
/// What:
///     `HookChecks` and `observe_attempt` are the module surface.
/// Why:
///     Controls call the real attempt observation against captured reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeAttempt } from './observation-attempt-fixture.ts';
/// ```
use super::{
    HookChecks,
    observe_attempt,
};
use serde::Deserialize;

/// What:
///  Typed input for one attempt-observation case.
/// Why:
///  The function reads the attempt,
///  all attempts,
///  auxiliaries,
///  history,
///  checks,
///  records and amended-published commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObserveAttemptInput = { attempt: AttemptRecord; attempts: AttemptRecord[]; auxiliaries: AuxiliaryRecord[]; history: HistoryCommit[]; checks: HookChecks; records: Map<string, number>; amendedPublished: string[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ObserveAttemptInput {
    /// Attempt being observed.
    attempt: AttemptRecord,
    /// Every recorded attempt.
    attempts: Vec<AttemptRecord>,
    /// Every recorded auxiliary command.
    auxiliaries: Vec<AuxiliaryRecord>,
    /// Local-branch history.
    history: Vec<HistoryCommit>,
    /// Scenario hook checks.
    checks: HookChecks,
    /// Settled push-record counts per landed commit.
    records: BTreeMap<String, u32>,
    /// Landed amends that replaced published commits.
    amended_published: Vec<String>,
}

/// What:
///  Successful process exit code used by the signature-valid fixture control.
/// Why:
///  The control changes only the captured verification status from failure to success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUCCESS_EXIT_CODE = 0;
/// ```
const SUCCESS_EXIT_CODE: f64 = 0.0;

/// What:
///  The captured in-place amend case used for the signature-valid control.
/// Why:
///  It enables signature checking and verifies only the landed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNATURE_CASE_NAME = 'observe-attempt-amend-in-place';
/// ```
const SIGNATURE_CASE_NAME: &str = "observe-attempt-amend-in-place";

/// What:
///  Select one operation's captured cases.
/// Why:
///  The test iterates its own cases and requires at least one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases.filter(c => c.operation === operation)
/// ```
fn cases_for<'document>(
    document: &'document FixtureDocument,
    operation: &str,
) -> Vec<&'document FixtureCase> {
    let mut selected = Vec::new();
    for case in &document.cases {
        if case.operation.as_str() == operation {
            selected.push(case);
        }
    }
    assert!(!selected.is_empty(), "fixture has {operation} cases");
    return selected;
}

/// What:
///  Replay every captured `observeAttempt` case.
/// Why:
///  Covers every branch of attempt landing,
///  hook,
///  event,
///  rejection and refusal behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await observeAttempt(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn observe_attempt_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "observeAttempt") {
        let input: ObserveAttemptInput = serde_json::from_value(case.input.clone())
            .expect("the attempt-observation input parses");
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = observe_attempt(
            &reads,
            &case.repository,
            &input.attempt,
            input.attempts.as_slice(),
            input.auxiliaries.as_slice(),
            input.history.as_slice(),
            &input.checks,
            &input.records,
            input.amended_published.as_slice(),
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Exercise the signature-valid hook branch with deterministic captured inputs.
/// Why:
///  Host key generation is refused,
///  so the captured corpus has only failed unsigned verification;
///  this control flips the captured verify-commit outcomes to success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await observeAttempt(input, readsWithSuccessfulVerify);
/// expect(result.landings.every(l => l.hooks.signatureValid === true)).toBe(true);
/// ```
#[tokio::test]
async fn signature_valid_hook_true_uses_captured_attempt_inputs() {
    let document: FixtureDocument = load_fixture();
    let case: &FixtureCase = document
        .cases
        .iter()
        .find(|candidate| return candidate.name.as_str() == SIGNATURE_CASE_NAME)
        .expect("the signature control case exists");
    let input: ObserveAttemptInput =
        serde_json::from_value(case.input.clone()).expect("the signature case input parses");
    assert!(
        input.checks.signature,
        "the control enables signature checks"
    );
    let mut fixture_reads: FixtureReads = FixtureReads::new(case.reads.clone());
    for result in fixture_reads.reads_mut().process.values_mut() {
        if let CapturedResult::Ok {
            ok,
        } = result
        {
            ok.exit_code = SUCCESS_EXIT_CODE;
        }
    }
    let actual = observe_attempt(
        &fixture_reads,
        &case.repository,
        &input.attempt,
        input.attempts.as_slice(),
        input.auxiliaries.as_slice(),
        input.history.as_slice(),
        &input.checks,
        &input.records,
        input.amended_published.as_slice(),
    )
    .await
    .expect("the signature-valid control observation succeeds");
    assert!(!actual.landings.is_empty(), "the control has landings");
    for landing in &actual.landings {
        let hooks = landing.hooks.as_ref().expect("landing hooks are present");
        assert_eq!(
            hooks.signature_valid,
            Some(true),
            "signature verification outcome is true"
        );
    }
}
