//! What:
//!  Replays the command,
//!  worktree,
//!  common-entry and pure decision cases against the live observation reader.
//! Why:
//!  The fixture suite compares process outcomes,
//!  filesystem reads and pure decisions with the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runProcess({ command, args, cwd, env });
//! await runBytes({ command, args, cwd, env });
//! ```

/// Import fixture assertion helpers and token resolution.
/// What:
///     `assert_error_matches`,
///     `assert_outcome_matches` and `resolve_input_tokens` compare captured expectations.
/// Why:
///     Command and filesystem error text comes from the captured TypeScript response.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalize(actual)).toEqual(expected);
/// ```
use crate::scenario_live_observations_fixture::{
    assert_error_matches,
    assert_outcome_matches,
    resolve_input_tokens,
};
/// What:
///  `FixtureBytesExpectation`,
///  `FixtureCommonDirectory` and `FixtureProgram` are the captured expectations of a read's bytes,
///  common folder and program,
///  and `LiveReaderFixture` is the whole captured reader case.
///  Its sibling `assert_error_matches` above compares two errors' texts.
/// Why:
///  the command-step check below reads its inputs from these captured case fields and
///  compares each result with the expectation beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FixtureBytesExpectation, FixtureCommonDirectory, FixtureProgram, LiveReaderFixture } from './scenario-live-observations-fixture-cases.ts';
/// ```
use crate::scenario_live_observations_fixture_cases::{
    FixtureBytesExpectation,
    FixtureCommonDirectory,
    FixtureProgram,
    LiveReaderFixture,
};

/// Import the materialized repository handle.
/// What:
///     `TestRepository` supplies the missing executable,
///     root and path normalization.
/// Why:
///     Command and listing cases use its paths and normalize error messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = testRepository;
/// ```
use crate::concurrent_git_read_test_repository::TestRepository;

/// Import the observation boundary repository and read trait.
/// What:
///     `ScenarioRepository` carries paths and environments,
///     and `ObservationRepositoryReads` supplies the method calls.
/// Why:
///     Command and worktree cases run through the live reader trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = observationRepository;
/// ```
use crate::concurrent_observations_repository_reads::{
    ObservationRepositoryReads,
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live reader under test.
/// What:
///     `ScenarioLiveObservationReads` implements the command and filesystem reads.
/// Why:
///     The helper invokes the real reader against the disposable repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveObservationReads(settle);
/// ```
use crate::scenario_live_observations_reader::ScenarioLiveObservationReads;

/// What:
///  Run every command and pure decision case from the fixture against the live reader.
/// Why:
///  These cases pin checked text,
///  settled outcomes,
///  exact bytes,
///  worktree reads,
///  recursive entries,
///  classification and rejection surfacing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCommandCases(fixture, repository, observation, reads);
/// ```
pub(crate) async fn run_command_cases(
    fixture: &LiveReaderFixture,
    repository: &TestRepository,
    observation: &ObservationScenarioRepository,
    reader: &ScenarioLiveObservationReads,
) {
    for test_case in &fixture.cases.git_text {
        let mut variant: ObservationScenarioRepository = observation.clone();
        if test_case.real_git.is_some() {
            variant.real_git = repository.missing_git.clone();
        }
        let args: Vec<String> = test_case
            .args
            .iter()
            .map(|arg| return resolve_input_tokens(arg.as_str(), repository))
            .collect();
        let result = reader.git_text(&variant, args).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = repository.normalize_text(result.expect("Git text read").as_str());
        let expected = test_case
            .expected
            .as_ref()
            .expect("a Git text case has an expectation");
        assert_eq!(&actual, expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.run_process {
        let program = match test_case.program {
            FixtureProgram::RealGit => observation.real_git.as_path(),
            FixtureProgram::MissingGit => repository.missing_git.as_path(),
        };
        let args: Vec<String> = test_case
            .args
            .iter()
            .map(|arg| return resolve_input_tokens(arg.as_str(), repository))
            .collect();
        let result = reader
            .run_process(
                program,
                args,
                observation.worktree.as_path(),
                &observation.real_env,
            )
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("the process settles");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a process case has an expectation");
        assert_outcome_matches(&actual, expected, repository, &test_case.name);
    }

    for test_case in &fixture.cases.run_bytes {
        let args: Vec<String> = test_case
            .args
            .iter()
            .map(|arg| return resolve_input_tokens(arg.as_str(), repository))
            .collect();
        let result = reader
            .run_bytes(
                observation.real_git.as_path(),
                args,
                observation.worktree.as_path(),
                &observation.real_env,
            )
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("the bytes command succeeds");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a bytes case has an expectation");
        assert_eq!(&actual, expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.read_worktree {
        let result = reader
            .read_worktree(observation, test_case.path.as_str())
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("the worktree read succeeds");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a worktree case has an expectation");
        match expected {
            FixtureBytesExpectation::Present {
                bytes,
            } => assert_eq!(
                actual.as_deref(),
                Some(bytes.as_slice()),
                "{}",
                test_case.name
            ),
            FixtureBytesExpectation::Absent => {
                assert!(actual.is_none(), "{}", test_case.name);
            }
        }
    }

    for test_case in &fixture.cases.read_common_entries {
        let path = match test_case.directory {
            FixtureCommonDirectory::Controlled => repository.root.join("common-listing"),
            FixtureCommonDirectory::Missing => repository.root.join("missing-dir"),
            FixtureCommonDirectory::File => repository
                .root
                .join(fixture.controlled_tree.not_a_directory_file.as_str()),
        };
        let result = reader.read_common_entries(path.as_path()).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("common entries read");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a common-entry case has an expectation");
        assert_eq!(&actual, expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.classify_leftovers {
        let actual = reader.classify_leftovers(test_case.entries.as_slice());
        assert_eq!(actual, test_case.expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.rejection_reached_person {
        let actual = reader.rejection_reached_person(
            &test_case.attempt,
            test_case.attempts.as_slice(),
            test_case.auxiliaries.as_slice(),
        );
        assert_eq!(actual, test_case.expected, "{}", test_case.name);
    }
    return;
}
