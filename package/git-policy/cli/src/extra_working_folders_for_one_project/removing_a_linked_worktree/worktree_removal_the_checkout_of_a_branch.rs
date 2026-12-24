//! What:
//!  Which checkout of a repository has one branch checked out.
//! Why:
//!  A landed worktree may go only when its ignored files stand somewhere else with the same bytes,
//!  and the place to look starts at the checkout of the branch its work landed on.
//!  The worktree a command happens to run in has nothing to do with that (issue 7273).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = checkoutOfBranch(context, commonDir, 'main', landedWorktree); // string | undefined
//! ```

/// What:
///  `run_git` starts real Git once and answers with its exit code and output.
/// Why:
///  Git's own list of worktrees names the main checkout too,
///  which no registration folder does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGit } from './transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// What:
///  `GitContext` is how to start real Git,
///  `GitRequest` one command for it,
///  and `GitOutput` what it answered.
/// Why:
///  `run_git` takes the first two and returns the third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext, GitRequest, GitOutput } from './request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// What:
///  `is_nul_byte` answers whether one byte is zero.
/// Why:
///  Git ends each line of this list with that byte,
///  so a path may hold any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNulByte } from './the_bytes_that_separate_lines_paths_and_words';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
/// What:
///  `path_from_git_bytes` turns the bytes Git printed into a path,
///  or nothing for no bytes.
/// Why:
///  A path need not be UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathFromGitBytes } from './git_metadata';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// What:
///  `OsString` is owned text of the operating system,
///  which need not be UTF-8.
/// Why:
///  Git's arguments are passed as it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an argument is a string.
/// ```
use std::ffi::OsString;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` the owned one.
/// Why:
///  The caller lends the folders and keeps the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One checkout of the repository that holds files:
///  its folder,
///  the commit its `HEAD` names,
///  the short name of its branch or nothing when detached,
///  and whether it is the main one.
///  `Option<String>` is text or nothing.
/// Why:
///  One reading of Git's list answers every question about where to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Checkout = { folder: string; head: string; branch: string | undefined; main: boolean };
/// ```
pub(crate) struct Checkout {
    /// The folder that holds the files.
    pub(crate) folder: PathBuf,
    /// The commit its `HEAD` names.
    pub(crate) head: String,
    /// The branch it has checked out,
    /// such as `main`.
    pub(crate) branch: Option<String>,
    /// Whether Git lists it first,
    /// which is how Git names the main checkout.
    pub(crate) main: bool,
}

/// What:
///  Every checkout with a standing folder other than `leaving_out`,
///  in Git's order:
///  the main checkout first,
///  the others by path.
///  `Vec<Checkout>` is a growable list,
///  and `Result<.., String>` is either that list or the words of a failure.
/// Why:
///  A failure to ask is not the same as no checkout,
///  and the person reads which of the two it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingCheckouts(context, commonDir, leavingOut): Checkout[] // throws
/// ```
pub(crate) fn standing_checkouts(
    context: &GitContext,
    common_dir: &Path,
    leaving_out: &Path,
) -> Result<Vec<Checkout>, String> {
    // What: `[..].map(OsString::from).to_vec()` turns fixed words into an owned, growable list of arguments.
    // Why:  `-z` ends every line with a zero byte.
    let arguments: Vec<OsString> = ["worktree", "list", "--porcelain", "-z"]
        .map(OsString::from)
        .to_vec();
    // What: `match` takes the `Ok` answer apart from the `Err` failure; `&` lends the request.
    // Why:  Git is asked from the common Git directory, so every caller reads one list.
    let output: GitOutput =
        match run_git(context, &GitRequest::new(common_dir, arguments.as_slice())) {
            Ok(finished) => finished,
            Err(error) => {
                return Err(format!("Git cannot list the worktrees ({error})"));
            }
        };
    // What: `Some(0)` is the exit status zero, present.
    // Why:  a failed list proves nothing.
    if output.code != Some(0) {
        return Err(format!(
            "Git cannot list the worktrees: {}",
            String::from_utf8_lossy(output.stderr.as_slice()).trim()
        ));
    }
    let mut found: Vec<Checkout> = Vec::new();
    // What: `Option<PathBuf>` is a path or nothing.
    // Why:  it holds the folder of the record being read.
    let mut folder: Option<PathBuf> = None;
    let mut head: String = String::new();
    let mut branch: Option<String> = None;
    // What: `usize` is an unsigned whole number as wide as a memory address, not `u32`.
    // Why:  it counts the records, and the first one is the main checkout's.
    let mut records: usize = 0;
    // What: `split` cuts the bytes at every zero byte.
    // Why:  a record starts with `worktree <path>` and ends with an empty line.
    for line in output.stdout.split(is_nul_byte) {
        // What: `if let Some(rest)` runs only when the line starts so, and names what follows.
        // Why:  a new record begins here.
        if let Some(rest) = line.strip_prefix(b"worktree ") {
            folder = path_from_git_bytes(rest);
            head = String::new();
            branch = None;
            records += 1;
            continue;
        }
        if let Some(rest) = line.strip_prefix(b"HEAD ") {
            // What: `from_utf8_lossy` reads bytes as text; `into_owned` makes it a text of its own.
            // Why:  an object name is plain hexadecimal.
            head = String::from_utf8_lossy(rest).into_owned();
            continue;
        }
        if let Some(rest) = line.strip_prefix(b"branch refs/heads/") {
            // What: `to_vec` copies the bytes and `from_utf8` reads them as text; `ok` turns a failure into nothing.
            // Why:  a name that is not UTF-8 text is left out of every comparison, so the worktree stays.
            branch = String::from_utf8(rest.to_vec()).ok();
            continue;
        }
        if !line.is_empty() {
            continue;
        }
        // What: `let Some(path) = .. else` takes the folder out, or skips to the next line; `take` empties the variable.
        // Why:  the empty line after a record ends it, and it is taken once.
        let Some(path) = folder.take() else {
            continue;
        };
        // A record Git keeps for a folder that is gone, or for a bare repository, has no `.git` and holds no files.
        if path.as_path() == leaving_out || std::fs::symlink_metadata(path.join(".git")).is_err() {
            continue;
        }
        // What: `Checkout { .. }` builds the record; `clone` and `take` hand it its own copies.
        // Why:  keep this checkout.
        found.push(Checkout {
            folder: path,
            head: head.clone(),
            branch: branch.take(),
            main: records == 1,
        });
    }
    // What: `Ok(..)` is the success answer, the tail of the function.
    // Why:  hand the list to the caller.
    return Ok(found);
}

/// What:
///  The folder of the checkout that has `branch` (a short name,
///  such as `main`) checked out,
///  other than `leaving_out`,
///  or `None` when no checkout with a standing folder has it.
///  The main checkout is listed first by Git,
///  so it wins when two have the branch.
/// Why:
///  A sweep writes this folder into the record an earlier release reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutOfBranch(context, commonDir, branch, leavingOut): string | undefined // throws
/// ```
pub(crate) fn checkout_of_branch(
    context: &GitContext,
    common_dir: &Path,
    branch: &str,
    leaving_out: &Path,
) -> Result<Option<PathBuf>, String> {
    // What: `?` returns the failure to the caller at once.
    // Why:  without the list there is no answer.
    for checkout in standing_checkouts(context, common_dir, leaving_out)? {
        // What: `as_deref` views the owned name, if there is one, as borrowed text.
        // Why:  compare it with the wanted name without copying.
        if checkout.branch.as_deref() == Some(branch) {
            return Ok(Some(checkout.folder));
        }
    }
    // What: `None` inside `Ok`: the list was read and no checkout has the branch.
    // Why:  the caller says so.
    return Ok(None);
}

/// Controls of the answer stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_checkout_of_a_branch_tests.rs"]
mod tests;
