//! Where a release gate runs and where it writes its log.
//!
//! What:
//!  Holds the gate worktree and log path rules,
//!  the promptless Git settings,
//!  the checkout marker search and the environment variable answers.
//! Why:
//!  The launch and main tip commands must derive the same paths from options and environment
//!  as the TypeScript implementation captured in `fixtures/gate-scope/paths.json`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateRepositoryOf, gateLogDirectoryOf, gateWorktreePath } from './native-gate-paths.ts';
//! ```

/// Import the ordered environment map used by Git children.
///
/// What:
///     `BTreeMap` is Rust's ordered map;
///     its `HashMap` sibling would not sort the promptless settings deterministically.
/// Why:
///     the environment pair is compared as a mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Readonly<Record<string, string>>
/// ```
use std::collections::BTreeMap;
/// Import `Path` and `PathBuf` for lexical path resolution.
///
/// What:
///     `Path` is Rust's borrowed filesystem path;
///     `PathBuf` owns a joined or resolved path.
/// Why:
///     the checkout search and resolve helper operate on OS paths before producing strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsolute, join, resolve } from 'node:path';
/// ```
use std::path::Path;

/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     path search and filesystem lookup failures are reported through the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the existing lexical path resolver.
///
/// What:
///     `resolve_path` makes a path absolute and normalizes it without following symlinks.
/// Why:
///     the gate commands resolve relative paths as Node's `path.resolve` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// resolve(path);
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the Node-compatible POSIX path joiner.
///
/// What:
///     `join_posix` joins path parts with `node:path` rules.
/// Why:
///     captured paths resolve `.` and `..` segments the way Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(...parts);
/// ```
use git_policy_rented_try::guest_script_host_paths::join_posix;

/// Milliseconds a git step of a gate command may take.
///
/// What:
///     `GIT_DEADLINE_MILLISECONDS` is 600000 milliseconds.
/// Why:
///     a Git step still running after ten minutes will not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitDeadlineMilliseconds = 600_000;
/// ```
pub const GIT_DEADLINE_MILLISECONDS: u64 = 600_000;

/// The program every git step of a gate command runs.
///
/// What:
///     `GIT_PROGRAM` is the borrowed word `git`,
///     found on `PATH` by design.
/// Why:
///     every gate Git query uses plain `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gitProgram = 'git';
/// ```
pub const GIT_PROGRAM: &str = "git";

/// Path segments from the repository root to its worktrees folder.
///
/// What:
///     `GATE_WORKTREES_FOLDER_SEGMENTS` is the borrowed segment slice `.claude`,
///     `worktrees`.
/// Why:
///     a bare worktree name resolves under this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateWorktreesFolderSegments = ['.claude', 'worktrees'] as const;
/// ```
pub const GATE_WORKTREES_FOLDER_SEGMENTS: [&str; 2] = [".claude", "worktrees"];

/// The worktree the gate runs in when the caller names none.
///
/// What:
///     `DEFAULT_GATE_WORKTREE_NAME` is `gate-wrapper-next-alpha`.
/// Why:
///     this is the coordinator's recorded gate worktree name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultGateWorktreeName = 'gate-wrapper-next-alpha';
/// ```
pub const DEFAULT_GATE_WORKTREE_NAME: &str = "gate-wrapper-next-alpha";

/// Path segments from home to the gate log folder.
///
/// What:
///     `GATE_LOG_FOLDER_SEGMENTS` is `temp`,
///     `agent`,
///     `gate`.
/// Why:
///     gate logs belong under home scratch and never in the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateLogFolderSegments = ['temp', 'agent', 'gate'] as const;
/// ```
pub const GATE_LOG_FOLDER_SEGMENTS: [&str; 3] = ["temp", "agent", "gate"];

/// Environment variable naming the checkout a gate worktree belongs to.
///
/// What:
///     `REPOSITORY_ENVIRONMENT_VARIABLE` is `GIT_POLICY_GATE_REPOSITORY`.
/// Why:
///     it is read when `--repository` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const repositoryEnvironmentVariable = 'GIT_POLICY_GATE_REPOSITORY';
/// ```
pub const REPOSITORY_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_REPOSITORY";

/// Environment variable naming the gate log folder.
///
/// What:
///     `LOG_DIRECTORY_ENVIRONMENT_VARIABLE` is `GIT_POLICY_GATE_LOG_DIRECTORY`.
/// Why:
///     it is read when `--log-directory` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const logDirectoryEnvironmentVariable = 'GIT_POLICY_GATE_LOG_DIRECTORY';
/// ```
pub const LOG_DIRECTORY_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_LOG_DIRECTORY";

/// Environment variable naming the worktree a gate runs in.
///
/// What:
///     `GATE_WORKTREE_ENVIRONMENT_VARIABLE` is `GIT_POLICY_GATE_WORKTREE`.
/// Why:
///     main tip reads it when `--worktree` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateWorktreeEnvironmentVariable = 'GIT_POLICY_GATE_WORKTREE';
/// ```
pub const GATE_WORKTREE_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_WORKTREE";

/// Name marking a folder as a checkout root.
///
/// What:
///     `CHECKOUT_MARKER_NAME` is `.git`.
/// Why:
///     a directory under `.git` is a main checkout;
///     a file there is a worktree marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checkoutMarkerName = '.git';
/// ```
pub const CHECKOUT_MARKER_NAME: &str = ".git";

/// The two variables a git step is given so it never asks for a password.
///
/// What:
///     returns a map holding empty `GIT_ASKPASS` and `GIT_TERMINAL_PROMPT=0`.
/// Why:
///     a checkout that asked for a password would hold a command open with no terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const promptlessGitSettings = { GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' };
/// ```
pub fn promptless_git_settings() -> BTreeMap<String, String> {
    let mut settings: BTreeMap<String, String> = BTreeMap::new();
    settings.insert(String::from("GIT_ASKPASS"), String::new());
    settings.insert(String::from("GIT_TERMINAL_PROMPT"), String::from("0"));
    return settings;
}

/// The part of a process environment that moves where a gate runs or writes.
///
/// What:
///     `GatePathEnvironment` owns the three optional environment values;
///     a `BTreeMap` sibling would lose their names and allow unknown keys.
/// Why:
///     the path functions read only these three variables and tests construct them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GatePathEnvironment = {
///   GIT_POLICY_GATE_REPOSITORY?: string;
///   GIT_POLICY_GATE_LOG_DIRECTORY?: string;
///   GIT_POLICY_GATE_WORKTREE?: string;
/// };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GatePathEnvironment {
    /// The checkout named by `GIT_POLICY_GATE_REPOSITORY`.
    pub repository: Option<String>,
    /// The log folder named by `GIT_POLICY_GATE_LOG_DIRECTORY`.
    pub log_directory: Option<String>,
    /// The worktree named by `GIT_POLICY_GATE_WORKTREE`.
    pub worktree: Option<String>,
}

/// The folder the gate logs are written to when nothing names another.
///
/// What:
///     joins the home folder with `temp`,
///     `agent` and `gate`.
/// Why:
///     every recorded gate log belongs under home scratch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function defaultGateLogDirectory({ home }): string {
///   return join(home, 'temp', 'agent', 'gate');
/// }
/// ```
pub fn default_gate_log_directory(home: &str) -> String {
    return join_posix(&[
        home.to_string(),
        String::from(GATE_LOG_FOLDER_SEGMENTS[0]),
        String::from(GATE_LOG_FOLDER_SEGMENTS[1]),
        String::from(GATE_LOG_FOLDER_SEGMENTS[2]),
    ]);
}

/// The worktree a gate runs in.
///
/// What:
///     returns an absolute path as resolved,
///     or joins the resolved repository with `.claude`,
///     `worktrees` and the bare name.
/// Why:
///     a caller may point a gate at a worktree outside the repository folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateWorktreePath({ repository, worktree }): string {
///   if (isAbsolute(worktree)) return resolve(worktree);
///   return join(resolve(repository), '.claude', 'worktrees', worktree);
/// }
/// ```
pub fn gate_worktree_path(
    repository: &str,
    worktree: &str,
) -> Result<String, NativeGateError> {
    if Path::new(worktree).is_absolute() {
        return resolve_to_text(Path::new(worktree));
    }
    let resolved_repository: String = resolve_to_text(Path::new(repository))?;
    return Ok(join_posix(&[
        resolved_repository,
        String::from(GATE_WORKTREES_FOLDER_SEGMENTS[0]),
        String::from(GATE_WORKTREES_FOLDER_SEGMENTS[1]),
        worktree.to_string(),
    ]));
}

/// The log file of one gate.
///
/// What:
///     resolves the log directory and appends `<unit>.log`.
/// Why:
///     a verdict finds the log by the gate unit's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLogPath({ logDirectory, unitName }): string {
///   return join(resolve(logDirectory), `${unitName}.log`);
/// }
/// ```
pub fn gate_log_path(
    log_directory: &str,
    unit_name: &str,
) -> Result<String, NativeGateError> {
    let resolved_directory: String = resolve_to_text(Path::new(log_directory))?;
    return Ok(join_posix(&[
        resolved_directory,
        format!("{unit_name}.log"),
    ]));
}

/// Resolve a path to text or report its failure as a gate refusal.
///
/// What:
///     wraps `resolve_path` and converts I/O or non-UTF-8 failure into `NativeGateError`.
/// Why:
///     the gate commands report path failures as refusals rather than panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path)
/// ```
fn resolve_to_text(path: &Path) -> Result<String, NativeGateError> {
    match resolve_path(path) {
        Ok(resolved) => {
            return Ok(resolved.to_string_lossy().into_owned());
        }
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the path {} could not be resolved: {}",
                path.display(),
                error
            )));
        }
    }
}

/// What one path is.
///
/// What:
///     `PathKind` is `Missing`,
///     `Folder` or `Other`;
///     its sibling a string would allow spellings no caller expects.
/// Why:
///     the checkout search and the package check branch on these three answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'missing' | 'folder' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// The kernel said the path is not there.
    Missing,
    /// The path is a directory.
    Folder,
    /// The path is present and is not a directory.
    Other,
}

/// Tells whether an I/O error means the path is absent.
///
/// What:
///     returns true for `NotFound` and `NotADirectory`;
///     its sibling a string code check would parse formatted errors.
/// Why:
///     a missing parent path ends the checkout search like an absent marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissingPathError({ error }): boolean {
///   return error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// }
/// ```
pub fn is_missing_path_error(error: &std::io::Error) -> bool {
    return error.kind() == std::io::ErrorKind::NotFound
        || error.kind() == std::io::ErrorKind::NotADirectory;
}

/// Tells what one path is without failing when it is not there.
///
/// What:
///     calls `std::fs::metadata` and maps missing paths to `Missing`,
///     directories to `Folder` and other entries to `Other`;
///     any other error becomes a refusal naming the path.
/// Why:
///     the checkout search needs the three-way answer without exceptions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function pathKindOf({ path }): Promise<PathKind>
/// ```
pub fn path_kind_of(path: &str) -> Result<PathKind, NativeGateError> {
    match std::fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                return Ok(PathKind::Folder);
            }
            return Ok(PathKind::Other);
        }
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(PathKind::Missing);
            }
            return Err(NativeGateError::new(format!(
                "the path {path} could not be looked at, so what it is stays unknown: {error}"
            )));
        }
    }
}

/// What the search for a checkout found.
///
/// What:
///     `CheckoutSearch` is `Found` with the checkout path or `None`;
///     its sibling an optional path would collapse the two named outcomes.
/// Why:
///     callers report a missing checkout in their own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutSearch = { kind: 'found'; checkout: string } | { kind: 'none' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckoutSearch {
    /// A checkout was found.
    Found {
        /// Absolute path of that checkout.
        checkout: String,
    },
    /// No folder at or above the start holds a marker folder.
    None,
}

/// The main checkout a folder belongs to.
///
/// What:
///     iterates from the resolved start folder to the filesystem root,
///     returning the first folder whose `.git` is a directory,
///     skipping worktree marker files.
/// Why:
///     this repository's wrapper refuses Git commands outside the checkout root,
///     so the search reads folder entries rather than asking Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function repositoryHoldingCheckout({ from }): Promise<CheckoutSearch>
/// ```
pub fn repository_holding_checkout(from: &str) -> Result<CheckoutSearch, NativeGateError> {
    let mut folder: String = resolve_to_text(Path::new(from))?;
    loop {
        let marker: String = join_posix(&[folder.clone(), String::from(CHECKOUT_MARKER_NAME)]);
        if path_kind_of(marker.as_str())? == PathKind::Folder {
            return Ok(CheckoutSearch::Found {
                checkout: folder,
            });
        }
        let above: String = join_posix(&[folder.clone(), String::from("..")]);
        if above == folder {
            return Ok(CheckoutSearch::None);
        }
        folder = above;
    }
}

/// The checkout the gate worktree belongs to.
///
/// What:
///     takes the named option,
///     then the repository environment variable,
///     then the nearest checkout folder above `from`,
///     and refuses when nothing names one.
/// Why:
///     a gate started from any worktree finds the main checkout it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function gateRepositoryOf({ environment, named, from }): Promise<string>
/// ```
pub fn gate_repository_of(
    environment: &GatePathEnvironment,
    named: Option<&str>,
    from: &str,
) -> Result<String, NativeGateError> {
    let from_option: Option<&str> = match named {
        Some(value) => Some(value),
        None => environment.repository.as_deref(),
    };
    if let Some(value) = from_option
        && !value.is_empty()
    {
        return resolve_to_text(Path::new(value));
    }
    let found: CheckoutSearch = repository_holding_checkout(from)?;
    match found {
        CheckoutSearch::Found {
            checkout,
        } => {
            return Ok(checkout);
        }
        CheckoutSearch::None => {
            let resolved: String = resolve_to_text(Path::new(from))?;
            return Err(NativeGateError::new(format!(
                "no folder above {resolved} holds a {CHECKOUT_MARKER_NAME} folder, so the checkout a gate worktree belongs to is unknown; pass --repository <path> or set {REPOSITORY_ENVIRONMENT_VARIABLE}."
            )));
        }
    }
}

/// The folder a gate's log is written to.
///
/// What:
///     takes the named option,
///     then the log-directory environment variable,
///     then the home-derived default,
///     with an empty given value falling through to the default.
/// Why:
///     gate logs stay in one recorded location unless a caller moves them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLogDirectoryOf({ environment, home, named }): string
/// ```
pub fn gate_log_directory_of(
    environment: &GatePathEnvironment,
    home: &str,
    named: Option<&str>,
) -> Result<String, NativeGateError> {
    let from_option: Option<&str> = match named {
        Some(value) => Some(value),
        None => environment.log_directory.as_deref(),
    };
    if let Some(value) = from_option
        && !value.is_empty()
    {
        return resolve_to_text(Path::new(value));
    }
    return Ok(default_gate_log_directory(home));
}

/// The worktree a gate runs in when the command line names none.
///
/// What:
///     returns the environment value unless absent or empty,
///     and the recorded default otherwise.
/// Why:
///     main tip lets the environment name its gate worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateWorktreeNameOf({ environment }): string
/// ```
pub fn gate_worktree_name_of(environment: &GatePathEnvironment) -> String {
    let named: Option<&str> = environment.worktree.as_deref();
    return match named {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => String::from(DEFAULT_GATE_WORKTREE_NAME),
    };
}

/// Read the three gate path environment variables from this process.
///
/// What:
///     maps each missing variable to `None` and a set variable to `Some(value)`.
/// Why:
///     launch and main tip read their defaults from the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
pub fn gate_path_environment_from_process() -> GatePathEnvironment {
    return GatePathEnvironment {
        repository: std::env::var(REPOSITORY_ENVIRONMENT_VARIABLE).ok(),
        log_directory: std::env::var(LOG_DIRECTORY_ENVIRONMENT_VARIABLE).ok(),
        worktree: std::env::var(GATE_WORKTREE_ENVIRONMENT_VARIABLE).ok(),
    };
}

/// Copy this process's environment into an ordered map.
///
/// What:
///     reads every OS environment entry into a `BTreeMap` with lossy UTF-8 text;
///     its sibling a live iterator would borrow the environment across a child start.
/// Why:
///     a Git child gets this process's variables plus the promptless settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...process.env, ...promptlessGitSettings }
/// ```
pub fn process_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars_os() {
        environment.insert(
            name.to_string_lossy().into_owned(),
            value.to_string_lossy().into_owned(),
        );
    }
    return environment;
}
