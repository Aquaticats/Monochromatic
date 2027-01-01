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

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::assert_safe_repository_path;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use std::collections::BTreeSet;
use std::path::Path;

/// The one line a copy prints when the index holding its tracked paths cannot be read.
pub(crate) const INDEX_UNREADABLE_NOTICE: &str = "the index could not be read; chromapm is not asked and the ignored copy leaves out no package or build state";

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
    pub(super) paths: BTreeSet<Vec<u8>>,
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
) -> Option<Vec<Vec<u8>>> {
    let entries = stored_stats(index_bytes, hash_length)?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        paths.push(entry.path);
    }
    paths.sort();
    paths.dedup();
    return Some(paths);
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
pub(super) fn kept_answer_paths(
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
pub(super) fn first_words(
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
pub(super) fn one_line(text: String) -> String {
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
