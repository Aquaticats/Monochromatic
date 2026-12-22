//! What:
//!  Captured-fixture controls for the workload index and replay degradation port.
//! Why:
//!  The cases pin repository options,
//!  seeded decisions,
//!  worktree bytes,
//!  ledger records,
//!  invocations,
//!  expectations,
//!  rejections and digests against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixtures/workload-index-and-degradation/workload-index-and-degradation.json
//! ```

/// Import the shared fixture and disposal helpers.
/// What:
///     `fixture`,
/// `expected_repository_options`,
/// `run_case`,
/// `normalized_ledger` and `check_files`
///     build the disposable repository and compare normalized records.
/// Why:
///     Every control uses the same concrete repository layout and normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, runCase, normalizedLedger, checkFiles } from './test-support';
/// ```
use super::test_support::{
    check_files,
    expected_repository_options,
    fixture,
    normalized_ledger,
    run_case,
};
/// Import the workload digest builder.
/// What:
///     `workload_digest` canonicalizes the finished attempt records for comparison.
/// Why:
///     Accepted cases pin the digest the live suite report also names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workloadDigest(ledger.snapshot().attempts)
/// ```
use crate::concurrent_report_ledger::workload_digest;
/// Import the repository options record.
/// What:
///     `RepositoryOptions` is the record the public option function returns.
/// Why:
///     The option control compares the returned record field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryOptions = { worktree; hooks; hookEvents; seedFiles; ... };
/// ```
use crate::concurrent_repository_model::RepositoryOptions;
/// Import the seeded source and derivation helper.
/// What:
///     `SeededRandom` and `derive_seed_from_number` rebuild the scenario and repository forks.
/// Why:
///     Captured rows name the exact seeds their options were generated from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const random = createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` }));
/// ```
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};

/// What:
///  The Git version the captured TypeScript references ran against.
/// Why:
///  Scenario seed derivation includes the Git version text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitVersion = '2.56.1';
/// ```
const CAPTURED_GIT_VERSION: &str = "2.56.1";

/// What:
///  Check the fixture names its source and declared normalization.
/// Why:
///  The oracle names the captured revision and the fields it normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.revision).toBe('63a2f3e1edf08e978d3cb8f015de90bc5863381d');
/// ```
#[test]
fn fixture_names_its_capture_source_and_normalization() {
    let document = fixture();
    assert_eq!(document.schema_version, 1);
    assert_eq!(
        document.source.revision,
        "63a2f3e1edf08e978d3cb8f015de90bc5863381d"
    );
    assert!(!document.source.files.is_empty());
    assert!(!document.normalization.normalized_fields.is_empty());
    assert!(!document.normalization.note.is_empty());
}

/// What:
///  Verify every captured repository option row.
/// Why:
///  The exact scenario seed,
///  repository fork seed and complete options must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of fixture.repositoryOptions) expect(actual).toEqual(row.options);
/// ```
#[test]
fn repository_options_match_captured_cases() {
    let document = fixture();
    for case in &document.repository_options {
        let expected_scenario_seed: u32 = derive_seed_from_number(
            f64::from(case.seed),
            format!("{}@{CAPTURED_GIT_VERSION}", case.scenario),
        );
        assert_eq!(
            expected_scenario_seed, case.scenario_seed,
            "{} seed {} scenario seed",
            case.scenario, case.seed
        );
        let scenario_random: SeededRandom = SeededRandom::new(case.scenario_seed);
        let mut repository_random: SeededRandom = scenario_random.fork("repository");
        assert_eq!(
            repository_random.seed_u32(),
            case.repository_seed,
            "{} seed {} repository seed",
            case.scenario,
            case.seed
        );
        let actual: RepositoryOptions = crate::workload_index_and_degradation::repository_options(
            case.scenario.as_str(),
            &mut repository_random,
        )
        .expect("a captured scenario name builds options");
        let expected: RepositoryOptions =
            expected_repository_options(&case.options).expect("the captured options convert");
        assert_eq!(
            actual, expected,
            "{} seed {} options",
            case.scenario, case.seed
        );
    }
}

/// What:
///  Verify every captured workload case for decisions,
///  files,
///  ledger,
///  invocations,
///  expectations,
///  digests and rejections.
/// Why:
///  The cases pin all three scenarios on accepted and rejected paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const workCase of fixture.workloads) expect(await run(workCase)).toEqual(workCase);
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn workload_cases_match_captured_cases() {
    let document = fixture();
    for case in &document.workloads {
        let label: String = format!("{} seed {} mode {}", case.scenario, case.seed, case.mode);
        check_case_decisions(case, label.as_str());
        let run = run_case(case)
            .await
            .expect("the case stand-in mode is known");
        assert_eq!(
            normalized_ledger(&run.ledger),
            case.ledger,
            "{label} ledger"
        );
        if let Err(error) = check_files(run.root.path(), case.files.as_slice()) {
            panic!("{label}: {error}");
        }
        match &case.error {
            Some(expected_error) => {
                let message: String = match run.result {
                    Ok(_unexpected) => panic!("{label} must reject"),
                    Err(message) => message,
                };
                let root = run.root.path();
                let root_text: String = root.to_string_lossy().into_owned();
                let normalized: String = message
                    .split(root_text.as_str())
                    .collect::<Vec<&str>>()
                    .join("<root>");
                assert_eq!(
                    normalized, expected_error.message,
                    "{label} rejection message"
                );
                assert_eq!(
                    expected_error.name, "FixtureCommandError",
                    "{label} rejection name"
                );
                assert!(
                    case.expectations.is_none(),
                    "{label} rejected case has no expectations"
                );
            }
            None => {
                let actual = run.result.as_ref().expect("an accepted case succeeds");
                let expected = case
                    .expectations
                    .as_ref()
                    .expect("an accepted case records expectations");
                assert_eq!(actual, expected, "{label} expectations");
                let expected_digest = case
                    .workload_digest
                    .as_ref()
                    .expect("an accepted case records a digest");
                assert_eq!(
                    workload_digest(run.ledger.attempts.as_slice()),
                    *expected_digest,
                    "{label} digest"
                );
                let mut expected_invocations = case.invocations.clone();
                expected_invocations.sort();
                assert_eq!(
                    run.process.normalized_invocations(run.root.path()),
                    expected_invocations,
                    "{label} invocations"
                );
            }
        }
    }
}

/// What:
///  Check captured decisions agree with the case ledger.
/// Why:
///  A fixture row must preserve the seeded schedule and worker count its ledger shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(decisions.interleave.length).toBe(8);
/// ```
fn check_case_decisions(
    case: &crate::workload_index_and_degradation_reference_fixtures::FixtureWorkloadCase,
    label: &str,
) {
    if !case.decisions.staged_paths.is_empty() {
        let expected_staged: Vec<String> = case
            .decisions
            .interleave
            .iter()
            .filter(|step| return step.actor == 1)
            .map(|step| return case.decisions.staged_paths[step.position].clone())
            .collect();
        assert_eq!(case.ledger.staged, expected_staged, "{label} staged order");
    }
    if let Some(worker_count) = case.decisions.worker_count {
        assert_eq!(
            case.decisions.offsets.len(),
            worker_count as usize,
            "{label} offset count"
        );
        if case.error.is_none() {
            assert_eq!(
                case.ledger.attempts.len(),
                worker_count as usize,
                "{label} attempt count"
            );
        }
    }
}
