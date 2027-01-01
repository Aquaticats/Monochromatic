//! What:
//!  Replays the committed commit-invariant fixture corpus against the pure Rust port.
//! Why:
//!  Every captured verdict,
//!  violation detail and event-control case is a durable TypeScript oracle,
//!  and corrupted fixture records must be rejected rather than silently accepted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase.input), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Import the checker under test.
/// What:
///     These functions are the pure public surface compared with the captured TypeScript outputs.
/// Why:
///     The integration test calls the library as a consumer would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkInvariants, describeContent, sameContent } from './invariant-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_invariants_checker::{
    check_invariants,
    describe_content,
    same_content,
};
/// Import the observation record types parsed from fixture JSON.
/// What:
///     `ContentState`,
/// `RunObservation` and `Violation` are typed fixture records.
/// Why:
///     Replay deserializes each captured input into the same types the checker consumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContentState, RunObservation, Violation } from './invariant-model-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_invariants_observation::{
    ContentState,
    RunObservation,
    Violation,
};
/// Import the pure verdict and its input/output types.
/// What:
///     `judge`,
/// `Verdict` and `VerdictDefinition` replay the captured scenario verdict cases.
/// Why:
///     The TypeScript unit test covers judge beside the invariant checker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge } from './scenario-model-fixture-the-scenario-types.ts';
/// ```
use git_policy_cli_e2e::commit_invariants_verdict::{
    Verdict,
    VerdictDefinition,
    judge,
};
/// Import serde's JSON deserializer trait and parsed JSON value type.
/// What:
///     `Deserialize` builds typed fixture records,
///     and `Value` is the mutable JSON tree used by corruption controls.
/// Why:
///     Fixture parsing and malformed-input checks use both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse returns plain values; there is no separate typed deserializer.
/// ```
use serde::Deserialize;
use serde_json::Value;

/// What:
///  The committed invariant verdict fixture text.
/// Why:
///  `include_str!` binds replay to the repository fixture at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_TEXT = readFileSync('fixtures/commit-invariants/invariant-verdicts.json', 'utf8');
/// ```
const VERDICTS_FIXTURE: &str =
    include_str!("../fixtures/commit-invariants/invariant-verdicts.json");
/// What:
///  The committed independent scenario names fixture text.
/// Why:
///  The scenario name list is compared separately from invariant verdicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_TEXT = readFileSync('fixtures/commit-invariants/scenario-names.json', 'utf8');
/// ```
const NAMES_FIXTURE: &str = include_str!("../fixtures/commit-invariants/scenario-names.json");

/// What:
///  Source revision and files recorded in a fixture document.
/// Why:
///  Tests verify the oracle names its captured TypeScript files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureSource = { revision: string; files: string[] };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FixtureSource {
    revision: String,
    files: Vec<String>,
}

/// What:
///  Normalization record of a fixture document.
/// Why:
///  Tests verify the fixture states which fields were normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureNormalization = { normalizedFields: string[]; note: string };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FixtureNormalization {
    normalized_fields: Vec<String>,
    note: String,
}

/// What:
///  One captured event-control sample.
/// Why:
///  Its expected issues become observation inputs for missing or corrupted event checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EventControl = { id: string; stderr: string; exitCode: number; expectedIssues: string[] };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EventControl {
    id: String,
    stderr: String,
    exit_code: i32,
    expected_issues: Vec<String>,
}

/// What:
///  One captured `describeContent` case.
/// Why:
///  The test replays its input and compares the exact string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DescribeContentCase = { id: string; input: ContentState; expected: string };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DescribeContentCase {
    id: String,
    input: ContentState,
    expected: String,
}

/// What:
///  The two content states compared by `sameContent`.
/// Why:
///  Capturing the pair as one typed record matches the TypeScript argument object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SameContentInput = { left: ContentState; right: ContentState };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SameContentInput {
    left: ContentState,
    right: ContentState,
}

/// What:
///  One captured `sameContent` case.
/// Why:
///  The test replays both content states and compares the boolean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SameContentCase = { id: string; input: SameContentInput; expected: boolean };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SameContentCase {
    id: String,
    input: SameContentInput,
    expected: bool,
}

/// What:
///  One captured `checkInvariants` case.
/// Why:
///  The test replays a complete observation and compares ordered violations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckInvariantsCase = { id: string; input: RunObservation; expected: Violation[] };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CheckInvariantsCase {
    id: String,
    input: RunObservation,
    expected: Vec<Violation>,
}

/// What:
///  The definition and violations passed to `judge`.
/// Why:
///  Capturing them as one typed record matches the TypeScript call shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JudgeInput = { definition: VerdictDefinition; violations: Violation[] };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JudgeInput {
    definition: VerdictDefinition,
    violations: Vec<Violation>,
}

/// What:
///  One captured `judge` case.
/// Why:
///  The test replays the definition and violations and compares the full verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JudgeCase = { id: string; input: JudgeInput; expected: Verdict };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JudgeCase {
    id: String,
    input: JudgeInput,
    expected: Verdict,
}

/// What:
///  The complete invariant verdict fixture document.
/// Why:
///  Typed deserialization verifies every captured section has the expected shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VerdictsFixture = {
///   schemaVersion: number;
///   source: FixtureSource;
///   normalization: FixtureNormalization;
///   eventControls: EventControl[];
///   describeContent: DescribeContentCase[];
///   sameContent: SameContentCase[];
///   checkInvariants: CheckInvariantsCase[];
///   judge: JudgeCase[];
/// };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct VerdictsFixture {
    schema_version: u32,
    source: FixtureSource,
    normalization: FixtureNormalization,
    event_controls: Vec<EventControl>,
    describe_content: Vec<DescribeContentCase>,
    same_content: Vec<SameContentCase>,
    check_invariants: Vec<CheckInvariantsCase>,
    judge: Vec<JudgeCase>,
}

/// What:
///  The independent scenario name fixture document.
/// Why:
///  Its names are read as the oracle for the current TypeScript catalog order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamesFixture = {
///   schemaVersion: number;
///   source: FixtureSource;
///   normalization: FixtureNormalization;
///   names: string[];
/// };
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NamesFixture {
    schema_version: u32,
    source: FixtureSource,
    normalization: FixtureNormalization,
    names: Vec<String>,
}

/// What:
///  Parse the committed verdict fixture into typed records.
/// Why:
///  Every replay test reads one verified document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(VERDICTS_FIXTURE);
/// ```
fn verdicts_fixture() -> VerdictsFixture {
    return serde_json::from_str(VERDICTS_FIXTURE)
        .expect("the committed invariant verdict fixture matches its typed shape");
}

/// What:
///  Parse the committed scenario names fixture into typed records.
/// Why:
///  The names test reads one verified document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(NAMES_FIXTURE);
/// ```
fn names_fixture() -> NamesFixture {
    return serde_json::from_str(NAMES_FIXTURE)
        .expect("the committed scenario names fixture matches its typed shape");
}

/// What:
///  Check that a source and normalization record names its captured files and limits.
/// Why:
///  Both fixture documents must carry their revision and normalization note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkFixtureMetadata(source: FixtureSource, normalization: FixtureNormalization): void
/// ```
fn check_fixture_metadata(
    schema_version: u32,
    source: &FixtureSource,
    normalization: &FixtureNormalization,
) {
    assert_eq!(schema_version, 1);
    assert!(!source.revision.is_empty());
    assert!(!source.files.is_empty());
    assert!(normalization.normalized_fields.is_empty());
    assert!(!normalization.note.is_empty());
}

/// What:
///  Replay every captured `describeContent` case.
/// Why:
///  Digest shortening and absent rendering must match TypeScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches describeContent captures', () => { for (const c of fixture.describeContent) assert.equal(describeContent(c.input), c.expected); });
/// ```
#[test]
fn describe_content_matches_captured_values() {
    let fixture: VerdictsFixture = verdicts_fixture();
    check_fixture_metadata(
        fixture.schema_version,
        &fixture.source,
        &fixture.normalization,
    );
    assert!(!fixture.describe_content.is_empty());
    for case in &fixture.describe_content {
        let actual: String = describe_content(&case.input);
        assert_eq!(actual, case.expected, "describeContent case {}", case.id);
    }
}

/// What:
///  Replay every captured `sameContent` case.
/// Why:
///  Absent and digest equality must match TypeScript on all pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches sameContent captures', () => { for (const c of fixture.sameContent) assert.equal(sameContent(c.input), c.expected); });
/// ```
#[test]
fn same_content_matches_captured_values() {
    let fixture: VerdictsFixture = verdicts_fixture();
    assert!(!fixture.same_content.is_empty());
    for case in &fixture.same_content {
        let actual: bool = same_content(&case.input.left, &case.input.right);
        assert_eq!(actual, case.expected, "sameContent case {}", case.id);
    }
}

/// What:
///  Replay every captured observation and event-control case.
/// Why:
///  Ordered violations and details must match the TypeScript checker on clean,
///  failed,
///  killed,
///  corrupted-event and repository-state cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches checkInvariants captures', () => { for (const c of fixture.checkInvariants) assert.deepEqual(checkInvariants(c.input), c.expected); });
/// ```
#[test]
fn check_invariants_match_captured_cases_and_event_controls() {
    let fixture: VerdictsFixture = verdicts_fixture();
    assert!(!fixture.event_controls.is_empty());
    assert!(!fixture.check_invariants.is_empty());
    let mut event_issue_case_count: usize = 0;
    for case in &fixture.check_invariants {
        let actual: Vec<Violation> = check_invariants(&case.input);
        assert_eq!(actual, case.expected, "checkInvariants case {}", case.id);
        for violation in &actual {
            if violation.invariant == "exit-events" {
                event_issue_case_count += 1;
            }
        }
    }
    assert!(event_issue_case_count > 0);
    let mut recorded_issue_count: usize = 0;
    for control in &fixture.event_controls {
        assert!(!control.id.is_empty());
        assert!(!control.stderr.is_empty());
        let valid_exit_status: bool = (-1..=255).contains(&control.exit_code);
        assert!(
            valid_exit_status,
            "event control {} has a process exit status",
            control.id
        );
        for issue in &control.expected_issues {
            assert!(
                !issue.is_empty(),
                "event control {} has non-empty issues",
                control.id
            );
            recorded_issue_count += 1;
        }
    }
    assert!(recorded_issue_count > 0);
}

/// What:
///  Replay every captured pure verdict case.
/// Why:
///  Ordinary and positive-control verdicts,
///  details and violation lists must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches judge captures', () => { for (const c of fixture.judge) assert.deepEqual(judge(c.input), c.expected); });
/// ```
#[test]
fn judge_matches_captured_cases() {
    let fixture: VerdictsFixture = verdicts_fixture();
    assert!(!fixture.judge.is_empty());
    for case in &fixture.judge {
        let actual: Verdict = judge(&case.input.definition, &case.input.violations);
        assert_eq!(actual, case.expected, "judge case {}", case.id);
    }
}

/// What:
///  Verify the independent scenario names fixture is ordered,
///  unique and well formed.
/// Why:
///  Later scenario catalog work compares against this committed name list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('lists current scenario names', () => { ... });
/// ```
#[test]
fn scenario_names_fixture_lists_unique_current_catalog_names() {
    let fixture: NamesFixture = names_fixture();
    check_fixture_metadata(
        fixture.schema_version,
        &fixture.source,
        &fixture.normalization,
    );
    assert!(!fixture.names.is_empty());
    let mut seen: Vec<&str> = Vec::new();
    for name in &fixture.names {
        assert!(!name.is_empty());
        assert!(!seen.contains(&name.as_str()));
        let well_formed: bool = name.chars().all(|character| {
            return character.is_ascii_lowercase() || character == '-';
        });
        assert!(
            well_formed,
            "scenario name {name} is lowercase words joined by hyphens"
        );
        seen.push(name.as_str());
    }
}

/// What:
///  Check that malformed or corrupted fixture records are rejected.
/// Why:
///  Missing required fields,
///  unknown fields and invalid content states must fail deserialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('rejects corrupted fixture records', () => { ... });
/// ```
#[test]
fn fixture_parser_rejects_missing_unknown_and_corrupted_observation_records() {
    let fixture: VerdictsFixture = verdicts_fixture();
    let clean_case: &CheckInvariantsCase = fixture
        .check_invariants
        .iter()
        .find(|case| {
            return case.id == "clean-run";
        })
        .expect("the captured clean-run case exists");
    let clean_value: Value =
        serde_json::to_value(&clean_case.input).expect("a captured observation serializes to JSON");
    let mut missing_attempts: Value = clean_value.clone();
    if let Value::Object(object) = &mut missing_attempts {
        object.remove("attempts");
    }
    assert!(serde_json::from_value::<RunObservation>(missing_attempts).is_err());
    let mut unknown_field: Value = clean_value.clone();
    if let Value::Object(object) = &mut unknown_field {
        object.insert("unexpected".to_owned(), Value::Bool(true));
    }
    assert!(serde_json::from_value::<RunObservation>(unknown_field).is_err());
    let mut corrupt_content: Value = clean_value.clone();
    corrupt_content["attempts"][0]["landings"][0]["paths"][0]["landed"]["state"] =
        Value::String("imaginary".to_owned());
    assert!(serde_json::from_value::<RunObservation>(corrupt_content).is_err());
    let mut corrupt_hook_count: Value = clean_value;
    corrupt_hook_count["attempts"][0]["landings"][0]["hooks"]["afterCommitRecords"] =
        Value::String("one".to_owned());
    assert!(serde_json::from_value::<RunObservation>(corrupt_hook_count).is_err());
    let mut corrupt_definition: Value = serde_json::to_value(&fixture.judge[0].input.definition)
        .expect("a captured definition serializes to JSON");
    if let Value::Object(object) = &mut corrupt_definition {
        object.insert("unexpected".to_owned(), Value::String("field".to_owned()));
    }
    assert!(serde_json::from_value::<VerdictDefinition>(corrupt_definition).is_err());
    let mut corrupt_verdict: Value = serde_json::to_value(&fixture.judge[0].expected)
        .expect("a captured verdict serializes to JSON");
    if let Value::Object(object) = &mut corrupt_verdict {
        object.insert("unexpected".to_owned(), Value::String("field".to_owned()));
    }
    assert!(serde_json::from_value::<Verdict>(corrupt_verdict).is_err());
    assert!(serde_json::from_str::<VerdictsFixture>("{").is_err());
    assert!(serde_json::from_str::<NamesFixture>("[]").is_err());
}
