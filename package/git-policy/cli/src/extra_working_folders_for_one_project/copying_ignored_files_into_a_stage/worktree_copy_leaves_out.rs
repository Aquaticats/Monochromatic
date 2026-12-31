//! What:
//!  The package and build state a copy leaves out,
//!  asked of `chromapm leaves-out`.
//! Why:
//!  Chromapm owns every package manager's store,
//!  cache and build-state names,
//!  and the wrapper owns only Git,
//!  worktrees and its own records.
//!  A missing,
//!  old or failing chromapm therefore leaves out no package state at all:
//!  the copy carries more and the worktree is still made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = await packageLeaveOuts(folder, trackedPaths, searchPath, startDirectory);
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::{
    assert_safe_repository_path,
    repository_path_within,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::sync::Arc;

/// The tag every line of this module's diagnostic log carries.
const TAG: &str = "worktreeCopyLeavesOut";

/// What:
///  The repository paths chromapm answered for one folder,
///  sorted so one prefix check answers for each walked path.
/// Why:
///  A path and everything below it are left out,
///  and a sorted set finds every ancestor prefix of a path without reading a list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageLeaveOuts = ReadonlySet<string>;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct PackageLeaveOuts {
    /// The validated paths chromapm named.
    paths: BTreeSet<Vec<u8>>,
}

impl PackageLeaveOuts {
    /// What:
    ///  The empty answer a failed or absent chromapm gives.
    /// Why:
    ///  A copy without an answer leaves out nothing for package reasons.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const none = new Set<string>();
    /// ```
    pub(crate) fn none() -> PackageLeaveOuts {
        return PackageLeaveOuts {
            paths: BTreeSet::new(),
        };
    }

    /// What:
    ///  Whether a repository path is one chromapm named or lies below one.
    /// Why:
    ///  The walk asks this for every entry it meets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leaveOuts.has(path) || leaveOuts.has(ancestorOf(path))
    /// ```
    pub(crate) fn skips(
        &self,
        relative_path: &[u8],
    ) -> bool {
        let mut end: usize = relative_path.len();
        loop {
            if self.paths.contains(&relative_path[..end]) {
                return true;
            }
            let Some(at) = relative_path[..end]
                .iter()
                .rposition(|byte| return *byte == b'/')
            else {
                return false;
            };
            end = at;
        }
    }
}

/// What:
///  The tracked paths of one folder from Git,
///  as the NUL-separated list it prints and as bytes for the wrapper's own check.
/// Why:
///  Chromapm runs no Git and reads the tracked paths from a file,
///  and the wrapper checks chromapm's answer against the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tracked = gitLsFilesZ(folder);
/// ```
pub(crate) fn tracked_paths_from_git(
    context: &GitContext,
    folder: &Path,
) -> Result<Vec<Vec<u8>>, String> {
    let request: GitRequest = GitRequest {
        cwd: folder.to_path_buf(),
        arguments: vec![
            std::ffi::OsString::from("ls-files"),
            std::ffi::OsString::from("-z"),
            std::ffi::OsString::from("--full-name"),
        ],
        without_prefix: true,
        ..GitRequest::default()
    };
    let output = run_git(context, &request).map_err(|error| return error.to_string())?;
    if output.code != Some(0) {
        return Err(String::from_utf8_lossy(output.stderr.as_slice()).into_owned());
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for part in output.stdout.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    paths.sort();
    paths.dedup();
    return Ok(paths);
}

/// What:
///  The tracked paths an index carries,
///  in the same form Git's listing gives.
/// Why:
///  A snapshot route proves its source clean before it can ask chromapm,
///  and its index bytes hold every path without starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tracked = indexedPaths(source.clean.indexBytes, source.clean.hashLength);
/// ```
pub(crate) fn tracked_paths_from_index(
    index_bytes: &[u8],
    hash_length: usize,
) -> Vec<Vec<u8>> {
    let Some(entries) = stored_stats(index_bytes, hash_length) else {
        return Vec::new();
    };
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        paths.push(entry.path);
    }
    paths.sort();
    paths.dedup();
    return paths;
}

/// What:
///  The answer one copy asks chromapm for,
///  and one line to print when there is no answer.
/// Why:
///  The copy path calls this once;
///  every failure leaves out nothing for package reasons and says so in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageLeaveOuts(folder: string, trackedPaths: string[], searchPath?: string, startDirectory = cwd()): [PackageLeaveOuts, string?]
/// ```
pub(crate) fn package_leave_outs(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> (PackageLeaveOuts, Option<String>) {
    let mut tracked_bytes: Vec<u8> = Vec::new();
    for path in tracked_paths {
        tracked_bytes.extend_from_slice(path.as_slice());
        tracked_bytes.push(0);
    }
    let mut tracked_file: tempfile::NamedTempFile = match tempfile::Builder::new()
        .prefix("monochromatic-chromapm-leaves-out-")
        .tempfile()
    {
        Ok(file) => file,
        Err(error) => {
            return (
                PackageLeaveOuts::none(),
                Some(format!(
                    "the tracked paths file for chromapm leaves-out could not be made ({error}); the ignored copy leaves out no package or build state"
                )),
            );
        }
    };
    if let Err(error) = tracked_file.write_all(tracked_bytes.as_slice()) {
        return (
            PackageLeaveOuts::none(),
            Some(format!(
                "the tracked paths file for chromapm leaves-out could not be written ({error}); the ignored copy leaves out no package or build state"
            )),
        );
    }
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path, start_directory)
    else {
        return (
            PackageLeaveOuts::none(),
            Some(String::from(
                "chromapm was not found; the ignored copy leaves out no package or build state",
            )),
        );
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("leaves-out")
        .arg("--folder")
        .arg(folder)
        .arg("--tracked-paths")
        .arg(tracked_file.path())
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output = match output_of_within_bound(
        &mut command,
        PLUMBING_STEP_CEILING,
    ) {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (
                PackageLeaveOuts::none(),
                Some(String::from(
                    "chromapm was not found; the ignored copy leaves out no package or build state",
                )),
            );
        }
        Err(error) => {
            return (
                PackageLeaveOuts::none(),
                Some(format!(
                    "chromapm leaves-out --folder {} --tracked-paths {} could not be run ({error}); the ignored copy leaves out no package or build state",
                    folder.display(),
                    tracked_file.path().display()
                )),
            );
        }
    };
    if output.status.success() {
        let (paths, dropped): (BTreeSet<Vec<u8>>, Option<String>) =
            kept_answer_paths(output.stdout.as_slice(), tracked_paths);
        let notice: Option<String> = dropped.map(|path| {
            return format!(
                "chromapm leaves-out named {path}, which is tracked or leaves the folder; it is not left out"
            );
        });
        return (
            PackageLeaveOuts {
                paths,
            },
            notice,
        );
    }
    if output.status.code() == Some(2) {
        return (
            PackageLeaveOuts::none(),
            Some(String::from(
                "chromapm is too old to answer leaves-out; the ignored copy leaves out no package or build state. Update chromapm and run the command again",
            )),
        );
    }
    let reason: String = one_line(first_words(
        output.stderr.as_slice(),
        output.stdout.as_slice(),
    ));
    return (
        PackageLeaveOuts::none(),
        Some(format!(
            "chromapm leaves-out --folder {} --tracked-paths {} failed ({}): {reason}; the ignored copy leaves out no package or build state",
            folder.display(),
            tracked_file.path().display(),
            output.status.code().map_or_else(
                || return String::from("signal"),
                |code| return code.to_string(),
            ),
        )),
    );
}

/// What:
///  The package leave-outs one copy uses,
///  read from this process's search path and start directory,
///  with a missing,
///  old or failing chromapm said in one line.
/// Why:
///  Every copy path asks the same question and prints the same line;
///  the process values are read here once per question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = chromapmLeaveOutsOrNone(folder, trackedPaths);
/// ```
pub(crate) fn package_leave_outs_for_copy(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
) -> Arc<PackageLeaveOuts> {
    let (answer, notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs_in_this_process(folder, tracked_paths);
    if let Some(line) = notice {
        warn(TAG, line.as_str());
    }
    return Arc::new(answer);
}

/// What:
///  The chromapm question with this process's search path and start directory,
///  before the one line a missing,
///  old or failing answer gives.
/// Why:
///  The copy path prints that line once and the count before a plain add reads the same answer without a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, notice] = packageLeaveOutsInThisProcess(folder, trackedPaths);
/// ```
fn package_leave_outs_in_this_process(
    folder: &Path,
    tracked_paths: &[Vec<u8>],
) -> (PackageLeaveOuts, Option<String>) {
    let start: StartDirectory = StartDirectory::read_from_the_process();
    let start_directory: Result<PathBuf, String> = start.into_outcome();
    let search_path: Option<std::ffi::OsString> = std::env::var_os("PATH");
    return package_leave_outs(
        folder,
        tracked_paths,
        search_path.as_deref(),
        &start_directory,
    );
}

/// What:
///  `package_leave_outs_for_copy` as one job another thread runs beside a walk.
/// Why:
///  The copy asks chromapm while Git lists the ignored roots;
///  both are waits on a program and neither reads the other's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = packageLeaveOutsInThread([folder, trackedPaths]);
/// ```
pub(crate) fn package_leave_outs_in_thread(
    (folder, tracked_paths): (PathBuf, Vec<Vec<u8>>)
) -> Arc<PackageLeaveOuts> {
    return package_leave_outs_for_copy(folder.as_path(), tracked_paths.as_slice());
}

/// What:
///  The same question without its one line,
///  for the count a plain add says before the copy asks again.
/// Why:
///  The copy's own missing or failing answer is the one line a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = packageLeaveOutsSilently([folder, trackedPaths]);
/// ```
pub(crate) fn package_leave_outs_in_thread_silently(
    (folder, tracked_paths): (PathBuf, Vec<Vec<u8>>)
) -> Arc<PackageLeaveOuts> {
    let (answer, _notice): (PackageLeaveOuts, Option<String>) =
        package_leave_outs_in_this_process(folder.as_path(), tracked_paths.as_slice());
    return Arc::new(answer);
}

/// What:
///  The untracked valid paths in one chromapm answer.
/// Why:
///  The wrapper checks for itself that an answer never leaves out a tracked path or a path out of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keep = (paths: Uint8Array[], tracked: Uint8Array[]) => paths.filter((path) => safe(path) && !holdsTracked(path, tracked));
/// ```
fn kept_answer_paths(
    answer: &[u8],
    tracked_paths: &[Vec<u8>],
) -> (BTreeSet<Vec<u8>>, Option<String>) {
    let mut kept: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut dropped: Option<String> = None;
    for part in answer.split(|byte| return *byte == 0) {
        if part.is_empty() {
            continue;
        }
        let safe: bool = assert_safe_repository_path(part).is_ok();
        let holds_tracked: bool = safe && path_holds_tracked(part, tracked_paths);
        if !safe || holds_tracked {
            if dropped.is_none() {
                dropped = Some(String::from_utf8_lossy(part).into_owned());
            }
            continue;
        }
        kept.insert(part.to_vec());
    }
    return (kept, dropped);
}

/// What:
///  Whether one answered path is tracked or holds a tracked path below it.
/// Why:
///  Both lists are sorted,
///  so two binary searches decide this without growing with the product of their sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holds = tracked.includes(path) || tracked.some((one) => one.startsWith(path + "/"));
/// ```
fn path_holds_tracked(
    path: &[u8],
    tracked_paths: &[Vec<u8>],
) -> bool {
    if tracked_paths
        .binary_search_by(|entry| return entry.as_slice().cmp(path))
        .is_ok()
    {
        return true;
    }
    let mut prefix: Vec<u8> = path.to_vec();
    prefix.push(b'/');
    let at: usize =
        tracked_paths.partition_point(|entry| return entry.as_slice() < prefix.as_slice());
    return tracked_paths
        .get(at)
        .is_some_and(|entry| return entry.starts_with(prefix.as_slice()));
}

/// What:
///  The first non-empty line of one program's failure,
///  checking standard error and then standard output.
/// Why:
///  A chromapm failure prints one named line,
///  and the copy's notice is one line too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstWords = (stderr: string, stdout: string) => (stderr.trim() || stdout.trim()).split('\n')[0];
/// ```
fn first_words(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let errors: String = String::from_utf8_lossy(stderr).into_owned();
    if !errors.trim().is_empty() {
        return errors;
    }
    return String::from_utf8_lossy(stdout).into_owned();
}

/// What:
///  One text with its line breaks turned into spaces and its ends trimmed.
/// Why:
///  A notice about a failed chromapm is one complete line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (text: string) => text.replace(/[\r\n]+/g, ' ').trim();
/// ```
fn one_line(text: String) -> String {
    let mut line: String = String::with_capacity(text.len());
    for character in text.chars() {
        if character == '\n' || character == '\r' {
            line.push(' ');
        } else {
            line.push(character);
        }
    }
    return line.trim().to_owned();
}

/// Controls of the package leave-outs a copy asks chromapm for.
#[cfg(test)]
#[path = "worktree_copy_leaves_out_tests.rs"]
mod tests;
