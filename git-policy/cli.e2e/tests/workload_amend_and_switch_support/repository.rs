//! What:
//!  Disposable repository layouts and isolated environments for replay controls.
//! Why:
//!  The captured workload cases run against complete home,
//!  marker,
//!  runtime and fake-bin directories without touching host state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repository-fixture.ts environment and ScenarioRepository shape
//! ```

use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    path_text,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Fixed Git author and committer date used by the captured stand-ins.
/// Why:
///  The fixture invocations carry this exact date in their environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixedDate = '2020-01-01T00:00:00+00:00';
/// ```
const FIXTURE_GIT_DATE: &str = "2020-01-01T00:00:00+00:00";

/// What:
///  Create a disposable root under the package target directory.
/// Why:
///  Tests never create fixtures in `/tmp`,
///  the process folder or host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(crateRoot, 'target', 'workload-amend-and-switch-'))
/// ```
pub(crate) fn fresh_root() -> tempfile::TempDir {
    // What: Ensure the crate target directory exists.
    // Why: tempfile needs an existing parent directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(join(crateRoot, 'target'), { recursive: true });
    // ```
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&base).expect("the test scratch root is made");
    // What: Create one uniquely named disposable folder.
    // Why: Every case owns an isolated root that removes itself on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tempfile::Builder::new().prefix('workload-amend-and-switch-').tempdir_in(base);
    // ```
    return tempfile::Builder::new()
        .prefix("workload-amend-and-switch-")
        .tempdir_in(base)
        .expect("the fixture scratch root is made");
}

/// What:
///  Create the directory tree the captured workload cases touch.
/// Why:
///  Marker writes,
///  worktree writes and runtime paths assume these folders exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const d of ['home','home/.config','markers','logs','tools','runtime','fakebin','standin','repo']) mkdir(d, { recursive: true });
/// ```
fn create_layout(
    root: &Path,
    linked: bool,
) {
    // What: List every fixed scenario directory.
    // Why: The captured repository creation made the same directories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directories = [root/home, root/markers, ...];
    // ```
    let mut directories: Vec<PathBuf> = vec![
        root.join("home"),
        root.join("home").join(".config"),
        root.join("markers"),
        root.join("logs"),
        root.join("tools"),
        root.join("runtime"),
        root.join("fakebin"),
        root.join("standin"),
        root.join("repo"),
    ];
    if linked {
        // What: Add the linked worktree directory when options ask for it.
        // Why: Commands run in `linked` for the lint-staged baseline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (linked) directories.push(root/linked);
        // ```
        directories.push(root.join("linked"));
    }
    // What: Create every directory recursively.
    // Why: Worktree and marker writes must find their parent folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // directories.forEach((directory) => mkdirSync(directory, { recursive: true }));
    // ```
    for directory in directories {
        fs::create_dir_all(directory.as_path()).expect("a fixture directory is made");
    }
}

/// What:
///  Build the repository options and environment maps captured by the fixtures.
/// Why:
///  Invocation records compare complete environments by variable name and value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseEnv = { HOME, XDG_CONFIG_HOME, GIT_CONFIG_NOSYSTEM, LANG, LC_ALL, E2E_MARKER_DIR, E2E_LOG_DIR, ... };
/// ```
fn base_environment(
    root: &Path,
    options: &RepositoryOptions,
) -> BTreeMap<String, String> {
    // What: Create the shared isolated environment map.
    // Why: Both wrapper and real-Git environments start from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseEnv = { HOME: home, XDG_CONFIG_HOME: join(home, '.config'), ... };
    // ```
    let home: PathBuf = root.join("home");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("HOME"), path_text(home.as_path()));
    environment.insert(
        String::from("XDG_CONFIG_HOME"),
        path_text(home.join(".config").as_path()),
    );
    environment.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    environment.insert(String::from("LANG"), String::from("C"));
    environment.insert(String::from("LC_ALL"), String::from("C"));
    environment.insert(
        String::from("E2E_MARKER_DIR"),
        path_text(root.join("markers").as_path()),
    );
    environment.insert(
        String::from("E2E_LOG_DIR"),
        path_text(root.join("logs").as_path()),
    );
    environment.insert(
        String::from("GIT_AUTHOR_DATE"),
        String::from(FIXTURE_GIT_DATE),
    );
    environment.insert(
        String::from("GIT_COMMITTER_DATE"),
        String::from(FIXTURE_GIT_DATE),
    );
    if let Some(hook_mode) = options.hook_mode {
        // What: Add the hook mode environment value when options request it.
        // Why: The lint-staged repository carries `E2E_HOOK_MODE=lint-staged`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (options.hookMode) environment.E2E_HOOK_MODE = options.hookMode;
        // ```
        environment.insert(
            String::from("E2E_HOOK_MODE"),
            String::from(hook_mode.as_str()),
        );
    }
    return environment;
}

/// What:
///  Build the ready repository record used by one fixture replay case.
/// Why:
///  The workload receives the same fields and complete environments as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createScenarioRepository(...)
/// ```
pub(crate) fn build_repository(
    root: &Path,
    options: RepositoryOptions,
) -> ScenarioRepository {
    // What: Choose whether the linked worktree layout is requested.
    // Why: The lint-staged baseline runs commands in `linked`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linked = options.worktree === 'linked';
    // ```
    let linked: bool = options.worktree == RepositoryWorktree::Linked;
    // What: Create the disposable directory tree.
    // Why: Marker and worktree writes need their parent folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // createLayout(root, linked);
    // ```
    create_layout(root, linked);
    // What: Build the shared base environment from the option hook mode.
    // Why: Both complete environments inherit the same isolated facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = baseEnvironment(root, options);
    // ```
    let base: BTreeMap<String, String> = base_environment(root, &options);
    // What: Build the complete real-Git environment with its system PATH.
    // Why: The captured real-Git invocations carry this exact environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realEnv = { ...base, PATH: '/usr/bin:/usr/local/bin:/usr/bin:/bin' };
    // ```
    let mut real_env: BTreeMap<String, String> = base.clone();
    real_env.insert(
        String::from("PATH"),
        String::from("/usr/bin:/usr/local/bin:/usr/bin:/bin"),
    );
    // What: Build the complete wrapper environment with fake-bin first on PATH.
    // Why: Captured wrapper invocations carry this PATH and runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperEnv = { ...base, PATH: `${root}/fakebin:/usr/bin:/bin`, XDG_RUNTIME_DIR: `${root}/runtime` };
    // ```
    let mut wrapper_env: BTreeMap<String, String> = base;
    wrapper_env.insert(
        String::from("PATH"),
        format!("{}/fakebin:/usr/bin:/bin", path_text(root)),
    );
    wrapper_env.insert(
        String::from("XDG_RUNTIME_DIR"),
        path_text(root.join("runtime").as_path()),
    );
    // What: Choose the worktree and branch for the requested layout.
    // Why: Linked baselines use `linked` and branch `work`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = linked ? join(root, 'linked') : join(root, 'repo');
    // ```
    let worktree: PathBuf = if linked {
        root.join("linked")
    } else {
        root.join("repo")
    };
    let branch: String = if linked {
        String::from("work")
    } else {
        String::from("main")
    };
    // What: Build the common and own Git directory names.
    // Why: The repository record names both even when the stand-in does not read them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonDir = join(root, 'repo', '.git');
    // ```
    let common_dir: PathBuf = root.join("repo").join(".git");
    let git_dir: PathBuf = if linked {
        common_dir.join("worktrees").join("linked")
    } else {
        common_dir.clone()
    };
    // What: Build the tools directory paths for both editors.
    // Why: The held commit puts the scripted editor path in GIT_EDITOR.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = join(root, 'tools');
    // ```
    let tools: PathBuf = root.join("tools");
    // What: Assemble the complete repository record.
    // Why: Workloads read paths,
    // environments and options from this one record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, worktree, commonDir, gitDir, remote, branch, realGit, ... };
    // ```
    return ScenarioRepository {
        root: root.to_path_buf(),
        worktree,
        common_dir,
        git_dir,
        remote: root.join("remote.git"),
        branch,
        real_git: root.join("standin").join("realgit"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: tools.join("holding-editor.cjs"),
        scripted_editor_program: tools.join("scripted-editor.cjs"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env,
        real_env,
        options,
    };
}
