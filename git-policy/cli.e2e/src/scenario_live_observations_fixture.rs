//! What:
//!  Test-only loading and disposable repository setup for the live observation reader fixture.
//! Why:
//!  The reader tests share one typed oracle and one materialized real repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/scenario-live-observations/live_reader_cases.json', 'utf8'));
//! ```

/// Import test-only fixture case records.
/// What:
///     `LiveReaderFixture` and `ControlledTree` are the typed capture document.
/// Why:
///     Tests read every captured input and expectation through these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture: LiveReaderFixture = JSON.parse(text);
/// ```
use crate::scenario_live_observations_fixture_cases::{
    ControlledTree,
    FixtureOutcome,
    LiveReaderFixture,
};

/// Import filesystem creation and path types for fixture setup.
/// What:
///     `fs` creates controlled directories,
///     `Path` borrows the fixture root and `PathBuf` owns returned paths.
/// Why:
///     Controlled tree and environment directories live under the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import the captured repository handle and materializer.
/// What:
///     `TestRepository` carries paths and commit maps,
///     and `materialize_test_repository` rebuilds the captured recipe.
/// Why:
///     The live reader runs against the same deterministic repository recipe the recipes already support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = await materialize(recipe);
/// ```
use crate::concurrent_git_read_test_repository::{
    REAL_GIT,
    TestRepository,
};
/// What:
///  `materialize_test_repository` builds the captured Git read fixture repository from its recipe,
///  and `REAL_GIT` and `TestRepository` above are the real Git path and the handle it returns.
///  Its sibling `materialize_test_repository` is the one entry point the fixture cases call.
/// Why:
///  this fixture materializes the one deterministic repository the live observation cases read,
///  then hands its handle on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository = await materialize(recipe);
/// ```
use crate::concurrent_git_read_test_repository_recipe::materialize_test_repository;

/// Import the live repository model records.
/// What:
///     `ScenarioRepository` and its options and service records define the ready live repository.
/// Why:
///     The reader conversion takes this live type rather than a test-only stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
};
/// What:
///  `normalize_git_not_a_repository_sentence` replaces both recorded mount-point
///  spellings with the root-folder sentence Git prints on another layout.
///  Its sibling in the same module is the constant pair those two sentences live in.
/// Why:
///  the fixture comparisons below normalize the real Git refusal before comparing it with a captured expectation,
///  so either machine's sentence compares equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizeGitNotARepositorySentence } from './git-not-a-repository-sentence.ts';
/// ```
use git_policy_cli_container_tests::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;

/// Import the ledger records normalized by assertion helpers.
/// What:
///     `AuxiliaryRecord` and `ProcessOutcome` are the records compared with captured expectations.
/// Why:
///     Duration is normalized to zero while the remaining outcome fields compare exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...record, outcome: { ...record.outcome, durationMs: 0 } }
/// ```
use crate::concurrent_report_ledger_model::{
    AuxiliaryRecord,
    ProcessOutcome,
};

/// What:
///  Read the committed live observation reader fixture document.
/// Why:
///  Tests include the exact oracle bytes at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('live_reader_cases.json', 'utf8'))
/// ```
pub(crate) fn live_reader_fixture() -> LiveReaderFixture {
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-live-observations/live_reader_cases.json"
    ))
    .expect("the live observation reader fixture is valid JSON");
}

/// What:
///  Return a scratch parent for disposable fixture repositories.
/// Why:
///  Disposable Git probes belong under the run's scratch tree outside the checkout,
///  with the build directory as a fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.env.HOME, 'temp', 'agent')
/// ```
pub(crate) fn scratch_base() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let base: PathBuf = PathBuf::from(home).join("temp").join("agent");
        if fs::create_dir_all(base.as_path()).is_ok() {
            return base;
        }
    }
    let fallback: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(fallback.as_path()).expect("the build directory is created");
    return fallback;
}

/// What:
///  Materialize the fixture repository recipe into a disposable folder.
/// Why:
///  Real Git reads and process outcomes are proved against real repository files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await materializeTestRepository(fixture.repository, scratchBase)
/// ```
pub(crate) async fn materialize_fixture_repository(
    fixture: &LiveReaderFixture
) -> Result<TestRepository, String> {
    let base: PathBuf = scratch_base();
    return materialize_test_repository(&fixture.repository, base.as_path()).await;
}

/// What:
///  Build the live scenario repository model over one materialized fixture repository.
/// Why:
///  The test converts this live model through the public `From` implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { root, worktree, commonDir, gitDir, remote, branch, realGit, realEnv, wrapperEnv, ... }
/// ```
pub(crate) fn live_scenario_repository(repository: &TestRepository) -> ScenarioRepository {
    let common_dir: PathBuf = repository.worktree.join(".git");
    let runtime: PathBuf = repository.root.join("runtime");
    let marker_dir: PathBuf = repository.root.join("markers");
    let log_dir: PathBuf = repository.root.join("logs");
    let tools_dir: PathBuf = repository.root.join("tools");
    fs::create_dir_all(runtime.as_path()).expect("the fixture runtime directory is created");
    fs::create_dir_all(marker_dir.as_path()).expect("the fixture marker directory is created");
    fs::create_dir_all(log_dir.as_path()).expect("the fixture log directory is created");
    fs::create_dir_all(tools_dir.as_path()).expect("the fixture tools directory is created");
    let mut env = repository.env.clone();
    env.insert(
        String::from("XDG_RUNTIME_DIR"),
        runtime.to_string_lossy().into_owned(),
    );
    return ScenarioRepository {
        root: repository.root.clone(),
        worktree: repository.worktree.clone(),
        common_dir: common_dir.clone(),
        git_dir: common_dir.clone(),
        remote: repository.root.join("remote.git"),
        branch: String::from("main"),
        real_git: PathBuf::from(REAL_GIT),
        marker_dir,
        log_dir,
        editor_program: tools_dir.join("editor"),
        scripted_editor_program: tools_dir.join("scripted-editor"),
        service: ScenarioService {
            runtime,
        },
        wrapper_env: env.clone(),
        real_env: env,
        options: RepositoryOptions {
            worktree: RepositoryWorktree::Main,
            hooks: RepositoryHooks::None,
            hook_events: Vec::new(),
            hook_mode: None,
            signing: false,
            editor_trailer: None,
            after_commit_records: None,
            seed_files: Vec::new(),
        },
    };
}

/// What:
///  Replace `<commit:name>` placeholders in one captured input with real object IDs.
/// Why:
///  The fixture stores symbolic commits so its bytes stay stable across repository materializations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(`<commit:${name}>`, oid)
/// ```
pub(crate) fn resolve_input_tokens(
    text: &str,
    repository: &TestRepository,
) -> String {
    let mut resolved: String = String::from(text);
    for (name, oid) in &repository.commits {
        let token: String = format!("<commit:{name}>");
        resolved = resolved.replace(token.as_str(), oid.as_str());
    }
    return resolved;
}

/// What:
///  Create the captured controlled directory tree and the non-directory file.
/// Why:
///  Recursive common-entry cases list the exact same paths the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of files) writeFileSync(join(controlled, file), ...);
/// mkdirSync(join(controlled, 'empty'), { recursive: true });
/// writeFileSync(join(root, 'not-a-directory.txt'), 'plain file\n');
/// ```
pub(crate) fn create_controlled_tree(
    root: &Path,
    tree: &ControlledTree,
) -> Result<(), std::io::Error> {
    let controlled: PathBuf = root.join("common-listing");
    for file in &tree.files {
        let path: PathBuf = controlled.join(file);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path.as_path(), format!("content {file}\n"))?;
    }
    for directory in &tree.empty_directories {
        fs::create_dir_all(controlled.join(directory).as_path())?;
    }
    fs::write(
        root.join(tree.not_a_directory_file.as_str()).as_path(),
        "plain file\n",
    )?;
    return Ok(());
}

/// What:
///  Assert one rejected boundary result matches its normalized captured message.
/// Why:
///  Error text is part of the oracle and every rejection path is compared with the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(normalize(error.message)).toBe(expected)
/// ```
pub(crate) fn assert_error_matches<T: std::fmt::Debug>(
    result: Result<T, String>,
    expected: &str,
    repository: &TestRepository,
    name: &str,
) {
    return match result {
        Ok(value) => panic!("{name}: expected rejection but got {value:?}"),
        Err(message) => assert_eq!(
            normalize_git_not_a_repository_sentence(
                repository.normalize_text(message.as_str()).as_str()
            ),
            normalize_git_not_a_repository_sentence(expected),
            "{name}"
        ),
    };
}

/// What:
///  Assert one settled outcome matches its captured fields after duration normalization.
/// Why:
///  Captured durations are zero because only exit code,
///  signal and streams are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect({ ...actual, durationMs: 0 }).toEqual(expected)
/// ```
pub(crate) fn assert_outcome_matches(
    actual: &ProcessOutcome,
    expected: &FixtureOutcome,
    repository: &TestRepository,
    name: &str,
) {
    assert_eq!(expected.duration_ms, 0.0, "{name}: normalized duration");
    assert!(
        actual.duration_ms.is_finite() && actual.duration_ms >= 0.0,
        "{name}: measured duration is non-negative"
    );
    assert_eq!(actual.exit_code, expected.exit_code, "{name}: exit code");
    assert_eq!(actual.signal, expected.signal, "{name}: signal");
    assert_eq!(
        normalize_git_not_a_repository_sentence(
            repository.normalize_text(actual.stdout.as_str()).as_str()
        ),
        normalize_git_not_a_repository_sentence(expected.stdout.as_str()),
        "{name}: stdout"
    );
    assert_eq!(
        normalize_git_not_a_repository_sentence(
            repository.normalize_text(actual.stderr.as_str()).as_str()
        ),
        normalize_git_not_a_repository_sentence(expected.stderr.as_str()),
        "{name}: stderr"
    );
    return;
}

/// What:
///  Normalize one recorded auxiliary's outcome duration and paths.
/// Why:
///  Notice cases compare the full auxiliary record while durations are normalized to zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...record, outcome: { ...record.outcome, stdout: normalize(record.outcome.stdout), stderr: normalize(record.outcome.stderr), durationMs: 0 } }
/// ```
pub(crate) fn normalize_auxiliary(
    record: AuxiliaryRecord,
    repository: &TestRepository,
) -> AuxiliaryRecord {
    let normalized_outcome = ProcessOutcome {
        exit_code: record.outcome.exit_code,
        signal: record.outcome.signal,
        stdout: repository.normalize_text(record.outcome.stdout.as_str()),
        stderr: repository.normalize_text(record.outcome.stderr.as_str()),
        duration_ms: 0.0,
    };
    return AuxiliaryRecord {
        label: record.label,
        outcome: normalized_outcome,
        must_succeed: record.must_succeed,
        wrapper: record.wrapper,
    };
}
