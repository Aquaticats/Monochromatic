//! What:
//!  Conversions and filesystem helpers the live observation reader uses around existing ports.
//! Why:
//!  The reader keeps its methods short while delegating Git reads,
//!  process runs and notice display to the existing modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { realGit } from './repository-fixture.ts';
//! ```

/// Import the shared future type for the notice command trait.
/// What:
///     `Future` is the type of an asynchronous computation that has not finished yet.
/// Why:
///     `RunningWrapperCommand::run` returns an awaitable outcome to the notice module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<ProcessOutcome>
/// ```
use std::future::Future;

/// Import borrowed and owned filesystem paths.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
/// Why:
///     Conversions borrow source values while command records own their copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the mutex that holds one recorded wrapper command.
/// What:
///     `Mutex` guards the slot a command trait implementation fills from `&self`.
/// Why:
///     `RunningWrapperCommand::run` borrows the recorder without mutation,
///     so interior mutability stores its single auxiliary record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let recorded: AuxiliaryRecord | undefined;
/// ```
use std::sync::Mutex;

/// Import filesystem reads and their error type.
/// What:
///     `fs` reads directories and entry metadata,
///     and `io` names the error type of those reads.
/// Why:
///     Worktree and common-directory reads are filesystem operations,
///     not Git queries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readdir, lstat } from 'node:fs/promises';
/// ```
use std::{
    fs,
    io,
};

/// Import the existing real-Git read records.
/// What:
///     `HistoryCommit` and `MergeOutcome` are the Git read module's types.
/// Why:
///     Live reads return those records and the observation boundary needs its own record types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HistoryCommit = { oid: string; parent?: string; message: string };
/// ```
use crate::concurrent_git_read_history::{
    HistoryCommit as RealGitHistoryCommit,
    MergeOutcome as RealGitMergeOutcome,
};

/// Import the notice module's wrapper command trait.
/// What:
///     `RunningWrapperCommand` is the typed callback `showPushNotices` invokes.
/// Why:
///     The live reader supplies a recorder that runs the wrapper command through the process port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runWrapper({ repository, ledger, label, args, mustSucceed });
/// ```
use crate::concurrent_git_read_push_notice::RunningWrapperCommand;

/// Import the real-Git target record.
/// What:
///     `GitReadTarget` carries the worktree,
///     real Git path and complete environment.
/// Why:
///     Existing Git read functions accept this target unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RealGitTarget = Pick<ScenarioRepository, 'realEnv' | 'realGit' | 'worktree'>;
/// ```
use crate::concurrent_git_read_target::GitReadTarget;

/// Import the observation boundary records.
/// What:
///     `HistoryCommit`,
///     `MergeOutcome` and `ScenarioRepository` are the observation trait's records.
/// Why:
///     This module converts existing Git read results into those types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ScenarioRepository,
};

/// Import the command record for wrapper notice runs.
/// What:
///     `CommandSpec` describes the exact `git status --short` child.
/// Why:
///     The existing process port takes one command record rather than loose arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = { command: string; args: string[]; cwd: string; env: NodeJS.ProcessEnv };
/// ```
use crate::concurrent_process::CommandSpec;

/// Import the ledger auxiliary record and outcome types.
/// What:
///     `AuxiliaryRecord` and `ProcessOutcome` are the recorded notice command result.
/// Why:
///     The recorder stores one auxiliary record for the live reader to append to the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ledger.addAuxiliary({ label, outcome, mustSucceed, wrapper: true });
/// ```
use crate::concurrent_report_ledger_model::{
    AuxiliaryRecord,
    ProcessOutcome,
};

/// Import the shared JavaScript UTF-16 ordering.
/// What:
///     `js_order` orders two strings by UTF-16 code units.
/// Why:
///     Recursive directory entries are sorted like the reference capture's `localeCompare`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.localeCompare(right)
/// ```
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;

/// Import the errno names Node prints for common filesystem refusals.
/// What:
///     `Errno` maps a raw operating-system error code to its named value.
/// Why:
///     Boundary errors are strings and the captured rejection paths compare Node's message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code // 'ENOENT' | 'EACCES' | 'ENOTDIR' | 'EISDIR'
/// ```
use rustix::io::Errno;

/// What:
///  Build the real-Git target an existing read function expects.
/// Why:
///  Every Git read runs real Git by absolute path in the scenario worktree with its complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv }
/// ```
pub(crate) fn git_read_target(repository: &ScenarioRepository) -> GitReadTarget {
    return GitReadTarget {
        worktree: repository.worktree.clone(),
        real_git: repository.real_git.clone(),
        real_env: repository.real_env.clone(),
    };
}

/// What:
///  Convert an observation history commit into the Git read module's history record.
/// Why:
///  Changed-path queries accept the existing read module's own commit shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { oid: commit.oid, ...(commit.parent === undefined ? {} : { parent: commit.parent }), message: commit.message }
/// ```
pub(crate) fn real_git_history_commit(commit: &HistoryCommit) -> RealGitHistoryCommit {
    return RealGitHistoryCommit {
        oid: commit.oid.clone(),
        parent: commit.parent.clone(),
        message: commit.message.clone(),
    };
}

/// What:
///  Convert a Git read merge outcome into the observation boundary's outcome.
/// Why:
///  The observation record spells the clean variant with a named `bytes` field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// merge === 'conflict' ? 'conflict' : { bytes: merge }
/// ```
pub(crate) fn observation_merge_outcome(outcome: RealGitMergeOutcome) -> MergeOutcome {
    return match outcome {
        RealGitMergeOutcome::Merged(bytes) => MergeOutcome::Merged {
            bytes,
        },
        RealGitMergeOutcome::Conflict => MergeOutcome::Conflict,
    };
}

/// What:
///  Spell a refused filesystem call as Node's error message.
/// Why:
///  Captured rejected reads compare `EISDIR` and `ENOTDIR` text,
///  and the trait returns plain error strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `ENOTDIR: not a directory, open '${path}'`
/// ```
pub(crate) fn node_filesystem_error_text(
    error: &io::Error,
    operation: &str,
    path: &Path,
) -> String {
    let display_path = path.display();
    let code: i32 = match error.raw_os_error() {
        Some(found) => found,
        None => return error.to_string(),
    };
    return match Errno::from_raw_os_error(code) {
        Errno::NOENT => format!("ENOENT: no such file or directory, {operation} '{display_path}'"),
        Errno::ACCESS => format!("EACCES: permission denied, {operation} '{display_path}'"),
        Errno::NOTDIR => format!("ENOTDIR: not a directory, {operation} '{display_path}'"),
        Errno::ISDIR => String::from("EISDIR: illegal operation on a directory, read"),
        _ => error.to_string(),
    };
}

/// What:
///  List every entry under a directory as a `/`-separated relative path.
/// Why:
///  Leftover classification expects the same recursive listing Node's `readdir` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(directory, { recursive: true })).sort((a, b) => a.localeCompare(b))
/// ```
pub(crate) fn read_relative_entries(directory: &Path) -> Result<Vec<String>, String> {
    let mut entries: Vec<String> = Vec::new();
    collect_relative_entries(directory, "", &mut entries)?;
    entries.sort_by(|left, right| {
        return js_order(left.as_str(), right.as_str());
    });
    return Ok(entries);
}

/// What:
///  Append every child path under one directory and descend into real child directories.
/// Why:
///  Leftover roots can stand several folders below the common Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of await readdir(directory, { withFileTypes: true })) {
///   const relative = prefix ? `${prefix}/${entry.name}` : entry.name;
///   entries.push(relative);
///   if (entry.isDirectory()) await collect(path, relative, entries);
/// }
/// ```
fn collect_relative_entries(
    directory: &Path,
    prefix: &str,
    entries: &mut Vec<String>,
) -> Result<(), String> {
    let listing = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) => return Err(node_filesystem_error_text(&error, "scandir", directory)),
    };
    for listed in listing {
        let entry = match listed {
            Ok(found) => found,
            Err(error) => return Err(node_filesystem_error_text(&error, "scandir", directory)),
        };
        let path: PathBuf = entry.path();
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        entries.push(relative.clone());
        let metadata = match fs::symlink_metadata(path.as_path()) {
            Ok(found) => found,
            Err(error) => return Err(node_filesystem_error_text(&error, "lstat", path.as_path())),
        };
        if metadata.is_dir() {
            collect_relative_entries(path.as_path(), relative.as_str(), entries)?;
        }
    }
    return Ok(());
}

/// What:
///  A wrapper command runner that remembers the command it ran for the ledger.
/// Why:
///  The notice module runs one wrapped command and the live reader must append its auxiliary record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded: AuxiliaryRecord[] = [];
/// await showPushNotices({ repository, ledger });
/// ```
pub(crate) struct WrapperCommandRecorder<'a> {
    /// Scenario repository supplying the worktree and wrapper environment.
    repository: &'a ScenarioRepository,
    /// The auxiliary record appended after the command succeeds.
    recorded: Mutex<Option<AuxiliaryRecord>>,
}

/// Methods that create and read the wrapper command recorder.
impl<'a> WrapperCommandRecorder<'a> {
    /// What:
    ///  Create an empty recorder over one observation repository.
    /// Why:
    ///  The notice check decides whether a command runs before this recorder records one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const recorded = { value: undefined };
    /// ```
    pub(crate) fn new(repository: &'a ScenarioRepository) -> WrapperCommandRecorder<'a> {
        return WrapperCommandRecorder {
            repository,
            recorded: Mutex::new(None),
        };
    }

    /// What:
    ///  Take the auxiliary record once the notice check returns.
    /// Why:
    ///  The live reader appends it to the work ledger after settlement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const record = recorded.value;
    /// if (record !== undefined) ledger.addAuxiliary(record);
    /// ```
    pub(crate) fn take_recorded(&self) -> Option<AuxiliaryRecord> {
        return match self.recorded.lock() {
            Ok(mut guard) => guard.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
    }
}

/// The recorder runs the notice wrapper command through the shared process port.
impl RunningWrapperCommand for WrapperCommandRecorder<'_> {
    /// What:
    ///  Run `git` with the live wrapper environment and remember its outcome.
    /// Why:
    ///  `showPushNotices` asks for one `status --short` command when a notice exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outcome = await runProcess({ command: 'git', args, cwd, env });
    /// ledger.addAuxiliary({ label, outcome, mustSucceed, wrapper: true });
    /// ```
    fn run<'a>(
        &'a self,
        label: &'a str,
        args: &'a [String],
        must_succeed: bool,
    ) -> impl Future<Output = Result<ProcessOutcome, String>> + Send + 'a {
        return async move {
            let spec = CommandSpec {
                command: PathBuf::from("git"),
                args: args.to_vec(),
                cwd: self.repository.worktree.clone(),
                env: self.repository.wrapper_env.clone(),
                input: None,
            };
            let outcome: ProcessOutcome = crate::concurrent_process::run_process(spec).await?;
            let record = AuxiliaryRecord {
                label: label.to_owned(),
                outcome: outcome.clone(),
                must_succeed,
                wrapper: true,
            };
            match self.recorded.lock() {
                Ok(mut guard) => {
                    *guard = Some(record);
                }
                Err(poisoned) => {
                    *poisoned.into_inner() = Some(record);
                }
            }
            return Ok(outcome);
        };
    }
}
