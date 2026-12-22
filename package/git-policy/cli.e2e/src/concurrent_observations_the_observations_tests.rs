//! What:
//!  Captured-fixture controls for leftover,
//!  staged and amended-published observations.
//! Why:
//!  The committed TypeScript corpus pins accepted and rejected behavior for all three checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) expect(run(testCase)).toEqual(testCase.expected);
//! ```

/// Import ordered maps and deserialization for operation inputs.
/// What:
///     `BTreeMap` holds replaced path contents and `Deserialize` reads typed inputs.
/// Why:
///     Each fixture case stores its operation arguments as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedInput = { stagedByHarness: string[]; replaced: Map<string, ContentState[]> };
/// ```
use std::collections::BTreeMap;

/// Import the shared observation content record and ledger attempt record.
/// What:
///     `ContentState` and `AttemptRecord` are deserialized from captured inputs.
/// Why:
///     Operation inputs reuse the existing model records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState } from './invariant-model-fixture.ts';
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::commit_invariants_observation::ContentState as ObservationContentState;
use crate::concurrent_report_ledger_model::AttemptRecord;

/// Import the typed fixture loader and replay reader.
/// What:
///     `FixtureReads`,
///     `assert_fixture_result`,
///     `load_fixture` and `map_key` replay captured reads and compare expected values.
/// Why:
///     Tests call the real observation modules with captured external reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture } from './fixture-cases.ts';
/// ```
use crate::concurrent_observations_fixture_cases::{
    FixtureDocument,
    assert_fixture_result,
    load_fixture,
};
use crate::concurrent_observations_fixture_reads::FixtureReads;

/// Import the repository history record.
/// What:
///     `HistoryCommit` is deserialized into amended-published inputs.
/// Why:
///     The check reads commit oid,
///     first parent and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::HistoryCommit;

/// Import the observation functions under test.
/// What:
///     The three functions from `observation-fixture-the-observations.ts` are the module surface.
/// Why:
///     Controls run each function directly against captured reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findAmendedPublished, findLeftovers, findStagedDifferences } from './observation-fixture-the-observations.ts';
/// ```
use super::{
    find_amended_published,
    find_leftovers,
    find_staged_differences,
};
use serde::Deserialize;

/// What:
///  Typed input for one staged-difference fixture case.
/// Why:
///  The operation receives harness staging paths and replaced content states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedInput = { stagedByHarness: string[]; replaced: Map<string, ContentState[]> };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StagedInput {
    /// Paths deliberately left staged by the harness.
    staged_by_harness: Vec<String>,
    /// Contents landed commits replaced per path.
    replaced: BTreeMap<String, Vec<ObservationContentState>>,
}

/// What:
///  Typed input for one amended-published fixture case.
/// Why:
///  The operation receives recorded attempts and local-branch history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AmendedInput = { attempts: AttemptRecord[]; history: HistoryCommit[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AmendedInput {
    /// Recorded attempts.
    attempts: Vec<AttemptRecord>,
    /// Local-branch history.
    history: Vec<HistoryCommit>,
}

/// What:
///  Select one operation's captured cases.
/// Why:
///  Every operation test iterates only its own cases and requires at least one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases.filter(c => c.operation === operation)
/// ```
fn cases_for<'document>(
    document: &'document FixtureDocument,
    operation: &str,
) -> Vec<&'document crate::concurrent_observations_fixture_cases::FixtureCase> {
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
///  Replay every captured `findLeftovers` case.
/// Why:
///  Covers kept-reference exclusion,
///  every leftover root class,
///  object entry exclusion and both rejection paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await findLeftovers(c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn find_leftovers_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "findLeftovers") {
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = find_leftovers(&reads, &case.repository).await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Replay every captured `findStagedDifferences` case.
/// Why:
///  Covers modification,
///  addition,
///  deletion,
///  harness staging,
///  landed-content reverts and a Git rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await findStagedDifferences(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn find_staged_differences_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "findStagedDifferences") {
        let input: StagedInput =
            serde_json::from_value(case.input.clone()).expect("the staged-difference input parses");
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = find_staged_differences(
            &reads,
            &case.repository,
            input.staged_by_harness.as_slice(),
            &input.replaced,
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Replay every captured `findAmendedPublished` case.
/// Why:
///  Covers published and unpublished amends,
///  mode and exit filters and a process-start rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await findAmendedPublished(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn find_amended_published_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "findAmendedPublished") {
        let input: AmendedInput =
            serde_json::from_value(case.input.clone()).expect("the amended-published input parses");
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let actual = find_amended_published(
            &reads,
            &case.repository,
            input.attempts.as_slice(),
            input.history.as_slice(),
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}
