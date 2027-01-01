//! What:
//!  Disposable repository and file helpers shared by the workload controls.
//! Why:
//!  The workload replay and live report controls use the same isolated directories,
//!  environments and final file listings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // disposable root, environment and file helpers
//! ```

/// Import the live scenario repository and option records.
/// What:
///     `ScenarioRepository`,
///     `RepositoryOptions`,
///     `RepositoryHooks`,
///     `RepositoryWorktree` and `ScenarioService` build one live repository.
/// Why:
///     The workload controls exercise the same repository record the runner supplies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository: ScenarioRepository = { ... };
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
};
/// Import filesystem and path types for disposable roots and observations.
/// What:
///     `std::fs` creates directories,
/// writes files and reads final state,
/// and `Path`/`PathBuf` name roots and entries.
/// Why:
///     The helpers work only under a disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readdir, readFile } from 'node:fs/promises';
/// ```
use std::collections::BTreeMap;
/// What:
/// `fs` is the standard filesystem module,
/// holding the directory listing and file read calls the helpers use.
/// Why:
/// the worktree and work-record readers list and read the fixture files through it.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path slice and `PathBuf` is an owned growable path.
/// Why:
/// the helpers take the disposable root as a borrowed path and build each found file's path as an owned one.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Create the scenario directories under one disposable root.
/// Why:
///  The workloads read and write home,
///  marker,
///  log,
///  tools and worktree paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(join(root, 'repo', '.git', 'refs', 'heads'), { recursive: true });
/// ```
pub(super) fn create_directories(root: &Path) {
    for directory in [
        "home",
        "markers",
        "logs",
        "tools",
        "bin",
        "runtime",
        "emptybin",
        "repo/.git/refs/heads",
    ] {
        fs::create_dir_all(root.join(directory)).expect("a scenario directory is created");
    }
}

/// What:
///  Build the complete real and wrapper environments for one fake case.
/// Why:
///  The fixture records complete environments and invocation comparisons use them unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseEnv = { HOME, XDG_CONFIG_HOME, GIT_CONFIG_NOSYSTEM: '1', LANG: 'C', LC_ALL: 'C', E2E_MARKER_DIR, E2E_LOG_DIR };
/// ```
pub(super) fn environments_for(
    root: &Path,
    missing_git: bool,
) -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let mut base: BTreeMap<String, String> = BTreeMap::new();
    base.insert(
        String::from("HOME"),
        root.join("home").to_string_lossy().into_owned(),
    );
    base.insert(
        String::from("XDG_CONFIG_HOME"),
        root.join("home")
            .join(".config")
            .to_string_lossy()
            .into_owned(),
    );
    base.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    base.insert(String::from("LANG"), String::from("C"));
    base.insert(String::from("LC_ALL"), String::from("C"));
    base.insert(
        String::from("E2E_MARKER_DIR"),
        root.join("markers").to_string_lossy().into_owned(),
    );
    base.insert(
        String::from("E2E_LOG_DIR"),
        root.join("logs").to_string_lossy().into_owned(),
    );
    let mut real_env: BTreeMap<String, String> = base.clone();
    real_env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    let mut wrapper_env: BTreeMap<String, String> = base;
    let path_value: String = if missing_git {
        root.join("emptybin").to_string_lossy().into_owned()
    } else {
        format!("{}:/usr/bin:/bin", root.join("bin").to_string_lossy())
    };
    wrapper_env.insert(String::from("PATH"), path_value);
    wrapper_env.insert(
        String::from("XDG_RUNTIME_DIR"),
        root.join("runtime").to_string_lossy().into_owned(),
    );
    return (real_env, wrapper_env);
}

/// What:
///  Build the live scenario repository record under one disposable root.
/// Why:
///  The workloads read its worktree,
///  Git directories,
///  environment maps and editor program paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repository: ScenarioRepository = { root, worktree, commonDir, gitDir, ... };
/// ```
pub(super) fn repository_for(
    root: &Path,
    real_env: BTreeMap<String, String>,
    wrapper_env: BTreeMap<String, String>,
) -> ScenarioRepository {
    let mut options: RepositoryOptions =
        crate::scenario_worker_plans_repository_options::repository_options(
            crate::scenario_worker_plans_repository_options::RepositoryOverrides {
                worktree: None,
                hooks: None,
                hook_events: None,
                hook_mode: None,
                signing: None,
                editor_trailer: None,
                after_commit_records: None,
                seed_files: Vec::new(),
            },
        );
    options.hooks = RepositoryHooks::None;
    options.worktree = RepositoryWorktree::Main;
    return ScenarioRepository {
        root: root.to_path_buf(),
        worktree: root.join("repo"),
        common_dir: root.join("repo").join(".git"),
        git_dir: root.join("repo").join(".git"),
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: root.join("bin").join("realgit"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("tools").join("editor"),
        scripted_editor_program: root.join("tools").join("scripted-editor"),
        service: ScenarioService {
            runtime: root.join("runtime"),
        },
        wrapper_env,
        real_env,
        options,
    };
}

/// What:
///  Read every file beneath the worktree excluding `.git`.
/// Why:
///  The captured final bytes of rewritten and tampered paths must match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(join(root, 'repo'), { withFileTypes: true })
/// ```
pub(super) fn worktree_files(root: &Path) -> Vec<(String, Vec<u8>)> {
    /// What:
    /// `walk` reads one directory and recurses into its subdirectories,
    /// collecting each file's relative path and bytes.
    /// Why:
    /// the reader must return every rewrite and tamper beneath the worktree,
    /// in one bounded pass.
    fn walk(
        root: &Path,
        current: &Path,
        found: &mut Vec<(String, Vec<u8>)>,
    ) {
        let reading = match fs::read_dir(current) {
            Ok(listing) => listing,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => panic!("worktree listing failed: {error}"),
        };
        let mut entries: Vec<(String, PathBuf, bool)> = Vec::new();
        for entry in reading {
            let item = entry.expect("a worktree entry is readable");
            entries.push((
                item.file_name().to_string_lossy().into_owned(),
                item.path(),
                item.file_type()
                    .expect("a worktree type is readable")
                    .is_dir(),
            ));
        }
        entries.sort_by(|left, right| return left.0.cmp(&right.0));
        for (name, path, is_directory) in entries {
            if is_directory {
                if name == ".git" {
                    continue;
                }
                walk(root, path.as_path(), found);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .expect("the worktree path is under the root")
                    .to_string_lossy()
                    .into_owned();
                let bytes = fs::read(&path).expect("a worktree file is readable");
                found.push((relative, bytes));
            }
        }
    }
    let mut found: Vec<(String, Vec<u8>)> = Vec::new();
    walk(
        root.join("repo").as_path(),
        root.join("repo").as_path(),
        &mut found,
    );
    return found;
}

/// What:
///  Read every final work record placement and text in sorted order.
/// Why:
///  Service claims and settled push records must retain exact identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(join(root, 'repo', '.git', 'monochromatic-git-policy-cli', 'work'), { recursive: true })
/// ```
pub(super) fn work_records(root: &Path) -> Vec<(String, String)> {
    /// What:
    /// `walk` reads one directory and recurses into its subdirectories,
    /// collecting each file's relative path and text.
    /// Why:
    /// the retained claim and push record identities are read from every file under the work folder.
    fn walk(
        base: &Path,
        current: &Path,
        found: &mut Vec<(String, String)>,
    ) {
        let reading = match fs::read_dir(current) {
            Ok(listing) => listing,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => panic!("work record listing failed: {error}"),
        };
        let mut entries: Vec<(String, PathBuf, bool)> = Vec::new();
        for entry in reading {
            let item = entry.expect("a work record entry is readable");
            entries.push((
                item.file_name().to_string_lossy().into_owned(),
                item.path(),
                item.file_type()
                    .expect("a work record type is readable")
                    .is_dir(),
            ));
        }
        entries.sort_by(|left, right| return left.0.cmp(&right.0));
        for (_name, path, is_directory) in entries {
            if is_directory {
                walk(base, path.as_path(), found);
            } else {
                let placement = path
                    .strip_prefix(base)
                    .expect("the record path is under the work directory")
                    .to_string_lossy()
                    .into_owned();
                let text = fs::read_to_string(&path).expect("a work record is UTF-8");
                found.push((placement, text));
            }
        }
    }
    let base: PathBuf = root
        .join("repo")
        .join(".git")
        .join("monochromatic-git-policy-cli")
        .join("work");
    let mut found: Vec<(String, String)> = Vec::new();
    walk(base.as_path(), base.as_path(), &mut found);
    return found;
}
