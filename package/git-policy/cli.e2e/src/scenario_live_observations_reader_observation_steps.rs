//! What:
//!  Replays the notice,
//!  leftover rejection and complete run observation cases against the live reader.
//! Why:
//!  Those cases prove the reader records useful repository evidence and rejects incomplete reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await showPushNotices({ repository, ledger });
//! await observeRun({ repository, ledger, checks, expectations: [] });
//! ```

/// Import filesystem operations and paths for fixture setup.
/// What:
///     `fs` creates the notice,
///     staged and leftover files,
///     and `Path` names paths removed after cases.
/// Why:
///     Notice and repository state are prepared on the disposable materialized repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
/// ```
use std::{
    fs,
    path::Path,
};

/// Import assertion helpers and fixture records.
/// What:
///     The helpers normalize captured errors and auxiliary outcomes.
/// Why:
///     Notice and run observation cases compare with the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalize(actual)).toEqual(expected);
/// ```
use crate::scenario_live_observations_fixture::{
    assert_error_matches,
    normalize_auxiliary,
};
/// What:
///  `LiveReaderFixture` is one captured live-reader case:
///  the worktree choice,
///  the inputs and the expected result.
///  Its sibling `normalize_auxiliary` above normalizes one finished auxiliary command
///  before comparison.
/// Why:
///  the observation check below reads its captured case from this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testCase: LiveReaderFixture = ...;
/// ```
use crate::scenario_live_observations_fixture_cases::LiveReaderFixture;

/// Import the materialized repository handle.
/// What:
///     `TestRepository` carries the symbolic commit map and normalization logic.
/// Why:
///     The run observation setup names commits and the assertions normalize paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = testRepository;
/// ```
use crate::concurrent_git_read_test_repository::TestRepository;

/// Import the observation function and boundary repository.
/// What:
///     `observe_run` and `ScenarioRepository` assemble and address the complete observation.
/// Why:
///     The fixture compares a complete run observation from the live reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await observeRun({ repository, ledger, checks, expectations: [] });
/// ```
use crate::concurrent_observations_observation_fixture::observe_run;
/// What:
///  `HookChecks` is the three observation flags observation checks against the run:
///  editor trailer,
///  after-commit records and signature.
///  Its sibling `observe_run` above is the function that takes them.
/// Why:
///  the observation check below builds these three flags from its captured case and
///  hands them to the observation function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hooks = { editorTrailer: false, afterCommitRecords: false, signature: false };
/// ```
use crate::concurrent_observations_attempt_fixture_the_attempt_parts::HookChecks;
/// What:
///  `ObservationRepositoryReads` is the trait of the real Git reads observation needs,
///  and `ScenarioRepository` is its view of the repository being read,
///  aliased `ObservationScenarioRepository` because the live model also names a repository type.
///  Its sibling `observe_run` above is the function generic over that trait.
/// Why:
///  the observation check below implements the read trait over the live reader and
///  builds that repository view from the materialized one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservationRepositoryReads, ScenarioRepository } from './concurrent-observations-repository-reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    ObservationRepositoryReads,
    ScenarioRepository as ObservationScenarioRepository,
};

/// Import the live ledger and its records.
/// What:
///     `createLedger` creates the interactive notice ledger,
///     and `CapturedPath`/`CapturedBytes` seed the run ledger.
/// Why:
///     Notice and run observation cases mutate the same ledger model the harness uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ledger.recordWorktree({ path: 'a.txt', bytes: Buffer.from('second\n') });
/// ledger.recordStaged({ path: 'staged.txt', staged: true });
/// ```
use crate::concurrent_report_ledger::create_ledger;
/// What:
///  `CapturedBytes` is a captured byte column and `CapturedPath` a captured path column of one fixture input,
///  and `AuxiliaryRecord` is the ledger's record of one finished auxiliary command.
///  Its sibling `create_ledger` above builds the mutable ledger they are recorded into.
/// Why:
///  the observation cases below seed a run ledger with these captured columns and
///  compare the finished auxiliary records with the captured expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ledger.recordWorktree({ path: 'a.txt', bytes: Buffer.from('second\n') });
/// ```
use crate::concurrent_report_ledger_model::{
    AuxiliaryRecord,
    CapturedBytes,
    CapturedPath,
};

/// Import the live reader under test.
/// What:
///     `ScenarioLiveObservationReads` implements every observation repository read.
/// Why:
///     Notice and observe-run cases invoke the live reader against real files and Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = new LiveObservationReads(settle);
/// ```
use crate::scenario_live_observations_reader::ScenarioLiveObservationReads;

/// What:
///  Remove a file or directory if it exists.
/// Why:
///  Notice cases reset their directory state and the final cleanup leaves no fixture residue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(path, { recursive: true, force: true });
/// ```
fn remove_path(path: &Path) -> std::io::Result<()> {
    return match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
}

/// What:
///  Place the notice directory in the state one captured case names.
/// Why:
///  Absent,
///  empty,
///  notice-present and regular-file notice paths each reach a different branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(notices, { recursive: true, force: true });
/// if (state === 'empty') mkdirSync(notices);
/// if (state === 'one-notice') { mkdirSync(notices); writeFileSync(...); }
/// if (state === 'notice-is-file') writeFileSync(notices, 'not a directory\n');
/// ```
fn set_notice_state(
    observation: &ObservationScenarioRepository,
    state: &str,
) -> std::io::Result<()> {
    let notices: std::path::PathBuf = observation
        .git_dir
        .join("monochromatic-git-policy-cli")
        .join("notices");
    remove_path(notices.as_path())?;
    if state == "empty" {
        fs::create_dir_all(notices.as_path())?;
    } else if state == "one-notice" {
        fs::create_dir_all(notices.as_path())?;
        fs::write(notices.join("push-failed.txt"), "failed\n")?;
    } else if state == "notice-is-file" {
        if let Some(parent) = notices.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(notices.as_path(), "not a directory\n")?;
    }
    return Ok(());
}

/// What:
///  Stage the fixture file and create the leftover references and lock.
/// Why:
///  The captured run observation carries staged,
///  leftover and worktree evidence from this repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repository.worktree, 'staged.txt'), 'staged\n');
/// await git add -- staged.txt;
/// write refs/cli-git/abandoned and refs/cli-git/kept/held;
/// writeFileSync(join(repository.gitDir, 'index.lock'), '');
/// ```
async fn prepare_observe_repository(
    repository: &TestRepository,
    observation: &ObservationScenarioRepository,
    reader: &ScenarioLiveObservationReads,
) -> Result<(), String> {
    fs::write(
        observation.worktree.join("staged.txt").as_path(),
        "staged\n",
    )
    .map_err(|error| return error.to_string())?;
    let add_args: Vec<String> = vec![
        String::from("add"),
        String::from("--"),
        String::from("staged.txt"),
    ];
    let staged = reader
        .run_process(
            observation.real_git.as_path(),
            add_args,
            observation.worktree.as_path(),
            &observation.real_env,
        )
        .await?;
    if staged.exit_code != 0.0 {
        return Err(format!("git add staged.txt exited {}", staged.exit_code));
    }
    let root_oid: &String = repository
        .commits
        .get("root")
        .expect("the repository has a root commit");
    let second_oid: &String = repository
        .commits
        .get("second")
        .expect("the repository has a second commit");
    let refs: std::path::PathBuf = observation.git_dir.join("refs").join("cli-git");
    let kept: std::path::PathBuf = refs.join("kept");
    fs::create_dir_all(kept.as_path()).map_err(|error| return error.to_string())?;
    fs::write(refs.join("abandoned").as_path(), format!("{root_oid}\n"))
        .map_err(|error| return error.to_string())?;
    fs::write(kept.join("held").as_path(), format!("{second_oid}\n"))
        .map_err(|error| return error.to_string())?;
    fs::write(observation.git_dir.join("index.lock").as_path(), "")
        .map_err(|error| return error.to_string())?;
    return Ok(());
}

/// What:
///  Run the notice,
///  leftover rejection and complete run observation cases.
/// Why:
///  One materialized repository covers every remaining fixture group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runObservationCases(fixture, repository, observation, reads);
/// ```
pub(crate) async fn run_observation_cases(
    fixture: &LiveReaderFixture,
    repository: &TestRepository,
    observation: &ObservationScenarioRepository,
    reader: &ScenarioLiveObservationReads,
) {
    fs::write(
        observation.worktree.join("untracked.txt").as_path(),
        "untracked\n",
    )
    .expect("the untracked fixture file is written");
    for test_case in &fixture.cases.show_push_notices {
        set_notice_state(observation, test_case.name.as_str())
            .expect("the notice state is prepared");
        let mut ledger = create_ledger();
        let result = reader.show_push_notices(observation, &mut ledger).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            assert!(
                ledger.snapshot().auxiliaries.is_empty(),
                "{}: rejected notice leaves the ledger unchanged",
                test_case.name
            );
            continue;
        }
        result.expect("the notice display succeeds");
        let actual: Vec<AuxiliaryRecord> = ledger
            .snapshot()
            .auxiliaries
            .into_iter()
            .map(|record| return normalize_auxiliary(record, repository))
            .collect();
        let expected = test_case
            .expected
            .as_ref()
            .expect("a notice case has an expectation")
            .auxiliaries
            .clone();
        assert_eq!(actual, expected, "{}", test_case.name);
    }
    let notices: std::path::PathBuf = observation
        .git_dir
        .join("monochromatic-git-policy-cli")
        .join("notices");
    remove_path(notices.as_path()).expect("the notice path is cleaned up");
    remove_path(observation.worktree.join("untracked.txt").as_path())
        .expect("the untracked fixture file is cleaned up");

    for test_case in &fixture.cases.find_leftovers {
        let mut variant: ObservationScenarioRepository = observation.clone();
        variant.common_dir = match test_case.common_dir {
            crate::scenario_live_observations_fixture_cases::FixtureLeftoverCommonDirectory::Missing => {
                repository.root.join("missing-common")
            }
            crate::scenario_live_observations_fixture_cases::FixtureLeftoverCommonDirectory::File => {
                repository
                    .root
                    .join(fixture.controlled_tree.not_a_directory_file.as_str())
            }
        };
        let result = crate::concurrent_observations_the_observations::find_leftovers(
            reader,
            &variant,
        )
        .await;
        assert_error_matches(
            result,
            test_case.expected_error.as_str(),
            repository,
            &test_case.name,
        );
    }

    prepare_observe_repository(repository, observation, reader)
        .await
        .expect("the observe-run repository state is prepared");
    for test_case in &fixture.cases.observe_run {
        let mut variant: ObservationScenarioRepository = observation.clone();
        if test_case.real_git.is_some() {
            variant.real_git = repository.missing_git.clone();
        }
        let mut ledger = create_ledger();
        if test_case.expected.is_some() {
            ledger.record_worktree(&CapturedPath {
                path: String::from("a.txt"),
                bytes: Some(CapturedBytes(b"second\n".to_vec())),
            });
            ledger.record_staged("staged.txt", true);
        }
        let checks = HookChecks {
            editor_trailer: false,
            after_commit_records: false,
            signature: false,
        };
        let result = observe_run(reader, &variant, &mut ledger, &checks, &[]).await;
        if let Some(expected_error) = test_case.expected_error.as_ref() {
            assert_error_matches(result, expected_error.as_str(), repository, &test_case.name);
            continue;
        }
        let expected = test_case
            .expected
            .clone()
            .expect("an observe-run case has an expectation");
        assert_eq!(
            result.expect("the run observation succeeds"),
            expected,
            "{}",
            test_case.name
        );
    }
    return;
}
