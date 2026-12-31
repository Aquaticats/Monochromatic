//! What:
//! The two scopes the toolchain commands work in (this repository's worktree,
//! or the machine-global scope under the per-user config directory),
//! and every path each scope uses,
//! computed from an injected environment.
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
/// Imports the owned operating-system text type,
/// whose borrowed sibling is `OsStr` and whose text-only cousin is `String`,
/// so `PATH` can be answered whatever bytes it holds.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the one place that says what the `.cache` folders are called.
use super::the_folder_names::{
    CACHE_DIRECTORY_NAME,
    EXPOSURE_DIRECTORY_NAME,
    LAUNCHER_DIRECTORY_NAME,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The file name of the plan in both scopes.
pub const PLAN_FILE_NAME: &str = "chromapm.plan.jsonc";

/// The file name of the lock in both scopes.
pub const LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// The generated declaration that carries the repository scope's tool environment,
/// relative to the worktree.
/// It is plain JSON under the gitignored `.cache` folder,
/// read by the environment launcher.
pub const REPO_TOOL_ENV_FILE_RELATIVE: &str = ".cache/chromapm.env.json";

/// The exposure directory of the repository scope,
/// relative to the worktree (the IDE launcher parses this value),
/// re-exported from the module that states the folder's name.
pub use super::the_folder_names::EXPOSURE_DIR_RELATIVE;

/// What:
/// An environment as plain data:
/// names to values,
/// empty values counted as unset.
/// Why:
/// Code that reads `HOME` or `CARGO_HOME` takes this instead of calling `std::env::var`,
/// so a test builds one from literals and the real process environment is read in exactly one place (`from_process`).
/// `PATH` is the one variable whose bytes the text type cannot always hold,
/// so it is read through `path_variable()` instead of `get()`,
/// and a value that is not text stays whole there rather than being skipped (issue 6803).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnvMap = Readonly<Record<string, string>>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EnvMap {
    /// Names to values.
    values: BTreeMap<String, String>,
    /// `PATH` as operating-system text,
    /// or `None` when the variable is not set or is empty.
    /// It is held apart from `values` because a list of directories keeps its meaning whatever bytes its entries are
    /// made of,
    /// and the text map cannot hold those bytes.
    path_variable: Option<OsString>,
}

/// What:
/// `const PATH_VARIABLE_NAME: &str = "PATH";` names the one variable every program finds its tools through.
/// Why:
/// `path_variable()` reads it as operating-system text,
/// so the name stands in one place and is spelled the same way by the reader and by the code that refuses a
/// text read of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_VARIABLE_NAME = 'PATH'
/// ```
pub const PATH_VARIABLE_NAME: &str = "PATH";

/// The methods of `EnvMap`.
impl EnvMap {
    /// The real process environment.
    /// A name or a value that is not valid UTF-8 is skipped:
    /// the map holds text,
    /// and `std::env::vars_os` is the reader that answers the bytes without refusing them.
    /// (`std::env::vars` panics on such a variable,
    /// which is what a `PATH` whose bytes are not text used to /// do to every toolchain command before issue 6803.)
    /// `PATH` is read as operating-system text as well,
    /// and a value that is not text is kept there,
    /// because a list of directories is useful whatever its bytes are.
    pub fn from_process() -> EnvMap {
        // What: this line is compiled for tests only, and it refuses a test that never stated that the process
        // environment is its subject.
        // Why: the variables read below name the person's own folders in a test process, so a test that reaches this
        //  reader would read and write that person's records (issue 6873); `EnvMap::from_pairs` is how a test hands in
        //  folders of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refuseUnlessStated();  // test builds only
        // ```
        #[cfg(test)]
        crate::test_scratch::stated_process_environment::refuse_unless_stated();
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in std::env::vars_os() {
            // What: `name.into_string()` answers `Ok(text)` for a value the text type can hold and
            // `Err(bytes)` for one it cannot; `if let (Ok(..), Ok(..))` reads the pair only when both are text.
            // Why: A variable that is not text is not one this map can hold, and a reader that panicked on it
            // would end every command instead of skipping one variable; `PATH` is kept in its own shape below.
            // The two results are held under names of their own, because a later reader has to see that they are
            // results rather than the variable's own bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [name, value] of envPairs()) {
            //   if (!isValidUtf8(name) || !isValidUtf8(value)) continue
            //   values.set(name, value)
            // }
            // ```
            let written_name = name.into_string();
            let written_value = value.into_string();
            if let (Ok(name_text), Ok(value_text)) = (written_name, written_value) {
                values.insert(name_text, value_text);
            }
        }
        // What: `std::env::var_os(...)` answers `PATH` as operating-system text, and `.filter(|value| ...)` drops an
        // empty value, which this map counts as unset the same way `get` does.
        // Why: One entry whose bytes are not text must not cost the rest of the list (issue 6803).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathVariable = process.env.PATH === '' ? undefined : process.env.PATH
        // ```
        let path_variable: Option<OsString> =
            std::env::var_os(PATH_VARIABLE_NAME).filter(|value| return !value.is_empty());
        return EnvMap {
            values,
            path_variable,
        };
    }

    /// An environment built from literal pairs (for tests).
    /// A `PATH` pair is held in the operating-system shape,
    /// so a fixture's list and the real one are read the same way.
    pub fn from_pairs(pairs: &[(&str, &str)]) -> EnvMap {
        let mut os_pairs: Vec<(&OsStr, &OsStr)> = Vec::new();
        for (name, value) in pairs {
            // What: `OsStr::new(...)` lends a text literal as operating-system text.
            // Why: One builder then serves both shapes, so a fixture's list and a real one cannot be read differently.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // osPairs.push([name, value])
            // ```
            os_pairs.push((OsStr::new(*name), OsStr::new(*value)));
        }
        return EnvMap::from_os_pairs(&os_pairs);
    }

    /// What:
    /// An environment built from operating-system pairs,
    /// for a test whose `PATH` holds bytes that are not text.
    /// Why:
    /// The case issue 6803 is about cannot be written with `&str`,
    /// and a fixture has to hand the builders such a list without touching the process environment of the test run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromOsPairs(pairs: [Buffer, Buffer][]): EnvMap
    /// ```
    pub fn from_os_pairs(pairs: &[(&OsStr, &OsStr)]) -> EnvMap {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        let mut path_variable: Option<OsString> = None;
        for (name, value) in pairs {
            // What: `name.to_str()` answers `Some(text)` for a name the text type can hold and `None` otherwise;
            // `value.to_str()` does the same for the value.
            // Why: The map holds text, so a pair that is not text is kept out of it, exactly as `from_process` does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nameText = isValidUtf8(name) ? name.toString() : undefined
            // ```
            let name_text: Option<&str> = name.to_str();
            let value_text: Option<&str> = value.to_str();
            if let (Some(written_name), Some(written_value)) = (name_text, value_text) {
                values.insert(written_name.to_string(), written_value.to_string());
            }
            // What: a `PATH` pair is kept in its own shape whatever its bytes are, and an empty one counts as unset.
            // Why: That is the one variable this map answers as operating-system text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (name.toString() === PATH_VARIABLE_NAME && value.length > 0) pathVariable = Buffer.from(value)
            // ```
            if name_text == Some(PATH_VARIABLE_NAME) && !value.is_empty() {
                path_variable = Some(value.to_os_string());
            }
        }
        return EnvMap {
            values,
            path_variable,
        };
    }

    /// The value of `name`,
    /// or `None` when it is unset or empty.
    /// `PATH` is the exception:
    /// its bytes need not be text,
    /// so this asks the process for it again rather than answering text it does not have (issue 6803).
    pub fn get(
        &self,
        name: &str,
    ) -> Option<&str> {
        if name == PATH_VARIABLE_NAME {
            return None;
        }
        return match self.values.get(name) {
            Some(value) if !value.is_empty() => Some(value.as_str()),
            _ => None,
        };
    }

    /// What:
    /// `pub fn path_variable(&self) -> Option<OsString>` answers `PATH` as operating-system text:
    /// `Some(bytes)` for a list that is there,
    /// and `None` for a variable that is not set or is empty.
    /// Why:
    /// A list of directories is the platform's own text,
    /// and one entry whose bytes are not valid UTF-8 is an entry like any other;
    /// a `&str` cannot carry those bytes,
    /// and reading the variable only through the text map would skip such a /// list or end the command (issue 6803).
    /// It answers a copy rather than a loan,
    /// because the field is private and the borrowed type cannot leave this
    /// module by reference into an owned value the caller keeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathVariable(): Buffer | undefined { return this.pathVariable }   // a copy of the bytes
    /// ```
    pub fn path_variable(&self) -> Option<OsString> {
        return self.path_variable.clone();
    }

    /// A copy with `name` set to `value`.
    pub fn with(
        &self,
        name: &str,
        value: &str,
    ) -> EnvMap {
        let mut values: BTreeMap<String, String> = self.values.clone();
        values.insert(name.to_string(), value.to_string());
        // What: a copy of `PATH` is kept in the operating-system shape, and an empty value counts as unset.
        // Why: The two shapes are read by different code, and a copy that set one and not the other would let them
        // disagree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathVariable = name === 'PATH' ? (value === '' ? undefined : Buffer.from(value)) : this.pathVariable
        // ```
        let mut path_variable: Option<OsString> = self.path_variable.clone();
        if name == PATH_VARIABLE_NAME {
            path_variable = match value.is_empty() {
                true => None,
                false => Some(OsString::from(value)),
            };
        }
        return EnvMap {
            values,
            path_variable,
        };
    }

    /// What:
    /// Every variable,
    /// for building a child process environment.
    /// Why:
    /// A program this tool starts has to see the same variables as the command that started it.
    /// Gotcha:
    /// `PATH` is in here as text only when its bytes are text,
    /// so a caller that builds a child's `PATH` must write it from `path_variable()` rather than pass this map on as
    /// it is (issue 6803).
    pub fn all(&self) -> &BTreeMap<String, String> {
        return &self.values;
    }
}

/// Which of the two scopes a command works in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeKind {
    /// This repository's worktree:
    /// `chromapm.plan.jsonc` and `chromapm.lock.json` at the root.
    Repo,
    /// The machine:
    /// the same two files in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain`.
    Global,
}

/// The methods of `ScopeKind`.
impl ScopeKind {
    /// What:
    /// `pub fn store_word(self) -> &'static str` answers the word this scope's store takes in a name a person reads:
    /// `repo` for a checkout's store and `global` for the machine-wide one.
    /// Why:
    /// One pair of cleanup units belongs to each store,
    /// and a unit's name carries its store's word so that one store's pair stands beside the other's rather than
    /// replacing it
    /// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    /// the section "`chromapm`'s cleanup unit is one pair per store").
    /// The word is read from the scope's own kind rather than from the store folder's name,
    /// because the folder is a path the account's data home decides
    /// and the kind is the one thing a name has to tell apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeWord(): 'repo' | 'global' { return this === 'repo' ? 'repo' : 'global' }
    /// ```
    pub fn store_word(self) -> &'static str {
        // What: `match self { ... }` picks the word of the one kind this scope is,
        //  and `&'static str` is a text literal inside the binary;
        //  its owning sibling `String` would allocate for a word that never changes.
        // Why: every name and every sentence about a store's pair asks this one place, so the two words cannot drift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this === 'repo') return 'repo'
        // return 'global'
        // ```
        return match self {
            // What: a checkout's store, `<data home>/monochromatic-dev/toolchain`.
            // Why: it is the scope every command started inside a worktree works in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'repo': return 'repo'
            // ```
            ScopeKind::Repo => "repo",
            // What: the machine-wide store, `<data home>/monochromatic-dev/toolchain-global`.
            // Why: it is the scope `--global` names, and `global` is the word that option and the printed commands
            //  already carry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'global': return 'global'
            // ```
            ScopeKind::Global => "global",
        };
    }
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
    /// Tool IDs whose complete set of commands is supplied by the system in this pass.
    pub(super) system_tools: BTreeMap<String, PathBuf>,
    /// Whether this run may build a tool from source here,
    /// which only `--compile-on-this-computer` sets.
    /// It is `false` in every scope this module builds,
    /// so a run nobody asked starts no compiler (`compiling_on_this_computer`).
    pub compile_on_this_computer: bool,
    /// Which scope this is.
    pub kind: ScopeKind,
    /// The worktree root (repository scope) or the config directory (global scope):
    /// plan and lock live here.
    pub root: PathBuf,
    /// The plan file people edit.
    pub plan_file: PathBuf,
    /// The lock file only chromapm writes.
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
    /// The generated declaration holding this scope's tool environment (`ANDROID_HOME` and the like),
    /// under the worktree's `.cache` folder.
    /// `None` for the machine-global scope:
    /// tool variables are exported in this repository's worktrees only
    /// (owner decision 2026-11-03T05:29:17-05:00),
    /// never machine-wide.
    pub tool_env_file: Option<PathBuf>,
    /// The directory postinstall links go to when the link names none.
    pub link_dir: PathBuf,
    /// The directory of per-tree launchers:
    /// copies of `chromapm` that warn when this tree's lock pins an older
    /// repository-published tool than the one that runs,
    /// then run the real binary.
    pub launcher_dir: PathBuf,
    /// The directory the `bin` CLI downloads into.
    pub toolchain_bin_dir: PathBuf,
    /// The `bin` CLI's configuration file.
    pub bin_config_file: PathBuf,
    /// Where this tool keeps its own records between runs:
    /// `<data home>/monochromatic-dev/chromapm`.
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
    /// Where the allowed copies of checkouts are kept:
    /// `<state home>/monochromatic-dev/allowed-lists`.
    pub allowed_lists_root: PathBuf,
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
/// under `<data home>/monochromatic-dev/chromapm` on a fresh account.
/// Each checkout contributes to the account's list of protected installations.
/// Why:
/// A record of the locks this tool has read or written belongs to the account and not to a scope,
/// so a machine-wide run and a run in a checkout read the same one,
/// and it hangs off the data home beside the toolchain roots so both scopes compute it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolStateDir = (env: EnvMap, home: string): string => join(dataHome(env, home), 'monochromatic-dev', 'chromapm')
/// ```
pub fn tool_state_dir(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return data_home(env, home)
        .join("monochromatic-dev")
        .join("chromapm");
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
        system_tools: BTreeMap::new(),
        compile_on_this_computer: false,
        kind: ScopeKind::Repo,
        root: root.to_path_buf(),
        other_scope_lock: Some(other_scope_lock),
        state_dir,
        plan_file: root.join(PLAN_FILE_NAME),
        lock_file: root.join(LOCK_FILE_NAME),
        // All writers for this scope serialize updates to its links on this inode.
        guard_file: root.join(".cache").join("chromapm.guard"),
        exposure_dir: root
            .join(CACHE_DIRECTORY_NAME)
            .join(EXPOSURE_DIRECTORY_NAME),
        exposure_dir_relative: EXPOSURE_DIR_RELATIVE.to_string(),
        tool_env_file: Some(root.join(REPO_TOOL_ENV_FILE_RELATIVE)),
        link_dir: root.join(".cache").join("monochromatic-git-policy-cli-bin"),
        launcher_dir: root
            .join(CACHE_DIRECTORY_NAME)
            .join(LAUNCHER_DIRECTORY_NAME),
        toolchain_bin_dir: toolchain_root.join("bin"),
        bin_config_file: toolchain_root.join("bin.config.json"),
        toolchain_root,
        other_toolchain_root,
        allowed_lists_root: super::where_a_persons_allowances_stand::allowed_lists_root(env, &home),
        home,
    });
}

/// What:
/// The machine-global scope.
/// Why:
/// Its plan and lock are the user's own files under the config directory;
/// payloads install under the data directory in `toolchain-global`,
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
        system_tools: BTreeMap::new(),
        compile_on_this_computer: false,
        kind: ScopeKind::Global,
        root: config_dir.clone(),
        // What: nothing to read back.
        // Why: a machine-wide scope knows no checkout,
        //  and a person who wants one read names it with `--lockfile`.
        other_scope_lock: None,
        state_dir,
        plan_file: config_dir.join(PLAN_FILE_NAME),
        lock_file: config_dir.join(LOCK_FILE_NAME),
        // All writers for this scope serialize updates to its links on this inode.
        guard_file: config_dir.join(".chromapm.guard"),
        exposure_dir: toolchain_root.join("exposure"),
        exposure_dir_relative: "exposure".to_string(),
        tool_env_file: None,
        link_dir: home.join(".local").join("bin"),
        launcher_dir: toolchain_root.join("launchers"),
        toolchain_bin_dir: toolchain_root.join("bin"),
        bin_config_file: toolchain_root.join("bin.config.json"),
        toolchain_root,
        other_toolchain_root,
        allowed_lists_root: super::where_a_persons_allowances_stand::allowed_lists_root(env, &home),
        home,
    });
}

/// What:
/// Where the account's own user units live,
/// which is `${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user`.
/// Why:
/// `setup` writes the two files that start one store's cleanup pass there,
/// and the folder is computed from the environment map a command already holds rather than from a read of the process,
/// so a test hands in a disposable home and no test writes this account's `~/.config`.
/// The manager reads that folder by itself,
/// so nothing has to name it to `systemctl`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const userUnitDirectory = (env: EnvMap, home: string): string => join(configHome(env, home), 'systemd', 'user')
/// ```
pub fn user_unit_directory(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    // What: `.join("systemd").join("user")` appends the two folder names systemd reads a user's units from.
    // Why: the nested spelling is what `systemctl --user` searches, and one join per segment keeps each name whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(configHome(env, home), 'systemd', 'user')
    // ```
    return config_home(env, home).join("systemd").join("user");
}

/// What:
/// Both toolchain roots a repository-published cargo tool can be installed under for this user:
/// the repository scope's,
/// `<data home>/monochromatic-dev/toolchain`,
/// and the machine-global one,
/// `<data home>/monochromatic-dev/toolchain-global`.
/// Why:
/// The registry prune runs as `chromapm cache delete`,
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
/// otherwise the nearest directory at or above `start` that holds `chromapm.plan.jsonc`.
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
        "no {PLAN_FILE_NAME} in {} or any parent directory; run chromapm inside the repository, \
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
