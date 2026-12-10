//! What:
//!  Where a repository keeps its hooks,
//!  and the Git questions whose answers say it:
//!  the common directory,
//!  the worktree's own Git directory,
//!  and the directory a configured `core.hooksPath` names.
//! Why:
//!  Git alone knows how those paths expand,
//!  and each pathname is asked for alone,
//!  so the report beside this file reads one location
//!  rather than five answers of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const location = await locateHooks({ context, cwd });
//! ```

/// What a Git question needs:
///  the caller's context and the request it runs.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// The same Git start awaited by a task of the runtime.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// The ceiling of each file system read of the report.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPORT_SCAN_CEILING;
/// The job of such a read,
/// run on a thread of its own.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within;
/// The bytes Git prints for a pathname,
/// and the values of `core.hooksPath`.
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::{
    configured_hooks_directory,
    path_answer,
    without_the_terminator,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Duration` is how long one directory resolution may take.
use std::time::Duration;

/// What:
///  Where a repository keeps hooks.
/// Why:
///   Git reads hooks from `<git-common-dir>/hooks` unless `core.hooksPath` names another directory,
/// and a
///  repository can hold hooks in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HooksLocation = { commonDirectory: string; configured?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HooksLocation {
    /// Absolute common Git directory,
    /// whose `hooks` directory is the default.
    pub common_directory: PathBuf,
    /// Absolute Git directory of the worktree the command runs in,
    /// which equals the common one there and differs in a linked worktree.
    pub git_directory: PathBuf,
    /// Absolute directory a configured `core.hooksPath` names,
    /// resolved the way Git resolves it.
    pub configured: Option<PathBuf>,
}

/// What:
///  The identity the file system gives one pathname,
/// or nothing when it names no directory.
///  `fn(&Path) -> Option<PathBuf>` is a function pointer,
/// so a control can stand a resolution that never answers where
///  a mount that stopped answering stands.
/// Why:
///   Pathname resolution asks the file system,
/// which waits in the kernel on a mount whose server has stopped;
/// this is the
///  read the ceiling is placed on,
/// and it is a value the report is given rather than a call it makes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryIdentity = (path: string) => string | undefined;
/// ```
pub type DirectoryIdentity = fn(&Path) -> Option<PathBuf>;

/// What:
///  The identity the file system gives one pathname.
/// Why:
///   This is the production resolution the bounded comparison takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityByTheFileSystem = (path) => { try { return realpathSync(path); } catch { return undefined; } };
/// ```
fn identity_by_the_file_system(path: &Path) -> Option<PathBuf> {
    return std::fs::canonicalize(path).ok();
}

/// What:
///  The directories to scan,
/// each once.
/// Why:
///   The default directory comes first,
/// then the configured one unless it is the same directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unique([join(commonDirectory, 'hooks'), configured].filter(Boolean));
/// ```
pub fn hook_directories(location: &HooksLocation) -> Vec<PathBuf> {
    return hook_directories_with(identity_by_the_file_system, REPORT_SCAN_CEILING, location);
}

/// What:
///  `hook_directories` with the directory identity and the ceiling given.
/// Why:
///   Deciding whether two spellings are one directory resolves both,
/// and that resolution waits in the kernel when a mount
///  holding either has stopped answering;
/// it runs on a thread of its own and is awaited no longer than the ceiling,
///  because "nothing should ever wait forever or indefinitely".
/// A resolution that gives no answer keeps the configured directory:
/// a
///  directory that is scanned twice costs one line the reader can tell apart,
/// and a directory Git runs hooks in that was
///  never looked at costs the finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hookDirectoriesWith(identityByTheFileSystem, REPORT_SCAN_CEILING, location);
/// ```
pub fn hook_directories_with(
    identity: DirectoryIdentity,
    ceiling: Duration,
    location: &HooksLocation,
) -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = vec![location.common_directory.join("hooks")];
    if let Some(configured) = &location.configured
        && !directory_is_listed_with(
            identity,
            ceiling,
            directories.as_slice(),
            configured.as_path(),
        )
    {
        directories.push(configured.clone());
    }
    return directories;
}

/// What:
///  Whether `candidate` is one of the directories already listed,
/// judged by the identity the file system gives it,
/// within `ceiling`.
/// Why:
///   Only the file system can say that `redirect/../hooks` and `hooks` are one directory,
/// because a symbolic link
///  in the way decides it:
/// a lexical rewrite of the path removed the component before `..` without asking,
/// and then the
///  scan looked at a directory Git runs no hook in.
///  A spelling whose directory does not exist is kept as given,
/// because one that does not exist holds no hooks either
///  way,
/// and so is one whose resolution gives no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = (realpath(listed)) === (realpath(candidate));
/// ```
fn directory_is_listed_with(
    identity: DirectoryIdentity,
    ceiling: Duration,
    listed: &[PathBuf],
    candidate: &Path,
) -> bool {
    // Two spellings of the same bytes are the same directory without asking the file system.
    let mut others: Vec<PathBuf> = Vec::new();
    for existing in listed {
        if existing.as_path() == candidate {
            return true;
        }
        others.push(existing.clone());
    }
    let named: PathBuf = candidate.to_path_buf();
    let identified: Option<bool> = work_within(ceiling, move || {
        let Some(found) = identity(named.as_path()) else {
            return false;
        };
        for existing in &others {
            if identity(existing.as_path()).as_deref() == Some(found.as_path()) {
                return true;
            }
        }
        return false;
    });
    return identified.unwrap_or(false);
}

/// What:
///  Run one Git query in `cwd` and return its standard output as bytes.
/// Why:
///   Locating the repository takes a few small questions,
/// and each failure is reported with Git's own words.
/// A path answer is
///  bytes,
/// not text:
/// a pathname is a byte string,
/// and one that is not UTF-8 is a directory Git runs hooks in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stdout } = await git(args, { cwd });
/// ```
async fn query(
    context: &GitContext,
    cwd: &Path,
    arguments: &[&str],
) -> Result<Option<Vec<u8>>, String> {
    let request: GitRequest = GitRequest::new(cwd, arguments);
    let output = match run_git_awaiting(context, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "git {} could not start: {error}",
                arguments.join(" ")
            ));
        }
    };
    if output.code == Some(1) && arguments.first() == Some(&"config") {
        return Ok(None);
    }
    if !output.succeeded() {
        return Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            output.error_text()
        ));
    }
    return Ok(Some(output.stdout));
}

/// What:
///  Ask Git for one pathname and read its own answer.
/// Why:
///   Each pathname is asked for alone:
/// a pathname may hold the line feed that separated two answers in one report,
///  and then a shared report cannot be split into them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await gitQuestion(context, cwd, args);
/// ```
pub(super) async fn path_answer_question(
    context: &GitContext,
    cwd: &Path,
    arguments: &[&str],
) -> Result<PathBuf, String> {
    let answer: Vec<u8> = query(context, cwd, arguments).await?.unwrap_or_default();
    let value: &[u8] = without_the_terminator(answer.as_slice());
    if value.is_empty() {
        return Err(format!("git {} printed no path", arguments.join(" ")));
    }
    return Ok(path_answer(value));
}

/// What:
///  Locate the hooks of the repository that Git selects from `cwd` and the caller's global options.
/// Why:
///   Git alone knows the common directory (worktrees,
/// `--git-dir`,
/// `GIT_DIR`) and how `core.hooksPath` expands.
///  A relative `core.hooksPath` is relative to where Git runs hooks,
/// which is the worktree root,
/// or the Git
///  directory of a bare repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const location = await locateHooks({ context, cwd });
/// ```
pub async fn locate_hooks(
    context: &GitContext,
    cwd: &Path,
) -> Result<HooksLocation, String> {
    // One question per pathname: a pathname may hold the line feed that a shared report is split at.
    let common: PathBuf = path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .await?;
    let git_directory: PathBuf = path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--absolute-git-dir"],
    )
    .await?;
    // Every value of the key with its scope, because the wrapper's own command-scope entry is placed last by Git; the
    //  listing is NUL-delimited, so a value holding a line feed stays one value.
    let configured: Option<PathBuf> = match query(
        context,
        cwd,
        &[
            "config",
            "--type=path",
            "--null",
            "--show-scope",
            "--get-all",
            "core.hooksPath",
        ],
    )
    .await?
    {
        Some(listing) => configured_hooks_directory(listing.as_slice()),
        None => None,
    };
    let Some(chosen) = configured else {
        return Ok(HooksLocation {
            common_directory: common.clone(),
            git_directory,
            configured: None,
        });
    };
    if chosen.is_absolute() {
        return Ok(HooksLocation {
            common_directory: common,
            git_directory,
            configured: Some(chosen),
        });
    }
    // A relative value resolves where Git runs hooks; a repository without a worktree has no top level.
    let base: PathBuf = match path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--show-toplevel"],
    )
    .await
    {
        Ok(top) => top,
        Err(_) => git_directory.clone(),
    };
    return Ok(HooksLocation {
        common_directory: common,
        git_directory,
        configured: Some(base.join(chosen)),
    });
}
