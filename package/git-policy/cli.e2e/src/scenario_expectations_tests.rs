//! What:
//!  Captured-fixture and state-transition controls for the scenario amend expectation.
//! Why:
//!  Real Git repositories rebuilt from the TypeScript corpus verify token lookup,
//!  base parent reads,
//!  ancestry,
//!  changed paths,
//!  landed bytes and rejection propagation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe(amendLandedSafely.name)
//! ```

/// Import the fixture loader and typed expectations.
/// What:
///     `load_fixture` reads the committed TypeScript corpus and
///     `FixtureExpected` distinguishes verdicts from rejections.
/// Why:
///     Every captured case is compared against its exact expected result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture } from './scenario-expectations-fixture.ts';
/// ```
use self::test_fixture::{
    FixtureExpected,
    load_fixture,
};

/// Import the disposable repository materializer.
/// What:
///     `materialize_scenario` builds one real Git repository from a case recipe.
/// Why:
///     The non-pure amend expectation must be checked with real commands in throwaway folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { materializeScenario } from './scenario-expectations-repository.ts';
/// ```
use self::test_repository::materialize_scenario;

/// Import the real-Git observation read stand-in.
/// What:
///     `ScenarioExpectationRealGitReads` implements the four reads the expectation uses.
/// Why:
///     The test exercises the public live-repository entry over real Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScenarioExpectationRealGitReads } from './scenario-expectations-reads.ts';
/// ```
use self::test_reads::ScenarioExpectationRealGitReads;
use crate::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;

/// Import the expectation entry under test.
/// What:
///     `amend_landed_safely` takes the live scenario repository and a read boundary.
/// Why:
///     Tests call the same public function workloads call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { amendLandedSafely } from './scenario-expectation-fixture.ts';
/// ```
use super::amend_landed_safely;

/// The captured operation name every fixture case carries.
/// What:
///     `AMEND_LANDED_SAFELY_OPERATION` names the single operation this corpus covers.
/// Why:
///     A row for another operation would silently skip this test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'amendLandedSafely'
/// ```
const AMEND_LANDED_SAFELY_OPERATION: &str = "amendLandedSafely";

/// The fixture schema version this loader understands.
/// What:
///     `FIXTURE_SCHEMA_VERSION` is the corpus version written beside the cases.
/// Why:
///     A changed fixture shape must fail this control before expected values are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_SCHEMA_VERSION = 1;
/// ```
const FIXTURE_SCHEMA_VERSION: u32 = 1;

/// Check the fixture metadata names the TypeScript source and normalization limits.
/// What:
///     The control reads every metadata field so the corpus stays a self-describing oracle.
/// Why:
///     A capture without a source revision or normalization statement is not a durable reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.revision).toBeTruthy()
/// ```
#[test]
fn scenario_expectations_fixture_records_capture_metadata() {
    let document = load_fixture();
    assert_eq!(
        document.schema_version, FIXTURE_SCHEMA_VERSION,
        "fixture schema version"
    );
    assert!(!document.source.revision.is_empty(), "source revision");
    assert!(
        document
            .source
            .files
            .iter()
            .any(|path| return path.ends_with("scenario-expectation-fixture.ts")),
        "source names the expectation module"
    );
    assert!(!document.source.node.is_empty(), "Node version");
    assert!(!document.source.git.is_empty(), "Git version");
    assert!(
        !document.normalization.fields.is_empty(),
        "normalization names its fields"
    );
    assert!(!document.normalization.note.is_empty(), "normalization note");
}

/// Replay every captured amend expectation case against its disposable repository.
/// What:
///     Each case materializes its recipe,
///     resolves symbolic commits,
///     calls the public entry and compares the verdict or rejection.
/// Why:
///     The TypeScript capture is the durable oracle for every read branch and failure detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) expect(await amendLandedSafely(...)).toEqual(c.expected);
/// ```
#[tokio::test]
async fn scenario_expectations_cases_match_captured_fixture() {
    let document = load_fixture();
    assert!(!document.cases.is_empty(), "fixture holds cases");
    let reads: ScenarioExpectationRealGitReads = ScenarioExpectationRealGitReads;
    for case in &document.cases {
        assert_eq!(
            case.operation.as_str(),
            AMEND_LANDED_SAFELY_OPERATION,
            "{} operation",
            case.name
        );
        let materialized = materialize_scenario(case).await;
        let mut amend = case.input.amend.clone();
        amend.head_before = materialized.resolve_commit(amend.head_before.as_str());
        let requested_base: String =
            materialized.resolve_commit(case.input.requested_base.as_str());
        let result = amend_landed_safely(
            &reads,
            &materialized.live,
            &amend,
            requested_base.as_str(),
        )
        .await;
        match (&case.expected, &result) {
            (
                FixtureExpected::Verdict(expected_verdict),
                Ok(actual),
            ) => {
                assert_eq!(actual.name, expected_verdict.name, "{} name", case.name);
                assert_eq!(actual.holds, expected_verdict.holds, "{} holds", case.name);
                let normalized_detail: String = materialized.normalize_text(actual.detail.as_str());
                assert_eq!(
                    normalize_git_not_a_repository_sentence(normalized_detail.as_str()),
                    normalize_git_not_a_repository_sentence(expected_verdict.detail.as_str()),
                    "{} detail",
                    case.name
                );
            }
            (
                FixtureExpected::Error(expected_error),
                Err(message),
            ) => {
                let normalized: String = materialized.normalize_text(message.as_str());
                assert_eq!(
                    normalize_git_not_a_repository_sentence(normalized.as_str()),
                    normalize_git_not_a_repository_sentence(expected_error.error.as_str()),
                    "{} error",
                    case.name
                );
            }
            (
                FixtureExpected::Verdict(expected_verdict),
                Err(message),
            ) => {
                panic!(
                    "{} expected holds {} but rejected: {message}",
                    case.name, expected_verdict.holds
                );
            }
            (
                FixtureExpected::Error(expected_error),
                Ok(actual),
            ) => {
                panic!(
                    "{} expected rejection {} but returned holds {} detail {}",
                    case.name, expected_error.error, actual.holds, actual.detail
                );
            }
        }
    }
}

/// Import the sibling fixture and repository support modules.
/// What:
///     The path attributes place the test-only helper files beside this test module.
/// Why:
///     Each helper stays under the three-hundred-line budget and out of production builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only helper modules
/// ```
#[path = "scenario_expectations_test_fixture.rs"]
mod test_fixture;
/// Import the disposable repository materializer helper.
/// What:
///     It builds real Git history from captured recipes.
/// Why:
///     State-transition controls must use real commands in throwaway repositories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fixture repository builder
/// ```
#[path = "scenario_expectations_test_repository.rs"]
mod test_repository;
/// Import the real-Git observation read helper.
/// What:
///     It delegates the four amend reads to the existing Git read ports.
/// Why:
///     The test needs a read boundary over real Git without duplicating live observations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // minimal ObservationRepositoryReads over real Git
/// ```
#[path = "scenario_expectations_test_reads.rs"]
mod test_reads;
