//! What:
//! The two scopes the toolchain commands work in (this repository's worktree,
//! or the machine-global scope
//!           under the per-user config directory),
//! and every path each scope uses,
//! computed from an injected
//!           environment.
//! Why:
//! Tests pass a disposable home and a fake environment,
//! so no test reads or writes the real `~/.config`,
//!           `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scope.ts
//! export function repoScope(root: string, env: EnvMap): Scope
//! export function globalScope(env: EnvMap): Scope
//! ```

/// Imports the sorted map the environment is held in (sorted so child-process environments are deterministic).
use std::collections::BTreeMap;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The file name of the plan in both scopes.
pub const PLAN_FILE_NAME: &str = "toolchain.plan.jsonc";

/// The file name of the lock in both scopes.
pub const LOCK_FILE_NAME: &str = "toolchain.lock.json";

/// The generated mise fragment that carries the repository scope's tool environment,
/// relative to the worktree.
/// Mise reads every file of `.config/mise/conf.d` in name order;
/// the `.local.` part keeps it out of git (the `*.local.*` ignore pattern),
/// the way `10-bin.local.toml` is.
pub const REPO_MISE_ENV_FILE_RELATIVE: &str = ".config/mise/conf.d/30-toolchain-env.local.toml";

/// The exposure directory of the repository scope,
/// relative to the worktree (the IDE launcher parses this value).
pub const EXPOSURE_DIR_RELATIVE: &str = ".cache/toolchain-bin";

/// What:
/// An environment as plain data:
/// names to values,
/// empty values counted as unset.
/// Why:
/// Code that reads `HOME` or `CARGO_HOME` takes this instead of calling `std::env::var`,
/// so a test builds
///           one from literals and the real process environment is read in exactly one place (`from_process`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvMap = Readonly<Record<string, string>>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EnvMap {
    /// Names to values.
    values: BTreeMap<String, String>,
}

/// The methods of `EnvMap`.
impl EnvMap {
    /// The real process environment (variables that are not valid UTF-8 are skipped).
    pub fn from_process() -> EnvMap {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in std::env::vars() {
            values.insert(name, value);
        }
        return EnvMap {
            values,
        };
    }

    /// An environment built from literal pairs (for tests).
    pub fn from_pairs(pairs: &[(&str, &str)]) -> EnvMap {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in pairs {
            values.insert((*name).to_string(), (*value).to_string());
        }
        return EnvMap {
            values,
        };
    }

    /// The value of `name`,
    /// or `None` when it is unset or empty.
    pub fn get(
        &self,
        name: &str,
    ) -> Option<&str> {
        return match self.values.get(name) {
            Some(value) if !value.is_empty() => Some(value.as_str()),
            _ => None,
        };
    }

    /// A copy with `name` set to `value`.
    pub fn with(
        &self,
        name: &str,
        value: &str,
    ) -> EnvMap {
        let mut values: BTreeMap<String, String> = self.values.clone();
        values.insert(name.to_string(), value.to_string());
        return EnvMap {
            values,
        };
    }

    /// Every variable,
    /// for building a child process environment.
    pub fn all(&self) -> &BTreeMap<String, String> {
        return &self.values;
    }
}

/// Which of the two scopes a command works in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeKind {
    /// This repository's worktree:
    /// `toolchain.plan.jsonc` and `toolchain.lock.json` at the root.
    Repo,
    /// The machine:
    /// the same two files in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain`.
    Global,
}

/// What:
/// Every path one scope reads or writes.
/// Why:
/// Commands take a `Scope` and never build a path from the environment themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scope = { kind: 'repo' | 'global'; root: string; planFile: string; lockFile: string; ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    /// Which scope this is.
    pub kind: ScopeKind,
    /// The worktree root (repository scope) or the config directory (global scope):
    /// plan and lock live here.
    pub root: PathBuf,
    /// The plan file people edit.
    pub plan_file: PathBuf,
    /// The lock file only mpm-shadow writes.
    pub lock_file: PathBuf,
    /// The file whose OS lock serializes mutations of the plan's lock in this scope.
    pub guard_file: PathBuf,
    /// Where tool payloads are installed (`.../monochromatic-dev/toolchain` or `toolchain-global`).
    pub toolchain_root: PathBuf,
    /// The lock file of the other scope,
    /// where one scope can name it:
    /// a repository scope reads the machine-wide scope's lock,
    /// and the machine-wide scope has no list of the checkouts to read back.
    pub other_scope_lock: Option<PathBuf>,
    /// The toolchain root of the other scope:
    /// `toolchain-global` for the repository scope,
    /// `toolchain` for the global scope.
    /// This repository's own tools are one set across both roots:
    /// the newest finished copy wins wherever it is.
    pub other_toolchain_root: PathBuf,
    /// The directory of links to every declared bin.
    pub exposure_dir: PathBuf,
    /// The exposure directory as the IDE launcher reads it:
    /// relative to the worktree in the repository scope.
    pub exposure_dir_relative: String,
    /// The generated mise fragment holding this scope's tool environment (`ANDROID_HOME` and the like),
    /// in the `conf.d` directory mise reads for the worktree.
    /// `None` for the machine-global scope:
    /// tool variables are exported in this repository's worktrees only
    /// (owner decision 2026-11-03T05:29:17-05:00),
    /// never machine-wide.
    pub mise_env_file: Option<PathBuf>,
    /// The directory postinstall links go to when the link names none.
    pub link_dir: PathBuf,
    /// The directory of per-tree launchers:
    /// copies of `mpm-shadow` that warn when this tree's lock pins an older
    /// repository-published tool than the one that runs,
    /// then run the real binary.
    pub launcher_dir: PathBuf,
    /// The directory the `bin` CLI downloads into.
    pub toolchain_bin_dir: PathBuf,
    /// The `bin` CLI's configuration file.
    pub bin_config_file: PathBuf,
    /// Where this tool keeps its own records between runs:
    /// `<data home>/monochromatic-dev/mpm-shadow`.
    /// It is not the scope's own folder,
    /// because what it holds is about the account rather than about one scope's lock,
    /// and a machine-wide run and a checkout's run have to read the same records.
    /// It hangs off the data home rather than the state home,
    /// because this tool's `XDG_STATE_HOME` is unset on this machine and a folder it invented would be one nobody
    /// looks in;
    /// the data home already holds the toolchain roots,
    /// so both scopes find it the same way.
    pub state_dir: PathBuf,
    /// The user's home directory.
    pub home: PathBuf,
}

/// What:
/// The user's home directory from `HOME`,
/// or `USERPROFILE` on Windows.
/// Why:
/// The data and config defaults hang off it;
/// a missing home is a configuration error naming both variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function homeDir(env: EnvMap): string  // throws when unset
/// ```
pub fn home_dir(env: &EnvMap) -> Result<PathBuf, ToolchainError> {
    if let Some(home) = env.get("HOME") {
        return Ok(PathBuf::from(home));
    }
    if let Some(profile) = env.get("USERPROFILE") {
        return Ok(PathBuf::from(profile));
    }
    return Err(ToolchainError::config(
        "neither HOME nor USERPROFILE is set, so the user's directories cannot be found",
    ));
}

/// `${XDG_DATA_HOME:-$HOME/.local/share}`.
fn data_home(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return match env.get("XDG_DATA_HOME") {
        Some(directory) => PathBuf::from(directory),
        None => home.join(".local").join("share"),
    };
}

/// What:
/// Where this tool keeps the records it reads again on the next run,
/// which is `<data home>/monochromatic-dev/mpm-shadow`.
/// Why:
/// A record of the locks this tool has read or written belongs to the account and not to a scope,
/// so a machine-wide run and a run in a checkout read the same one,
/// and it hangs off the data home beside the toolchain roots so both scopes compute it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolStateDir = (env: EnvMap, home: string): string => join(dataHome(env, home), 'monochromatic-dev', 'mpm-shadow')
/// ```
pub fn tool_state_dir(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return data_home(env, home).join("monochromatic-dev").join("mpm-shadow");
}

/// `${XDG_CONFIG_HOME:-$HOME/.config}`.
fn config_home(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return match env.get("XDG_CONFIG_HOME") {
        Some(directory) => PathBuf::from(directory),
        None => home.join(".config"),
    };
}

/// What:
/// The scope of the worktree at `root`.
/// Why:
/// Plan and lock sit at the worktree root;
/// the guard file sits in the gitignored `.cache`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function repoScope(root: string, env: EnvMap): Scope
/// ```
pub fn repo_scope(
    root: &Path,
    env: &EnvMap,
) -> Result<Scope, ToolchainError> {
    let home: PathBuf = home_dir(env)?;
    let toolchain_root: PathBuf = data_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain");
    let other_toolchain_root: PathBuf = data_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain-global");
    let state_dir: PathBuf = tool_state_dir(env, &home);
    // What: the machine-wide scope's lock, which the same account's managers install for as well as this checkout's.
    // Why: a pnpm package, a uv tool, a rustup toolchain and a `bin` program are one install for the account,
    //  so a checkout that drops a row must not take the install a machine-wide plan still declares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // otherScopeLock: join(configHome, 'monochromatic-dev', 'toolchain', LOCK_FILE_NAME)
    // ```
    let other_scope_lock: PathBuf = config_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain")
        .join(LOCK_FILE_NAME);
    return Ok(Scope {
        kind: ScopeKind::Repo,
        root: root.to_path_buf(),
        other_scope_lock: Some(other_scope_lock),
        state_dir,
        plan_file: root.join(PLAN_FILE_NAME),
        lock_file: root.join(LOCK_FILE_NAME),
        guard_file: root.join(".cache").join("toolchain.guard"),
        exposure_dir: root.join(".cache").join("toolchain-bin"),
        exposure_dir_relative: EXPOSURE_DIR_RELATIVE.to_string(),
        mise_env_file: Some(root.join(REPO_MISE_ENV_FILE_RELATIVE)),
        link_dir: root.join(".cache").join("monochromatic-git-policy-cli-bin"),
        launcher_dir: root.join(".cache").join("toolchain-launchers"),
        toolchain_bin_dir: toolchain_root.join("bin"),
        bin_config_file: toolchain_root.join("bin.config.json"),
        toolchain_root,
        other_toolchain_root,
        home,
    });
}

/// What:
/// The machine-global scope.
/// Why:
/// Its plan and lock are the user's own files under the config directory;
/// payloads install under the data
///           directory in `toolchain-global`,
/// apart from the repository scope's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function globalScope(env: EnvMap): Scope
/// ```
pub fn global_scope(env: &EnvMap) -> Result<Scope, ToolchainError> {
    let home: PathBuf = home_dir(env)?;
    let config_dir: PathBuf = config_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain");
    let toolchain_root: PathBuf = data_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain-global");
    let other_toolchain_root: PathBuf = data_home(env, &home)
        .join("monochromatic-dev")
        .join("toolchain");
    let state_dir: PathBuf = tool_state_dir(env, &home);
    return Ok(Scope {
        kind: ScopeKind::Global,
        root: config_dir.clone(),
        // What: nothing to read back.
        // Why: a machine-wide scope knows no checkout,
        //  and a person who wants one read names it with `--lock`.
        other_scope_lock: None,
        state_dir,
        plan_file: config_dir.join(PLAN_FILE_NAME),
        lock_file: config_dir.join(LOCK_FILE_NAME),
        guard_file: config_dir.join(".toolchain.guard"),
        exposure_dir: toolchain_root.join("exposure"),
        exposure_dir_relative: "exposure".to_string(),
        mise_env_file: None,
        link_dir: home.join(".local").join("bin"),
        launcher_dir: toolchain_root.join("launchers"),
        toolchain_bin_dir: toolchain_root.join("bin"),
        bin_config_file: toolchain_root.join("bin.config.json"),
        toolchain_root,
        other_toolchain_root,
        home,
    });
}

/// What:
/// Both toolchain roots a repository-published cargo tool can be installed under for this user:
/// the repository scope's,
/// `<data home>/monochromatic-dev/toolchain`,
/// and the machine-global one,
/// `<data home>/monochromatic-dev/toolchain-global`.
/// Why:
/// The registry prune runs as the `mpm` shim,
/// which knows no scope and no worktree,
/// yet must read the version-keyed install records of every root `install` writes to.
/// Both roots come from the environment alone,
/// so no plan or repository is needed.
/// An environment with neither `HOME` nor `USERPROFILE` has no roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainRoots(env: EnvMap): string[]
/// ```
pub fn toolchain_roots(env: &EnvMap) -> Vec<PathBuf> {
    let Ok(home) = home_dir(env) else {
        return Vec::new();
    };
    let base: PathBuf = data_home(env, &home).join("monochromatic-dev");
    return vec![base.join("toolchain"), base.join("toolchain-global")];
}

/// What:
/// Finds the worktree root:
/// `MONOCHROMATIC_WORKTREE_ROOT` when set,
/// otherwise the nearest directory at or
///           above `start` that holds `toolchain.plan.jsonc`.
/// Why:
/// The IDE launcher and a person at a shell both start somewhere inside the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findRepoRoot(start: string, env: EnvMap): string  // throws when none
/// ```
pub fn find_repo_root(
    start: &Path,
    env: &EnvMap,
) -> Result<PathBuf, ToolchainError> {
    if let Some(root) = env.get("MONOCHROMATIC_WORKTREE_ROOT") {
        return Ok(PathBuf::from(root));
    }
    for directory in start.ancestors() {
        if directory.join(PLAN_FILE_NAME).is_file() {
            return Ok(directory.to_path_buf());
        }
    }
    return Err(ToolchainError::config(format!(
        "no {PLAN_FILE_NAME} in {} or any parent directory; run mpm-shadow inside the repository, \
         set MONOCHROMATIC_WORKTREE_ROOT, or use --global",
        shown_in_a_sentence(start)
    )));
}

/// The scope for a command:
/// the global scope when `global` is set,
/// otherwise the repository scope found from `start`.
pub fn resolve_scope(
    global: bool,
    start: &Path,
    env: &EnvMap,
) -> Result<Scope, ToolchainError> {
    if global {
        return global_scope(env);
    }
    let root: PathBuf = find_repo_root(start, env)?;
    return repo_scope(&root, env);
}
