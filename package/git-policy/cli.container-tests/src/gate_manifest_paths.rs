//! What:
//!  Where a release gate runs and where it writes its log,
//!  the path checks and the environment and option selection around them.
//! Why:
//!  A bare worktree name is looked up under this repository's `.claude/worktrees`
//!  folder,
//!  an absolute path is taken as given,
//!  and the log folder belongs under the home directory's scratch tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-paths.ts
//! ```

/// What:
///  `std::collections::BTreeMap` is the standard ordered string map;
///  its sibling `HashMap` has no stable iteration order.
/// Why:
///  The gate path helpers read named environment variables from one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Readonly<Record<string, string | undefined>>;
/// ```
use std::collections::BTreeMap;
/// What:
///  `std::fs` is the standard library's synchronous file-system module.
/// Why:
///  `pathKindOf` stats one path without failing when it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `std::path::Path` is Rust's borrowed path type;
///  its sibling `PathBuf` owns a path buffer.
/// Why:
///  The absolute check and the shared lexical resolver take a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAbsolute, join, resolve } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `GateManifestIoError` wraps a path-resolution operating-system failure.
/// Why:
///  Resolving a relative path against a missing working directory is reported
///  through the same error wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GateManifestIoError } from './gate-manifest-io-error.ts';
/// ```
use crate::gate_manifest_io_error::GateManifestIoError;
/// What:
///  `NativeGateError` is the gate command refusal whose name and sentence the
///  fixtures record.
/// Why:
///  A path that exists but cannot be statted refuses with this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// What:
///  `join_posix(parts)` joins path parts with Node's POSIX rules.
/// Why:
///  Rust's `Path::join` treats an absolute second part differently and keeps
///  `..`,
///  so the captured Node path text needs the shared POSIX join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use crate::guest_script_host_paths::join_posix;
/// What:
///  `resolve_path(path)` makes a path absolute lexically without touching the
///  file system.
/// Why:
///  Node's `path.resolve` normalizes `.` and `..` without requiring the path to
///  exist,
///  and the shared helper already matches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use crate::release_smoke_paths::resolve_path;
/// What:
///  `is_missing` and `is_not_a_directory` name the operating-system answers for
///  absent and wrong-shaped paths.
/// Why:
///  Reusing the shared error-code module keeps one spelling of those codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMissing, isNotADirectory } from './file-error-codes.ts';
/// ```
use crate::scope_accounting_file_error_codes::{
    is_missing,
    is_not_a_directory,
};

/// What:
///  Milliseconds a Git step of a gate command may take.
/// Why:
///  One bound covers the three Git steps and stops a command that will not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitDeadlineMilliseconds = 600_000;
/// ```
pub const GIT_DEADLINE_MILLISECONDS: u64 = 600_000;
/// What:
///  The program every Git step of a gate command runs.
/// Why:
///  The wrapper's `git` on `PATH` is the one captured behavior uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitProgram = 'git';
/// ```
pub const GIT_PROGRAM: &str = "git";
/// What:
///  The two variables a Git step is given so it never asks for a password.
/// Why:
///  A checkout that asked for one would wait with no terminal to answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const promptlessGitSettings = { GIT_ASKPASS: '', GIT_TERMINAL_PROMPT: '0' };
/// ```
pub const PROMPTLESS_GIT_SETTINGS: [(&str, &str); 2] =
    [("GIT_ASKPASS", ""), ("GIT_TERMINAL_PROMPT", "0")];
/// What:
///  Path segments of the folder every agent worktree lives in.
/// Why:
///  A bare worktree name resolves below the checkout's `.claude/worktrees` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateWorktreesFolderSegments = ['.claude', 'worktrees'] as const;
/// ```
pub const GATE_WORKTREES_FOLDER_SEGMENTS: [&str; 2] = [".claude", "worktrees"];
/// What:
///  Name of the coordinator's default gate worktree.
/// Why:
///  A caller that names none runs in that worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGateWorktreeName = 'gate-wrapper-next-alpha';
/// ```
pub const DEFAULT_GATE_WORKTREE_NAME: &str = "gate-wrapper-next-alpha";
/// What:
///  Path segments below the home directory for recorded gate logs.
/// Why:
///  Scratch logs stay out of the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateLogFolderSegments = ['temp', 'agent', 'gate'] as const;
/// ```
pub const GATE_LOG_FOLDER_SEGMENTS: [&str; 3] = ["temp", "agent", "gate"];
/// What:
///  Environment variable naming the checkout a gate worktree belongs to.
/// Why:
///  It is read when `--repository` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryEnvironmentVariable = 'GIT_POLICY_GATE_REPOSITORY';
/// ```
pub const REPOSITORY_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_REPOSITORY";
/// What:
///  Environment variable naming the folder gate logs are written to.
/// Why:
///  It is read when `--log-directory` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const logDirectoryEnvironmentVariable = 'GIT_POLICY_GATE_LOG_DIRECTORY';
/// ```
pub const LOG_DIRECTORY_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_LOG_DIRECTORY";
/// What:
///  Environment variable naming the worktree a gate runs in.
/// Why:
///  It is read when `--worktree` is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateWorktreeEnvironmentVariable = 'GIT_POLICY_GATE_WORKTREE';
/// ```
pub const GATE_WORKTREE_ENVIRONMENT_VARIABLE: &str = "GIT_POLICY_GATE_WORKTREE";
/// What:
///  Name of the entry that marks a checkout root.
/// Why:
///  A main checkout holds a `.git` folder and a worktree holds a `.git` file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkoutMarkerName = '.git';
/// ```
pub const CHECKOUT_MARKER_NAME: &str = ".git";

/// What:
///  What one path is:
///  absent,
///  a folder,
///  or something else.
/// Why:
///  The checkout search and the path check both need this three-way answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'missing' | 'folder' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// What:
    ///  `Missing` is the kernel saying the path is not there.
    /// Why:
    ///  A missing checkout marker is passed over while the search walks upward.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'missing'
    /// ```
    Missing,
    /// What:
    ///  `Folder` is a directory after following symbolic links.
    /// Why:
    ///  A `.git` folder marks the main checkout the search found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'folder'
    /// ```
    Folder,
    /// What:
    ///  `Other` is any present non-folder entry,
    ///  including a worktree `.git` file.
    /// Why:
    ///  A worktree marker file is skipped so the main checkout above it wins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'other'
    /// ```
    Other,
}

/// What:
///  What the upward search for a checkout found.
/// Why:
///  A caller receives either the nearest checkout path or the fact none was found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutSearch = { kind: 'found'; checkout: string } | { kind: 'none' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckoutSearch {
    /// What:
    ///  `Found { checkout }` carries the nearest checkout root.
    /// Why:
    ///  The gate repository default is that checkout's absolute path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'found', checkout }
    /// ```
    Found {
        /// What:
        ///  `checkout: String` is the absolute checkout path;
        ///  its sibling `&str` would not own the found path.
        /// Why:
        ///  The caller keeps the path past the search.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// checkout: string;
        /// ```
        checkout: String,
    },
    /// What:
    ///  `None` says no folder above the starting folder held a `.git` folder.
    /// Why:
    ///  A caller outside every checkout must name one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'none' }
    /// ```
    None,
}

/// What:
///  `join_parts(parts)` joins borrowed path parts with Node's POSIX rules.
/// Why:
///  The three path functions share one conversion into the existing join helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinParts(parts: readonly string[]): string {
///   return path.posix.join(...parts);
/// }
/// ```
fn join_parts(parts: &[&str]) -> String {
    // What: `owned` holds each borrowed part as an owned string for the shared helper.
    // Why:
    //  `join_posix` takes owned strings and ignores empty parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned: string[] = parts.map((part) => String(part));
    // ```
    let mut owned: Vec<String> = Vec::new();
    for part in parts {
        // What: `.to_string()` allocates an owned copy of the borrowed part.
        // Why:
        //  The shared helper consumes owned strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // owned.push(String(part));
        // ```
        owned.push((*part).to_string());
    }
    return join_posix(&owned);
}

/// What:
///  `resolve_text(path)` lexically resolves a path to absolute text.
/// Why:
///  Node's `path.resolve` returns text and the shared resolver returns a path buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path);
/// ```
fn resolve_text(path: &str) -> Result<String, GateManifestIoError> {
    // What: `resolved` is the normalized absolute path or an operating-system error.
    // Why:
    //  A relative path needs the process working directory, which can fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = resolve(path);
    // ```
    let resolved = match resolve_path(Path::new(path)) {
        Ok(value) => value,
        Err(error) => {
            return Err(GateManifestIoError::new(error));
        }
    };
    // What: `.to_string_lossy()` renders the path buffer as text;
    //  its sibling `.to_str()` would refuse non-UTF-8 process paths.
    // Why:
    //  The public helpers return the path text Node's path functions produce.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(resolved);
    // ```
    return Ok(resolved.to_string_lossy().into_owned());
}

/// What:
///  `is_missing_path_error(error)` reports the kernel saying a path is not there.
/// Why:
///  Both `ENOENT` and a parent that is not a directory leave the path absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissingPathError({ error }): boolean {
///   return error?.code === 'ENOENT' || error?.code === 'ENOTDIR';
/// }
/// ```
pub fn is_missing_path_error(error: &std::io::Error) -> bool {
    return is_missing(error) || is_not_a_directory(error);
}

/// What:
///  `path_kind_of(path)` stats one path without failing when it is absent.
/// Why:
///  The checkout search needs to tell a missing path,
///  a folder and a file apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathKindOf({ path }): Promise<PathKind> {
///   try {
///     const entry = await stat(path);
///     return entry.isDirectory() ? 'folder' : 'other';
///   } catch (error) {
///     if (isMissingPathError({ error })) return 'missing';
///     throw new NativeGateError(
///       `the path ${path} could not be looked at, so what it is stays unknown: ${String(error)}`,
///       { cause: error },
///     );
///   }
/// }
/// ```
pub fn path_kind_of(path: &str) -> Result<PathKind, NativeGateError> {
    // What: `metadata` is the stat answer after following symbolic links.
    // Why:
    //  Node's `stat` follows links, so a link to a folder answers folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = await stat(path);
    // ```
    match fs::metadata(path) {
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

/// What:
///  The main checkout a folder belongs to,
///  found at the nearest folder above whose `.git` is a folder.
/// Why:
///  A worktree's `.git` is a file,
///  so the walk passes it and finds the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function repositoryHoldingCheckout({ from }): Promise<CheckoutSearch> {
///   const folder = resolve(from);
///   if (await pathKindOf({ path: join(folder, '.git') }) === 'folder')
///     return { kind: 'found', checkout: folder };
///   const above = resolve(folder, '..');
///   if (above === folder) return { kind: 'none' };
///   return await repositoryHoldingCheckout({ from: above });
/// }
/// ```
pub fn repository_holding_checkout(from: &str) -> Result<CheckoutSearch, NativeGateError> {
    // What: `current_folder` is the folder being looked at, starting at the resolved input.
    // Why:
    //  Each step checks its marker and then moves to the folder above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let folder = resolve(from);
    // ```
    let mut current_folder: String = match resolve_text(from) {
        Ok(text) => text,
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the path {from} could not be resolved: {error}"
            )));
        }
    };
    loop {
        // What: `marker_path` is the checkout marker path inside the current folder.
        // Why:
        //  A `.git` folder marks the checkout and a `.git` file marks a worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const marker = join(folder, '.git');
        // ```
        let marker_path: String = join_parts(&[current_folder.as_str(), CHECKOUT_MARKER_NAME]);
        // What: `marker_kind` is the marker's kind or a refusal from statting it.
        // Why:
        //  A marker that cannot be looked at refuses the search instead of being skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const markerKind = await pathKindOf({ path: marker });
        // ```
        let marker_kind: PathKind = path_kind_of(marker_path.as_str())?;
        if marker_kind == PathKind::Folder {
            return Ok(CheckoutSearch::Found {
                checkout: current_folder,
            });
        }
        // What: `parent_join` joins the current folder with the parent marker.
        // Why:
        //  Node resolves `resolve(folder, '..')` to the parent folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parentJoin = join(folder, '..');
        // ```
        let parent_join: String = join_parts(&[current_folder.as_str(), ".."]);
        // What: `parent_folder` is the normalized parent path or a resolution refusal.
        // Why:
        //  The walk stops when the parent is the same folder at the filesystem root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const above = resolve(folder, '..');
        // ```
        let parent_folder: String = match resolve_text(parent_join.as_str()) {
            Ok(text) => text,
            Err(error) => {
                return Err(NativeGateError::new(format!(
                    "the path {parent_join} could not be resolved: {error}"
                )));
            }
        };
        if parent_folder == current_folder {
            return Ok(CheckoutSearch::None);
        }
        current_folder = parent_folder;
    }
}

/// What:
///  `gate_repository_of(environment, named, from)` resolves the checkout a gate
///  worktree belongs to.
/// Why:
///  The command-line name wins over the environment,
///  and when neither names one the nearest checkout above the caller is used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gateRepositoryOf({ environment, named, from }): Promise<string> {
///   const fromOption = named ?? environment[repositoryEnvironmentVariable];
///   if (fromOption !== undefined && fromOption !== '') return resolve(fromOption);
///   const found = await repositoryHoldingCheckout({ from });
///   if (found.kind === 'found') return found.checkout;
///   throw new NativeGateError(`no folder above ${resolve(from)} holds a ${checkoutMarkerName} folder, ...`);
/// }
/// ```
pub fn gate_repository_of(
    environment: &BTreeMap<String, String>,
    named: Option<&str>,
    from: &str,
) -> Result<String, NativeGateError> {
    // What: `from_option` is the command-line name when given, otherwise the environment value.
    // Why:
    //  An empty command-line name still suppresses the environment value as in `??`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromOption = named ?? environment[repositoryEnvironmentVariable];
    // ```
    let from_option: Option<&str> = match named {
        Some(value) => Some(value),
        None => environment
            .get(REPOSITORY_ENVIRONMENT_VARIABLE)
            .map(String::as_str),
    };
    if let Some(value) = from_option
        && !value.is_empty()
    {
        return resolve_text(value).map_err(|error| {
            return NativeGateError::new(format!(
                "the path {value} could not be resolved: {error}"
            ));
        });
    }
    // What: `found` is the nearest checkout above the starting folder.
    // Why:
    //  The folder tree answers when neither option nor environment named one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = await repositoryHoldingCheckout({ from });
    // ```
    let found: CheckoutSearch = repository_holding_checkout(from)?;
    if let CheckoutSearch::Found {
        checkout,
    } = found
    {
        return Ok(checkout);
    }
    // What: `resolved_from` is the normalized starting folder for the refusal sentence.
    // Why:
    //  The TypeScript message names `resolve(from)` rather than the raw input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedFrom = resolve(from);
    // ```
    let resolved_from: String = resolve_text(from).map_err(|error| {
        return NativeGateError::new(format!("the path {from} could not be resolved: {error}"));
    })?;
    return Err(NativeGateError::new(format!(
        concat!(
            "no folder above {} holds a {} folder, ",
            "so the checkout a gate worktree belongs to is unknown; ",
            "pass --repository <path> or set {}."
        ),
        resolved_from, CHECKOUT_MARKER_NAME, REPOSITORY_ENVIRONMENT_VARIABLE
    )));
}

/// What:
///  `gate_log_directory_of(environment, home, named)` selects the log folder a
///  gate writes to.
/// Why:
///  The command-line name wins over the environment,
///  and otherwise the folder is the home directory's scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLogDirectoryOf({ environment, home, named }): string {
///   const fromOption = named ?? environment[logDirectoryEnvironmentVariable];
///   if (fromOption !== undefined && fromOption !== '') return resolve(fromOption);
///   return defaultGateLogDirectory({ home });
/// }
/// ```
pub fn gate_log_directory_of(
    environment: &BTreeMap<String, String>,
    home: &str,
    named: Option<&str>,
) -> Result<String, GateManifestIoError> {
    // What: `from_option` is the command-line folder when given, otherwise the environment value.
    // Why:
    //  An empty command-line name suppresses the environment value as in `??`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromOption = named ?? environment[logDirectoryEnvironmentVariable];
    // ```
    let from_option: Option<&str> = match named {
        Some(value) => Some(value),
        None => environment
            .get(LOG_DIRECTORY_ENVIRONMENT_VARIABLE)
            .map(String::as_str),
    };
    if let Some(value) = from_option
        && !value.is_empty()
    {
        return resolve_text(value);
    }
    return Ok(default_gate_log_directory(home));
}

/// What:
///  `default_gate_log_directory(home)` is the home directory's scratch log folder.
/// Why:
///  Every recorded gate log lives under the home directory and not the system
///  temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultGateLogDirectory({ home }): string {
///   return join(home, ...gateLogFolderSegments);
/// }
/// ```
pub fn default_gate_log_directory(home: &str) -> String {
    return join_parts(&[
        home,
        GATE_LOG_FOLDER_SEGMENTS[0],
        GATE_LOG_FOLDER_SEGMENTS[1],
        GATE_LOG_FOLDER_SEGMENTS[2],
    ]);
}

/// What:
///  `gate_worktree_path(repository, worktree)` resolves the worktree a gate runs in.
/// Why:
///  A bare name lives below the checkout's worktrees folder and an absolute path
///  is taken as given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateWorktreePath({ repository, worktree }): string {
///   if (isAbsolute(worktree)) return resolve(worktree);
///   return join(resolve(repository), ...gateWorktreesFolderSegments, worktree);
/// }
/// ```
pub fn gate_worktree_path(
    repository: &str,
    worktree: &str,
) -> Result<String, GateManifestIoError> {
    if Path::new(worktree).is_absolute() {
        return resolve_text(worktree);
    }
    // What: `resolved_repository` is the checkout path normalized before joining.
    // Why:
    //  Node's `resolve(repository)` normalizes the base before `join`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedRepository = resolve(repository);
    // ```
    let resolved_repository: String = resolve_text(repository)?;
    return Ok(join_parts(&[
        resolved_repository.as_str(),
        GATE_WORKTREES_FOLDER_SEGMENTS[0],
        GATE_WORKTREES_FOLDER_SEGMENTS[1],
        worktree,
    ]));
}

/// What:
///  `gate_log_path(log_directory, unit_name)` names one gate's log file.
/// Why:
///  The file is named after the gate unit so its verdict stays findable after
///  the unit is collected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLogPath({ logDirectory, unitName }): string {
///   return join(resolve(logDirectory), `${unitName}.log`);
/// }
/// ```
pub fn gate_log_path(
    log_directory: &str,
    unit_name: &str,
) -> Result<String, GateManifestIoError> {
    // What: `resolved_directory` is the log folder normalized before joining.
    // Why:
    //  Node's `resolve(logDirectory)` turns a relative folder absolute first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedDirectory = resolve(logDirectory);
    // ```
    let resolved_directory: String = resolve_text(log_directory)?;
    // What: `file_name` appends the `.log` suffix to the unit name.
    // Why:
    //  The log file is named after the unit that wrote it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `${unitName}.log`;
    // ```
    let file_name: String = format!("{unit_name}.log");
    return Ok(join_parts(&[
        resolved_directory.as_str(),
        file_name.as_str(),
    ]));
}

/// What:
///  `gate_worktree_name_of(environment)` selects the worktree name a gate uses.
/// Why:
///  The environment may name a worktree and an unset or empty value uses the
///  default name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateWorktreeNameOf({ environment }): string {
///   const named = environment[gateWorktreeEnvironmentVariable];
///   return (named === undefined || named === '') ? defaultGateWorktreeName : named;
/// }
/// ```
pub fn gate_worktree_name_of(environment: &BTreeMap<String, String>) -> String {
    // What: `named` is the environment value when the variable is set.
    // Why:
    //  Only the `GIT_POLICY_GATE_WORKTREE` variable names this worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = environment[gateWorktreeEnvironmentVariable];
    // ```
    let named: Option<&str> = environment
        .get(GATE_WORKTREE_ENVIRONMENT_VARIABLE)
        .map(String::as_str);
    return match named {
        Some(value) if !value.is_empty() => value.to_string(),
        _ => DEFAULT_GATE_WORKTREE_NAME.to_string(),
    };
}
