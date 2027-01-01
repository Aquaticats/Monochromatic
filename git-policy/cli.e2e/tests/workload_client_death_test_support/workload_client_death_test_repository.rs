//! What:
//!  Disposable scenario repositories for the client death workload controls.
//! Why:
//!  Workloads write files and read branch tips,
//!  and the service scenarios need one live native stand-in service per test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const repository = { root, worktree, commonDir, gitDir, branch, markerDir, service, ... };
//! ```

/// Import the service binding trait.
/// What:
///     `ScenarioServiceBinding::bind` starts the service for one Git directory.
/// Why:
///     The workload freeze and resume calls require a running service process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service.bind({ gitDir });
/// ```
use git_policy_cli_e2e::concurrent_repository_model::ScenarioServiceBinding;
/// Import the scenario repository model records.
/// What:
///     `RepositoryHooks`,
/// `RepositoryOptions`,
/// `RepositoryWorktree`,
/// `ScenarioRepository` and `ScenarioService` form the record.
/// Why:
///     The workload receives the same live repository shape production uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService as ScenarioServiceRecord,
};
/// Import the live scenario service and config records.
/// What:
///     `ScenarioService`,
/// `ScenarioServiceConfig` and `ScenarioServiceTiming` start the stand-in service.
/// Why:
///     Queued and gc scenarios call real `stall` and `resume` operations on the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startScenarioService({ root });
/// ```
use git_policy_cli_e2e::concurrent_service::{
    ScenarioService as LiveScenarioService,
    start_scenario_service,
};
use git_policy_cli_e2e::concurrent_service_model::{
    HELPER_RECORD_DIRECTORY_VARIABLE,
    ScenarioServiceConfig,
    ScenarioServiceTiming,
};
/// Import the deterministic runtime directory helper.
/// What:
///     `scenario_runtime_directory` chooses the short runtime path beside the scenario root.
/// Why:
///     The helper binds a Unix socket whose path must stay short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scenarioRuntimeDirectory(root)
/// ```
use git_policy_cli_e2e::concurrent_service_paths::scenario_runtime_directory;
/// Import filesystem and map/path types.
/// What:
///     `fs` creates disposable directories and branch refs,
///     `BTreeMap` holds environments and `PathBuf` owns fixture paths.
/// Why:
///     Every path lives under a disposable short root removed with its temporary handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdirSync(root, { recursive: true });
/// ```
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One disposable root holding a short-path scenario repository and its live stand-in service.
/// Why:
///  Unix socket paths need a short parent,
///  and the temporary directory removes files while the handle drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using root = await mkdtemp(join(shortParent, 'wd-'));
/// ```
pub struct TestScenarioRoot {
    /// Temporary directory handle deleting the root on drop.
    _temporary: tempfile::TempDir,
    /// Scenario repository record passed to workloads.
    pub repository: ScenarioRepository,
    /// Live stand-in service bound for the repository.
    pub service: LiveScenarioService,
    /// Sibling runtime directory removed on drop.
    runtime: PathBuf,
}

/// Methods that create and clean the disposable scenario root.
impl TestScenarioRoot {
    /// What:
    ///  Create a disposable repository and bind its native stand-in service.
    /// Why:
    ///  Workload controls run real service stall and resume without touching a host service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const root = await mkdtemp(shortParent);
    /// const service = await startScenarioService({ root });
    /// await service.bind({ gitDir: join(root, 'git') });
    /// ```
    pub async fn start(prefix: &str) -> Self {
        let home_value = std::env::var_os("HOME").expect("HOME names the short fixture parent");
        let parent: PathBuf = PathBuf::from(home_value).join("temp").join("agent");
        fs::create_dir_all(parent.as_path()).expect("the short fixture parent is created");
        let temporary = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(parent)
            .expect("the short fixture root is created");
        let root: PathBuf = temporary.path().to_path_buf();
        let worktree = root.join("worktree");
        let common_dir = root.join("common");
        let git_dir = root.join("git");
        let marker_dir = root.join("markers");
        let log_dir = root.join("logs");
        let remote = root.join("remote");
        let home = root.join("home");
        let records = root.join("records");
        for directory in [
            worktree.as_path(),
            common_dir.as_path(),
            git_dir.as_path(),
            marker_dir.as_path(),
            log_dir.as_path(),
            remote.as_path(),
            home.as_path(),
            records.as_path(),
        ] {
            fs::create_dir_all(directory).expect("the fixture directory is created");
        }
        let refs = common_dir.join("refs").join("heads");
        fs::create_dir_all(refs.as_path()).expect("the branch reference directory is created");
        fs::write(refs.join("main"), "head-before\n").expect("the starting branch tip is written");
        let runtime = scenario_runtime_directory(root.as_path());
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        environment.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
        environment.insert(String::from("HOME"), home.to_string_lossy().into_owned());
        environment.insert(
            HELPER_RECORD_DIRECTORY_VARIABLE.to_owned(),
            records.to_string_lossy().into_owned(),
        );
        let config = ScenarioServiceConfig {
            root: root.clone(),
            wrapper_binary: PathBuf::from(env!("CARGO_BIN_EXE_concurrent_service_test_helper")),
            git_path: PathBuf::from("/usr/bin/git"),
            environment,
            fault: None,
            timing: ScenarioServiceTiming::default(),
        };
        let service = start_scenario_service(config);
        ScenarioServiceBinding::bind(&service, git_dir.as_path())
            .await
            .expect("the stand-in service binds");
        let mut wrapper_env: BTreeMap<String, String> = BTreeMap::new();
        wrapper_env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
        wrapper_env.insert(String::from("HOME"), home.to_string_lossy().into_owned());
        wrapper_env.insert(
            String::from("XDG_RUNTIME_DIR"),
            runtime.to_string_lossy().into_owned(),
        );
        let mut real_env: BTreeMap<String, String> = BTreeMap::new();
        real_env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
        real_env.insert(String::from("HOME"), home.to_string_lossy().into_owned());
        real_env.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
        real_env.insert(
            String::from("GIT_CONFIG_GLOBAL"),
            String::from(
                git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
            ),
        );
        let repository = ScenarioRepository {
            root: root.clone(),
            worktree,
            common_dir,
            git_dir,
            remote,
            branch: String::from("main"),
            real_git: root.join("standin").join("realgit"),
            marker_dir,
            log_dir,
            editor_program: root.join("tools").join("editor"),
            scripted_editor_program: root.join("tools").join("scripted-editor"),
            service: ScenarioServiceRecord {
                runtime: runtime.clone(),
            },
            wrapper_env,
            real_env,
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
        return Self {
            _temporary: temporary,
            repository,
            service,
            runtime,
        };
    }

    /// What:
    ///  Dispose the service and remove its sibling runtime directory.
    /// Why:
    ///  The runtime folder sits outside the temporary root and no helper process may remain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.dispose(); rmSync(runtime, { recursive: true, force: true });
    /// ```
    pub async fn dispose(self) {
        self.service
            .dispose()
            .await
            .expect("the stand-in service disposes");
        let _removed: std::io::Result<()> = fs::remove_dir_all(self.runtime.as_path());
    }
}

/// What:
///  Remove the sibling runtime directory when a test root is dropped.
/// Why:
///  A panicking assertion still leaves no runtime state behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(runtime, { recursive: true, force: true });
/// ```
impl Drop for TestScenarioRoot {
    /// What:
    ///  Remove the sibling runtime directory best-effort.
    /// Why:
    ///  The service field's own drop stops its helper process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rmSync(runtime, { recursive: true, force: true });
    /// ```
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = fs::remove_dir_all(self.runtime.as_path());
    }
}

/// What:
///  Build a branch reference path for one repository.
/// Why:
///  The branch move side effect of the fake process writes this exact loose reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.commonDir, 'refs', 'heads', repository.branch)
/// ```
pub fn branch_reference_path(repository: &ScenarioRepository) -> PathBuf {
    return repository
        .common_dir
        .join("refs")
        .join("heads")
        .join(repository.branch.as_str());
}

/// What:
///  Read a marker file path under a repository marker directory.
/// Why:
///  Tests pre-create the editor marker that a real editor program would write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.markerDir, `${token}.${event}`)
/// ```
pub fn marker_file(
    repository: &ScenarioRepository,
    token: &str,
    event: &str,
) -> PathBuf {
    return Path::new(repository.marker_dir.as_path()).join(format!("{token}.{event}"));
}
