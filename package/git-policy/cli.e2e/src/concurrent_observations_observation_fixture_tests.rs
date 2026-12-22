//! What:
//!  Captured-fixture controls for complete run observations.
//! Why:
//!  The TypeScript corpus pins the assembled attempts,
//!  auxiliaries,
//!  worktree,
//!  staged,
//!  leftover,
//!  fsck and rejection behavior of one run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) expect(run(testCase)).toEqual(testCase.expected);
//! ```

/// Import deserialization and JSON values for run input records.
/// What:
///     `Deserialize` reads typed checks and expectations and `Value` carries ledger operations.
/// Why:
///     The run input stores ledger operations plus typed checks and expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input = case.input as ObserveRunInput;
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
use crate::concurrent_observations_attempt_fixture::HookChecks;

/// Import fixture loading,
/// replay and result comparison helpers.
/// What:
///     `FixtureReads`,
///     `FixtureDocument`,
///     `CapturedResult`,
///     `assert_fixture_result`,
///     `build_ledger`,
///     `load_fixture` and `materialize_git_dir` run captured cases.
/// Why:
///     Run observation needs rebuilt ledgers and a real disposable Git directory for settled records.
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
    build_ledger,
    load_fixture,
    materialize_git_dir,
};
use crate::concurrent_observations_fixture_reads::FixtureReads;

/// Import the repository boundary record.
/// What:
///     `ScenarioRepository` is cloned so only its Git directory points at the materialized folder.
/// Why:
///     Settled push records read real work directories,
///     while other reads replay captured values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::ScenarioRepository;

/// Import the run observation under test.
/// What:
///     `observe_run` is the module surface of `observation-fixture.ts`.
/// Why:
///     Controls call the real run collector against captured reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeRun } from './observation-fixture.ts';
/// ```
use super::observe_run;
use serde::Deserialize;
use serde_json::Value;

/// What:
///  Typed input for one complete run observation case.
/// Why:
///  The run receipt records ledger operations,
///  hook checks and scenario expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObserveRunInput = { ledger: unknown; checks: HookChecks; expectations: ExpectationObservation[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ObserveRunInput {
    /// Ledger operations to replay in order.
    ledger: Value,
    /// Scenario hook checks.
    checks: HookChecks,
    /// Scenario-specific expectations preserved in the result.
    expectations: Vec<ExpectationObservation>,
}

/// What:
///  The captured plain run case used for the unsettled-work passthrough control.
/// Why:
///  It has no recorded attempts and needs only one changed settlement result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_CASE_NAME = 'observe-run-plain';
/// ```
const PLAIN_CASE_NAME: &str = "observe-run-plain";

/// What:
///  One unsettled work record name used by the passthrough control.
/// Why:
///  The control shows a non-empty settlement result survives into the run observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNSETTLED_RECORD = 'pending/example';
/// ```
const UNSETTLED_RECORD: &str = "pending/example";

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
///  Materialize the case's Git-directory files and return a repository pointing at them.
/// Why:
///  Settled push-record counting reads real directories without touching the committed fixture path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = await materializeGitDir(case);
/// const repository = { ...case.repository, gitDir: temporary.path };
/// ```
fn prepared_repository(case: &FixtureCase) -> (tempfile::TempDir, ScenarioRepository) {
    let temporary: tempfile::TempDir = materialize_git_dir(case);
    let mut repository: ScenarioRepository = case.repository.clone();
    repository.git_dir = temporary.path().to_path_buf();
    return (temporary, repository);
}

/// What:
///  Parse one run case's typed input.
/// Why:
///  The ledger operations stay a JSON value for the ledger builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input = JSON.parse(JSON.stringify(case.input)) as ObserveRunInput;
/// ```
fn parse_input(case: &FixtureCase) -> ObserveRunInput {
    return serde_json::from_value(case.input.clone()).expect("the run-observation input parses");
}

/// What:
///  Replay every captured `observeRun` case.
/// Why:
///  Covers full success,
///  a plain run and rejected settlement,
///  notice and history reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await observeRun(c.input, c.repository)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn observe_run_cases_match_captured_reference() {
    let document: FixtureDocument = load_fixture();
    for case in cases_for(&document, "observeRun") {
        let input: ObserveRunInput = parse_input(case);
        let reads: FixtureReads = FixtureReads::new(case.reads.clone());
        let (_temporary, repository) = prepared_repository(case);
        let mut ledger = build_ledger(&input.ledger);
        let actual = observe_run(
            &reads,
            &repository,
            &mut ledger,
            &input.checks,
            input.expectations.as_slice(),
        )
        .await;
        assert_fixture_result(actual, &case.expected, case.name.as_str());
    }
}

/// What:
///  Exercise non-empty unsettled-work passthrough with deterministic captured inputs.
/// Why:
///  The captured plain case settles all work;
///  this control keeps the settlement result branch covered without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observation = await observeRun(plainInput, readsWithUnsettled);
/// expect(observation.unsettledWork).toEqual(['pending/example']);
/// ```
#[tokio::test]
async fn unsettled_work_passes_through_from_settlement() {
    let document: FixtureDocument = load_fixture();
    let case: &FixtureCase = document
        .cases
        .iter()
        .find(|candidate| return candidate.name.as_str() == PLAIN_CASE_NAME)
        .expect("the plain observation case exists");
    let input: ObserveRunInput = parse_input(case);
    let mut fixture_reads: FixtureReads = FixtureReads::new(case.reads.clone());
    let outstanding: Vec<String> = vec![String::from(UNSETTLED_RECORD)];
    fixture_reads.reads_mut().settle_service_work = Some(CapturedResult::Ok {
        ok: outstanding.clone(),
    });
    let (_temporary, repository) = prepared_repository(case);
    let mut ledger = build_ledger(&input.ledger);
    let actual = observe_run(
        &fixture_reads,
        &repository,
        &mut ledger,
        &input.checks,
        input.expectations.as_slice(),
    )
    .await
    .expect("the unsettled-work control observation succeeds");
    assert_eq!(
        actual.unsettled_work, outstanding,
        "unsettled work passthrough"
    );
}
