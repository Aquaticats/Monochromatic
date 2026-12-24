//! What:
//!  Replays every captured read case against the live observation reader.
//! Why:
//!  The fixture suite compares real Git,
//!  process and filesystem evidence with the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of cases.treeBytes) { await treeBytes(...); }
//! ```

/// Import the fixture document and case records.
/// What:
///     `FixtureWorktree`,
///     `FixtureBytesExpectation` and the other enums name captured case variants.
/// Why:
///     Each group branches on its typed captured case shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (testCase.worktree) { ... }
/// ```
use crate::scenario_live_observations_fixture::{
    assert_error_matches,
    resolve_input_tokens,
};
/// What:
///  `FixtureBytesExpectation`,
///  `FixtureMergeExpectation` and `FixtureWorktree` are the captured expectations of a read's bytes,
///  a merge and the worktree choice,
///  and `LiveReaderFixture` is the whole captured reader case.
///  Its sibling `resolve_input_tokens` above replaces symbolic input names in a case.
/// Why:
///  the read-step check below switches on the case's worktree and compares each read with the expectation beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FixtureBytesExpectation, FixtureMergeExpectation, FixtureWorktree, LiveReaderFixture } from './scenario-live-observations-fixture-cases.ts';
/// ```
use crate::scenario_live_observations_fixture_cases::{
    FixtureBytesExpectation,
    FixtureMergeExpectation,
    FixtureWorktree,
    LiveReaderFixture,
};

/// Import the materialized repository handle.
/// What:
///     `TestRepository` supplies the disposable worktrees,
///     missing executable and symbolic commit map.
/// Why:
///     Cases resolve symbolic commits and normalize captured error messages through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = testRepository;
/// ```
use crate::concurrent_git_read_test_repository::TestRepository;

/// Import the observation boundary records.
/// What:
///     `HistoryCommit`,
///     `MergeOutcome` and `ScenarioRepository` are the live reader's boundary types.
/// Why:
///     Changed-path inputs and converted repository variants use those records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = { oid, parent, message };
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit as ObservationHistoryCommit,
    MergeOutcome as ObservationMergeOutcome,
    ObservationRepositoryReads,
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live reader under test.
/// What:
///     `ScenarioLiveObservationReads` implements every observation repository read.
/// Why:
///     The helper invokes the real reader against the disposable repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveObservationReads(settle);
/// ```
use crate::scenario_live_observations_reader::ScenarioLiveObservationReads;

/// What:
///  Run every read-group case from the fixture against the live reader.
/// Why:
///  One materialized repository covers history,
///  trees,
///  ancestry,
///  paths,
///  chains,
///  merges,
///  processes,
///  bytes,
///  worktree,
///  common entries and pure decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runReadCases(fixture, repository, observation, reads);
/// ```
pub(crate) async fn run_read_cases(
    fixture: &LiveReaderFixture,
    repository: &TestRepository,
    observation: &ObservationScenarioRepository,
    reader: &ScenarioLiveObservationReads,
) {
    for test_case in &fixture.cases.read_history {
        let mut variant: ObservationScenarioRepository = observation.clone();
        variant.worktree = match test_case.worktree {
            FixtureWorktree::Main => repository.worktree.clone(),
            FixtureWorktree::Empty => repository.empty_worktree.clone(),
            FixtureWorktree::NotRepo => repository.not_repo.clone(),
        };
        if test_case.real_git.is_some() {
            variant.real_git = repository.missing_git.clone();
        }
        let result = reader.read_history(&variant).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let expected = test_case
            .expected
            .as_ref()
            .expect("a history case has an expectation");
        let actual = result.expect("the history read succeeds");
        let mut rows: Vec<(String, Option<String>, String)> = Vec::new();
        for commit in actual {
            rows.push((
                repository.normalize_text(commit.oid.as_str()),
                commit
                    .parent
                    .map(|parent| return repository.normalize_text(parent.as_str())),
                commit.message,
            ));
        }
        let expected_rows: Vec<(String, Option<String>, String)> = expected
            .iter()
            .map(|commit| {
                return (
                    commit.oid.clone(),
                    commit.parent.clone(),
                    commit.message.clone(),
                );
            })
            .collect();
        assert_eq!(rows, expected_rows, "{}", test_case.name);
    }

    let history = reader
        .read_history(observation)
        .await
        .expect("the main history reads for changed-path cases");

    for test_case in &fixture.cases.tree_bytes {
        let mut variant: ObservationScenarioRepository = observation.clone();
        if test_case.real_git.is_some() {
            variant.real_git = repository.missing_git.clone();
        }
        let commit = resolve_input_tokens(test_case.commit.as_str(), repository);
        let result = reader
            .tree_bytes(&variant, commit.as_str(), test_case.path.as_str())
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("the tree read succeeds");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a tree case has an expectation");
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

    for test_case in &fixture.cases.is_ancestor {
        let mut variant: ObservationScenarioRepository = observation.clone();
        if test_case.real_git.is_some() {
            variant.real_git = repository.missing_git.clone();
        }
        let git_dir = test_case
            .git_dir
            .as_ref()
            .map(|_| return variant.remote.clone());
        let oid = resolve_input_tokens(test_case.oid.as_str(), repository);
        let result = reader
            .is_ancestor(
                &variant,
                git_dir.as_deref(),
                oid.as_str(),
                test_case.reference.as_str(),
            )
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        assert_eq!(
            result.expect("the ancestry read succeeds"),
            test_case
                .expected
                .expect("an ancestry case has an expectation"),
            "{}",
            test_case.name
        );
    }

    for test_case in &fixture.cases.changed_paths {
        let oid = resolve_input_tokens(test_case.commit.as_str(), repository);
        let commit: ObservationHistoryCommit =
            match history.iter().find(|item| return item.oid == oid) {
                Some(found) => found.clone(),
                None => ObservationHistoryCommit {
                    oid,
                    parent: None,
                    message: String::new(),
                },
            };
        let result = reader.changed_paths(observation, &commit).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual = result.expect("changed paths read");
        let expected = test_case
            .expected
            .as_ref()
            .expect("a changed-paths case has an expectation");
        assert_eq!(&actual, expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.first_parent_chain {
        let newest = resolve_input_tokens(test_case.newest.as_str(), repository);
        let oldest = resolve_input_tokens(test_case.oldest.as_str(), repository);
        let result = reader
            .first_parent_chain(observation, newest.as_str(), oldest.as_str())
            .await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let actual: Vec<String> = result
            .expect("first parent chain reads")
            .into_iter()
            .map(|oid| return repository.normalize_text(oid.as_str()))
            .collect();
        let expected = test_case
            .expected
            .as_ref()
            .expect("a chain case has an expectation");
        assert_eq!(&actual, expected, "{}", test_case.name);
    }

    for test_case in &fixture.cases.merge_onto {
        let outcome = reader
            .merge_onto(
                observation,
                test_case.current.as_slice(),
                test_case.base.as_slice(),
                test_case.other.as_slice(),
            )
            .await
            .expect("the merge read succeeds");
        match (&test_case.expected, outcome) {
            (
                FixtureMergeExpectation::Merged {
                    bytes: expected,
                },
                ObservationMergeOutcome::Merged {
                    bytes: actual,
                },
            ) => assert_eq!(&actual, expected, "{}", test_case.name),
            (FixtureMergeExpectation::Conflict, ObservationMergeOutcome::Conflict) => {}
            (expected, actual) => panic!(
                "{}: expected {expected:?} but got {actual:?}",
                test_case.name
            ),
        }
    }

    return;
}
