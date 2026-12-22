//! What:
//!  Disposable repository metadata and isolated environment builders.
//! Why:
//!  Captured scenario setup cases run against a complete environment with isolated
//!  HOME,
//!  runtime and marker/log directories and fixed Git dates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repository fixture environment from scenario-setup capture
//! ```

/// Import the worker repository metadata trait.
/// What:
///     `ConcurrentWorkerRepository` exposes the worktree and environments setup reads.
/// Why:
///     The production functions take this trait as their live repository boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_worker_repository::ConcurrentWorkerRepository;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Repository metadata for one disposable scenario preparation fixture.
/// Why:
///  The production functions read worktree,
///  program and complete environments through `ConcurrentWorkerRepository`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Repository = { worktree; branch; realGit; realEnv; wrapperEnv; editorProgram; scriptedEditorProgram };
/// ```
pub struct TestRepository {
    /// Disposable worktree directory.
    pub worktree: PathBuf,
    /// Branch expected by worker records.
    pub branch: String,
    /// Real Git program path.
    pub real_git: PathBuf,
    /// Complete real-Git environment.
    pub real_environment: BTreeMap<String, String>,
    /// Complete wrapper environment.
    pub wrapper_environment: BTreeMap<String, String>,
    /// Holding editor program path.
    pub editor_program: PathBuf,
    /// Scripted editor program path.
    pub scripted_editor_program: PathBuf,
}

/// What:
///  Answer the worker repository trait from this disposable record.
/// Why:
///  Setup steps use this trait boundary until the live ScenarioRepository impl exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repository.worktree; repository.realGit; repository.realEnv; repository.wrapperEnv
/// ```
impl ConcurrentWorkerRepository for TestRepository {
    /// What:
    ///  Return the fixture worktree.
    /// Why:
    ///  Worktree writes and commands run in this directory.
    fn worktree(&self) -> &Path {
        return self.worktree.as_path();
    }

    /// What:
    ///  Return the expected branch name.
    /// Why:
    ///  The trait requires the branch metadata even when setup does not read it.
    fn branch(&self) -> &str {
        return self.branch.as_str();
    }

    /// What:
    ///  Return the real Git program.
    /// Why:
    ///  Seed and amend setup commands run this program.
    fn real_git(&self) -> &Path {
        return self.real_git.as_path();
    }

    /// What:
    ///  Return the complete real-Git environment.
    /// Why:
    ///  Fixture setup isolates HOME,
    ///  locales and dates from the host.
    fn real_environment(&self) -> &BTreeMap<String, String> {
        return &self.real_environment;
    }

    /// What:
    ///  Return the complete wrapper environment.
    /// Why:
    ///  Partial staging runs the wrapper `git add` with this map.
    fn wrapper_environment(&self) -> &BTreeMap<String, String> {
        return &self.wrapper_environment;
    }

    /// What:
    ///  Return the holding editor path.
    /// Why:
    ///  The trait requires editor metadata even when setup does not use it.
    fn editor_program(&self) -> &Path {
        return self.editor_program.as_path();
    }

    /// What:
    ///  Return the scripted editor path.
    /// Why:
    ///  The trait requires editor metadata even when setup does not use it.
    fn scripted_editor_program(&self) -> &Path {
        return self.scripted_editor_program.as_path();
    }
}

/// What:
///  Spell one path as text for a fixture environment or command record.
/// Why:
///  Environment maps and normalized invocation records carry text paths.
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// What:
///  Spell the isolated environment shared by fixture Git commands.
/// Why:
///  The captured commands used fixed dates,
///  `C` locale,
///  isolated HOME and marker/log directories.
pub fn base_environment(root: &Path) -> BTreeMap<String, String> {
    let home: PathBuf = root.join("home");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("HOME"), path_text(&home));
    environment.insert(
        String::from("XDG_CONFIG_HOME"),
        path_text(&home.join(".config")),
    );
    environment.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    environment.insert(String::from("LANG"), String::from("C"));
    environment.insert(String::from("LC_ALL"), String::from("C"));
    environment.insert(
        String::from("E2E_MARKER_DIR"),
        path_text(&root.join("markers")),
    );
    environment.insert(
        String::from("E2E_LOG_DIR"),
        path_text(&root.join("logs")),
    );
    environment.insert(
        String::from("E2E_CAPTURE_LOG"),
        path_text(&root.join("capture.log")),
    );
    environment.insert(
        String::from("GIT_AUTHOR_DATE"),
        String::from("2020-01-01T00:00:00+00:00"),
    );
    environment.insert(
        String::from("GIT_COMMITTER_DATE"),
        String::from("2020-01-01T00:00:00+00:00"),
    );
    environment.insert(
        String::from("PATH"),
        String::from("/usr/bin:/usr/local/bin:/usr/bin:/bin"),
    );
    return environment;
}

/// What:
///  Spell the wrapper environment captured for partial staging.
/// Why:
///  Its PATH begins with the fixture tools directory and it names the runtime directory.
pub fn wrapper_environment(root: &Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = base_environment(root);
    environment.insert(
        String::from("PATH"),
        format!("{}:/usr/bin:/bin", path_text(&root.join("tools"))),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(&root.join("run")),
    );
    return environment;
}

/// What:
///  Create the fixture directory layout under one root.
/// Why:
///  The captured setup used home,
///  markers,
///  logs,
///  tools,
///  runtime and repository directories.
pub fn create_layout(root: &Path) {
    for directory in [
        "home",
        "markers",
        "logs",
        "tools",
        "run",
        "repo",
    ] {
        fs::create_dir_all(root.join(directory)).expect("a fixture directory is made");
    }
}

/// What:
///  Build a repository record for one disposable root.
/// Why:
///  Tests choose whether the real Git path executes or records a failure.
pub fn repository_at(
    root: &Path,
    real_git: PathBuf,
) -> TestRepository {
    let tools: PathBuf = root.join("tools");
    return TestRepository {
        worktree: root.join("repo"),
        branch: String::from("main"),
        real_git,
        real_environment: base_environment(root),
        wrapper_environment: wrapper_environment(root),
        editor_program: tools.join("editor"),
        scripted_editor_program: tools.join("scripted-editor"),
    };
}
