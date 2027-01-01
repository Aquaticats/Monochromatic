//! What:
//!  Captured-fixture controls for attempt contents,
//!  later captures and settled push records.
//! Why:
//!  The TypeScript corpus pins every accepted-content branch and both settled-record outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) expect(run(testCase)).toEqual(testCase.expected);
//! ```

/// Import ordered maps and deserialization for operation inputs and expected counts.
/// What:
///     `BTreeMap` compares settled record counts and `Deserialize` reads typed inputs.
/// Why:
///     Settled records are lookup counts keyed by commit object name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Map<string, number>
/// ```
use std::collections::BTreeMap;

/// Import the shared ledger attempt and captured path records.
/// What:
///     `AttemptRecord` and `CapturedPath` are deserialized from operation inputs.
/// Why:
///     Attempt content helpers reuse the existing ledger inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, CapturedPath } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    CapturedPath,
};

/// Import the observation history record.
/// What:
///     `HistoryCommit` is part of a later-capture input.
/// Why:
///     Later capture checks token-bearing commits in moved history.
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
///     `assert_fixture_result`,
///     `load_fixture` and `materialize_git_dir` run captured cases.
/// Why:
///     Settled-record cases also need a real disposable directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture } from './fixture-cases.ts';
/// ```
use crate::concurrent_observations_fixture_cases::{
    FixtureCase,
    FixtureDocument,
    FixtureExpected,
    assert_fixture_result,
    load_fixture,
    materialize_git_dir,
};
use crate::concurrent_observations_fixture_reads::FixtureReads;
use serde::Deserialize;

/// Import the attempt-part functions under test.
/// What:
///     `acceptable_contents`,
///     `later_capture_contents` and `settled_push_records` are the module surface.
/// Why:
///     Controls call each function against captured reads and files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acceptableContents, laterCaptureContents, settledPushRecords } from './observation-attempt-fixture-the-attempt-parts.ts';
/// ```
use super::{
    acceptable_contents,
    later_capture_contents,
    settled_push_records,
};

/// What:
///  Typed input for one acceptable-content case.
/// Why:
///  The function receives captured bytes,
///  landed parent,
///  invocation head and optional merge-only base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AcceptableInput = { captured: CapturedPath; parent?: string; headBefore: string; onlyBase?: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AcceptableInput {
    /// Captured path bytes at invocation.
    captured: CapturedPath,
    /// Landed commit's first parent,
    /// when one exists.
    parent: Option<String>,
    /// `HEAD` read before invocation.
    head_before: String,
    /// Single merge base required by a moved amend.
    only_base: Option<String>,
}

/// What:
///  Typed input for one later-capture case.
/// Why:
///  The function receives the owning attempt,
///  captured path,
///  parent and every attempt and history commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaterInput = { attempt: AttemptRecord; captured: CapturedPath; parent?: string; attempts: AttemptRecord[]; history: HistoryCommit[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LaterInput {
    /// Attempt owning the landing.
    attempt: AttemptRecord,
    /// Captured path at invocation.
    captured: CapturedPath,
    /// Landed commit's first parent,
    /// when one exists.
    parent: Option<String>,
    /// Every recorded attempt.
    attempts: Vec<AttemptRecord>,
    /// Local-branch history.
    history: Vec<HistoryCommit>,
}

/// What:
///  Typed input for one settled-record case.
/// Why:
///  The function needs only the observed local branch name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettledInput = { branch: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettledInput {
    /// Local branch whose records are counted.
    branch: String,
}

/// What:
///  Select one operation's captured cases.
/// Why:
///  Each test iterates its own cases and requires at least one.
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
///  Replay every captured `acceptableContents` case.
/// Why:
///  Covers absent parents,
///  deletions,
///  early parents,
///  absent parent paths,
///  clean merges,
///  only-base merges,
///  conflicts and a rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await acceptableContents(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn acceptable_contents_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "acceptableContents") {
        let input: AcceptableInput = serde_json::from_value(case.input.clone())
            .expect("the acceptable-content input parses");
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = acceptable_contents(
            &reads,
            &case.repository,
            &input.captured,
            input.parent.as_deref(),
            input.head_before.as_str(),
            input.only_base.as_deref(),
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Replay every captured `laterCaptureContents` case.
/// Why:
///  Covers early returns,
///  landed later bytes,
///  mismatched bytes,
///  tokens outside moved history,
///  timing and mode filters and a rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await laterCaptureContents(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn later_capture_contents_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "laterCaptureContents") {
        let input: LaterInput =
            serde_json::from_value(case.input.clone()).expect("the later-capture input parses");
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = later_capture_contents(
            &reads,
            &case.repository,
            &input.attempt,
            &input.captured,
            input.parent.as_deref(),
            input.attempts.as_slice(),
            input.history.as_slice(),
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Replay every captured `settledPushRecords` case.
/// Why:
///  Covers missing directories,
///  duplicate terminal states,
///  ignored active and foreign-branch records and a rejected directory read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await settledPushRecords(c.gitDir, c.branch)).toEqual(c.expected);
/// ```
#[test]
fn settled_push_records_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "settledPushRecords") {
        let input: SettledInput =
            serde_json::from_value(case.input.clone()).expect("the settled-push input parses");
        let temporary = materialize_git_dir(case);
        let actual = settled_push_records(temporary.path(), input.branch.as_str());
        match (&actual, &case.expected) {
            (
                Ok(counts),
                FixtureExpected::Ok {
                    ok,
                },
            ) => {
                let expected_pairs: Vec<(String, u32)> = serde_json::from_value(ok.clone())
                    .expect("expected settled counts parse as pairs");
                let expected_counts: BTreeMap<String, u32> = expected_pairs.into_iter().collect();
                assert_eq!(counts, &expected_counts, "{}", case.name);
            }
            (
                Err(error),
                FixtureExpected::Error {
                    error: expected_error,
                },
            ) => {
                assert!(!error.is_empty(), "{}: error text is not empty", case.name);
                assert!(
                    !expected_error.is_empty(),
                    "{}: captured error text is not empty",
                    case.name
                );
            }
            (
                Ok(_),
                FixtureExpected::Error {
                    ..
                },
            ) => panic!("{}: expected a rejected directory read", case.name),
            (
                Err(error),
                FixtureExpected::Ok {
                    ..
                },
            ) => panic!("{}: expected success, got {error}", case.name),
        }
    }
}
