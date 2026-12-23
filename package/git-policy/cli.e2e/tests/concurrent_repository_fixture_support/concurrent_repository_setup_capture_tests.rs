//! What:
//!  Captured-case controls for scenario repository creation and setup.
//! Why:
//!  The TypeScript capture records every accepted repository layout and one rejected seed input,
//!  and the Rust port must produce the same normalized facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare createScenarioRepository with fixtures/concurrent-repository/repository_setup.json
//! ```

/// Import the disposable command harness.
/// What:
///     `DisposableCommandHarness` implements the production command runner trait with real bounded child execution.
/// Why:
///     Setup and inspection run real Git and `ssh-keygen` commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::concurrent_repository_command_harness::DisposableCommandHarness;
/// Exercise the worker view on the same repository whose facts the captured cases verify.
use git_policy_cli_e2e::concurrent_worker_repository::ConcurrentWorkerRepository;

/// Import fixture readers and normalization helpers.
/// What:
///     These functions read the committed repository setup document,
///     build options and normalize helper names.
/// Why:
///     Every accepted and rejected captured case is driven directly from the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositorySetupDocument, optionsFromCase, ... } from './fixture-documents.ts';
/// ```
use super::concurrent_repository_fixture_documents::{
    case_named,
    cases_of,
    fresh_fixture_root,
    normalize_tool_names,
    normalize_tool_names_in_value,
    normalize_text,
    options_from_case,
    repository_setup_document,
};

/// Import repository inspection helpers.
/// What:
///     `captured_repository_view` and `installed_tools_map` rebuild the captured facts.
/// Why:
///     One whole normalized document comparison covers every captured observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { capturedRepositoryView, installedToolsMap } from './repository-inspection.ts';
/// ```
use super::concurrent_repository_inspection::captured_repository_view;
use super::concurrent_repository_inspection_files::installed_tools_map;

/// Import the existing helper-program source and install records.
/// What:
///     `HelperProgramSources` names the built native hook and editor binaries.
/// Why:
///     Repository creation installs those three executables into the tools directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installPrograms } from './hook-program-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_helper_hook_program::HelperProgramSources;

/// Import the production repository creation API and records.
/// What:
///     `create_scenario_repository`,
/// `RepositoryOptions`,
/// `ScenarioService` and `ScenarioServiceBinding` are the ported repository boundary.
/// Why:
///     Tests call the real production setup rather than reimplementing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createScenarioRepository } from './repository-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_fixture::create_scenario_repository;
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioService,
    ScenarioServiceBinding,
    SeedFile,
};

/// Import the async future and pinned pointer types for the stub binder.
/// What:
///     `Future` is the service bind result and `Pin` fixes its boxed storage.
/// Why:
///     The service binding trait returns one pinned boxed future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BindPromise = Promise<void>;
/// ```
use std::future::Future;

/// Import the pinned box type.
/// What:
///     `Pin<Box<T>>` owns the async bind future.
/// Why:
///     The test binder implements the production service binding trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pinned<T> = T;
/// ```
use std::pin::Pin;

/// Import the mutex that records bind calls.
/// What:
///     `Mutex` gives interior mutability across the binder's shared reference.
/// Why:
///     The service binding trait takes `&self` while tests inspect recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls: string[] = [];
/// ```
use std::sync::Mutex;

/// Import filesystem helpers for the disposable service runtime directory.
/// What:
///     `std::fs` creates the service runtime directory before creation.
/// Why:
///     The capture placed an existing runtime directory under each root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(runtime, { recursive: true });
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows recorded Git directories and `PathBuf` owns recorded bind calls.
/// Why:
///     The stub binder records the Git directory path passed by production creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON map and value for expected tool rows.
/// What:
///     `Map` and `Value` build expected tool records and compare fixture rows.
/// Why:
///     Tool entries compare as a name-keyed map after helper name normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tools = Object.fromEntries(rows.map((row) => [row.name, row]));
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  A stub service binding that records the Git directory passed by repository creation.
/// Why:
///  Starting a real commit service is outside this fixture group,
///  and the captured oracle records only one bind call with its Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = { runtime, async bind(worktree) { bindCalls.push({ gitDir: worktree.gitDir }); } };
/// ```
struct RecordingBinder {
    /// What:
    /// every Git directory passed to `bind` in call order.
    /// Why:
    ///  tests compare the recorded bind calls with the fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const calls: string[] = [];
    /// ```
    calls: Mutex<Vec<PathBuf>>,
}

impl ScenarioServiceBinding for RecordingBinder {
    /// What:
    ///  Record one Git directory and report binding success.
    /// Why:
    ///  Repository creation awaits this boundary exactly once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async bind(worktree) { calls.push(worktree.gitDir); }
    /// ```
    fn bind<'a>(
        &'a self,
        git_dir: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        return Box::pin(async move {
            self.calls
                .lock()
                .expect("the binder call list locks")
                .push(git_dir.to_path_buf());
            return Ok(());
        });
    }
}

/// What:
///  A failing service binding that reports a chosen error.
/// Why:
///  Repository creation must propagate a bind failure before installing tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = { runtime, async bind() { throw new Error('service bind failed'); } };
/// ```
struct FailingBinder;

impl ScenarioServiceBinding for FailingBinder {
    /// What:
    ///  Reject the bind call with a fixed boundary error text.
    /// Why:
    ///  The test checks that creation stops and returns the exact failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('service bind failed');
    /// ```
    fn bind<'a>(
        &'a self,
        _git_dir: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        return Box::pin(async move {
            return Err("service bind failed".to_owned());
        });
    }
}

/// What:
///  Resolve the three built native helper executables for repository tools installation.
/// Why:
///  Production creation copies caller-supplied built helper paths into each scenario tools directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installPrograms(tools);
/// ```
fn helper_program_sources() -> HelperProgramSources {
    return HelperProgramSources {
        hook: PathBuf::from(env!(
            "CARGO_BIN_EXE_commit_helper_hook_that_records_and_can_hold"
        )),
        holding_editor: PathBuf::from(env!(
            "CARGO_BIN_EXE_commit_helper_editor_that_holds_until_released"
        )),
        scripted_editor: PathBuf::from(env!(
            "CARGO_BIN_EXE_commit_helper_editor_that_marks_two_points"
        )),
    };
}

/// What:
///  Remove capture-driver-only keys and map helper names to the Rust install names.
/// Why:
///  Only those fields differ between the TypeScript capture and the Rust fact document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// delete expected.name; delete expected.accepted; delete expected.repositoryFieldOrder; delete expected.tools;
/// delete expected.repository.options.fieldOrder;
/// ```
fn normalized_expected_case(case: &Value) -> Value {
    let mut expected: Value = case.clone();
    normalize_tool_names_in_value(&mut expected);
    let object: &mut Map<String, Value> = expected
        .as_object_mut()
        .expect("the fixture case is an object");
    for key in [
        "name",
        "accepted",
        "repositoryFieldOrder",
        "tools",
    ] {
        object.remove(key);
    }
    let repository: &mut Map<String, Value> = object
        .get_mut("repository")
        .expect("the case has a repository")
        .as_object_mut()
        .expect("the repository is an object");
    let options: &mut Map<String, Value> = repository
        .get_mut("options")
        .expect("the repository has options")
        .as_object_mut()
        .expect("the options are an object");
    options.remove("fieldOrder");
    return expected;
}

/// What:
///  Build the expected tools map for one captured case.
/// Why:
///  Installed tool names differ from the TypeScript `.cjs` names,
///  while kind and executable mode remain identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(tools.map((row) => [normalized(row.name), { kind: row.kind, mode: row.mode }]));
/// ```
fn expected_tools_map(case: &Value) -> std::collections::BTreeMap<String, Value> {
    let mut tools: std::collections::BTreeMap<String, Value> =
        std::collections::BTreeMap::new();
    for row in case["tools"]
        .as_array()
        .expect("captured tools is an array")
    {
        let name: String = normalize_tool_names(
            row["name"].as_str().expect("captured tool name"),
        );
        let mut expected_row: Map<String, Value> = Map::new();
        expected_row.insert("kind".to_owned(), row["kind"].clone());
        expected_row.insert("mode".to_owned(), row["mode"].clone());
        tools.insert(name, Value::Object(expected_row));
    }
    return tools;
}

/// What:
///  Check every accepted captured repository case with real setup commands.
/// Why:
///  Main and linked worktrees,
///  hooks,
///  signing,
///  seed bytes,
///  environments and Git facts must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const case of cases) if (case.accepted) { ... }
/// ```
#[tokio::test]
async fn repository_setup_matches_every_captured_accepted_case() {
    let document: Value = repository_setup_document();
    let cases: &Vec<Value> = cases_of(&document);
    let harness: DisposableCommandHarness = DisposableCommandHarness;
    let sources: HelperProgramSources = helper_program_sources();
    let mut accepted_count: usize = 0;
    for case in cases {
        if case["accepted"].as_bool() != Some(true) {
            continue;
        }
        accepted_count += 1;
        let fixture_root = fresh_fixture_root();
        let root: &Path = fixture_root.root.as_path();
        let runtime: PathBuf = root.join("service-runtime");
        fs::create_dir_all(&runtime).expect("the service runtime directory is made");
        let options: RepositoryOptions = options_from_case(case);
        let service: ScenarioService = ScenarioService { runtime };
        let binder: RecordingBinder = RecordingBinder {
            calls: Mutex::new(Vec::new()),
        };
        let repository = create_scenario_repository(
            &harness,
            root,
            options,
            service,
            &binder,
            &sources,
        )
        .await
        .expect("repository creation succeeds for a captured accepted case");
        // Workers must see the same branch, editors and distinct environments as the captured checkout.
        let worker: &dyn ConcurrentWorkerRepository = &repository;
        assert_eq!(worker.worktree(), repository.worktree);
        assert_eq!(worker.branch(), repository.branch);
        assert_eq!(worker.real_git(), repository.real_git);
        assert_eq!(worker.real_environment(), &repository.real_env);
        assert_eq!(worker.wrapper_environment(), &repository.wrapper_env);
        assert_eq!(worker.editor_program(), repository.editor_program);
        assert_eq!(worker.scripted_editor_program(), repository.scripted_editor_program);
        let bind_calls: Vec<PathBuf> = binder
            .calls
            .lock()
            .expect("the binder call list locks")
            .clone();
        let actual: Value = captured_repository_view(
            &harness,
            &repository,
            root,
            &bind_calls,
        )
        .await;
        let expected: Value = normalized_expected_case(case);
        assert_eq!(
            actual, expected,
            "captured case {} matches the Rust repository facts",
            case["name"]
        );
        assert_eq!(
            installed_tools_map(root),
            expected_tools_map(case),
            "captured case {} matches installed helper layout and modes",
            case["name"]
        );
    }
    assert!(accepted_count > 0, "the captured accepted cases ran");
}

/// What:
///  Check that an empty seed file list is rejected with the captured Git message.
/// Why:
///  The seed commit cannot be created without staged files,
///  and the exact `FixtureCommandError` text is part of the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(createScenarioRepository({ root, options: { ...empty seedFiles }, service })).rejects.toThrow(FixtureCommandError);
/// ```
#[tokio::test]
async fn repository_setup_rejects_empty_seed_with_captured_error() {
    let document: Value = repository_setup_document();
    let cases: &Vec<Value> = cases_of(&document);
    let case: &Value = case_named(cases, "rejected-empty-seed");
    assert_eq!(case["accepted"].as_bool(), Some(false));
    assert_eq!(
        case["error"]["name"].as_str(),
        Some("FixtureCommandError")
    );
    let fixture_root = fresh_fixture_root();
    let root: &Path = fixture_root.root.as_path();
    let runtime: PathBuf = root.join("service-runtime");
    fs::create_dir_all(&runtime).expect("the service runtime directory is made");
    let options: RepositoryOptions = RepositoryOptions {
        worktree: RepositoryWorktree::Main,
        hooks: RepositoryHooks::None,
        hook_events: Vec::new(),
        hook_mode: None::<RepositoryHookMode>,
        signing: false,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: Vec::new(),
    };
    let service: ScenarioService = ScenarioService { runtime };
    let binder: RecordingBinder = RecordingBinder {
        calls: Mutex::new(Vec::new()),
    };
    let harness: DisposableCommandHarness = DisposableCommandHarness;
    let sources: HelperProgramSources = helper_program_sources();
    let error: String = create_scenario_repository(
        &harness,
        root,
        options,
        service,
        &binder,
        &sources,
    )
    .await
    .expect_err("an empty seed file list is rejected");
    let expected: &str = case["error"]["message"]
        .as_str()
        .expect("captured rejection message");
    assert_eq!(normalize_text(&error, root), expected);
}

/// What:
///  Check that a service bind failure stops repository creation before tools install.
/// Why:
///  The binding is injectable,
///  and its refusal must reach the caller with no installed helpers left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(createScenarioRepository({ root, options, service: failingService })).rejects.toThrow('service bind failed');
/// ```
#[tokio::test]
async fn repository_setup_propagates_service_bind_failure() {
    let fixture_root = fresh_fixture_root();
    let root: &Path = fixture_root.root.as_path();
    let runtime: PathBuf = root.join("service-runtime");
    fs::create_dir_all(&runtime).expect("the service runtime directory is made");
    let options: RepositoryOptions = RepositoryOptions {
        worktree: RepositoryWorktree::Main,
        hooks: RepositoryHooks::None,
        hook_events: Vec::new(),
        hook_mode: None::<RepositoryHookMode>,
        signing: false,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: vec![SeedFile {
            path: "seed.txt".to_owned(),
            bytes: b"seed".to_vec(),
        }],
    };
    let service: ScenarioService = ScenarioService { runtime };
    let harness: DisposableCommandHarness = DisposableCommandHarness;
    let sources: HelperProgramSources = helper_program_sources();
    let error: String = create_scenario_repository(
        &harness,
        root,
        options,
        service,
        &FailingBinder,
        &sources,
    )
    .await
    .expect_err("a rejected service bind fails repository creation");
    assert_eq!(error, "service bind failed");
    assert!(
        installed_tools_map(root).is_empty(),
        "no helper is installed after a bind refusal"
    );
}
