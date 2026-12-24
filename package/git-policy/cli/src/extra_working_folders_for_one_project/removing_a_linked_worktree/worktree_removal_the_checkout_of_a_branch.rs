//! What:
//!  Which checkout of a repository has one branch checked out.
//! Why:
//!  A landed worktree may go only when its ignored files stand somewhere else with the same bytes,
//!  and the place to look is the checkout of the branch its work landed on.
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
///  The folder of the checkout that has `branch` (a short name,
///  such as `main`) checked out,
///  other than `leaving_out`,
///  or `None` when no checkout with a standing folder has it.
///  The main checkout is listed first by Git,
///  so it wins when two have the branch.
///  `Result<Option<PathBuf>, String>` is either that answer or the words of a failure.
/// Why:
///  A failure to ask is not the same as no checkout,
///  and the person reads which of the two it was.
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
    // What: `format!` builds the line Git prints for a checkout of the branch.
    // Why:  the whole line is compared, so `main` never matches `maintenance`.
    let wanted: String = format!("branch refs/heads/{branch}");
    // What: `Option<PathBuf>` is a path or nothing.
    // Why:  it holds the folder of the record being read.
    let mut folder: Option<PathBuf> = None;
    // What: `split` cuts the bytes at every zero byte.
    // Why:  a record starts with `worktree <path>` and names its branch in a later line.
    for line in output.stdout.split(is_nul_byte) {
        // What: `if let Some(rest)` runs only when the line starts so, and names what follows.
        // Why:  a new record begins here.
        if let Some(rest) = line.strip_prefix(b"worktree ") {
            folder = path_from_git_bytes(rest);
            continue;
        }
        if line != wanted.as_bytes() {
            continue;
        }
        let Some(found) = folder.as_ref() else {
            continue;
        };
        // A record Git keeps for a folder that is gone, or for a bare repository, has no `.git` and holds no files.
        if found.as_path() == leaving_out || std::fs::symlink_metadata(found.join(".git")).is_err()
        {
            continue;
        }
        // What: `Some(..)` is the present answer, `Ok` the success; `clone` copies the path out of the variable.
        // Why:  this checkout has the branch.
        return Ok(Some(found.clone()));
    }
    // What: `None` inside `Ok`: the list was read and no checkout has the branch.
    // Why:  the caller keeps the worktree and says so.
    return Ok(None);
}

/// Controls of the answer stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_the_checkout_of_a_branch_tests.rs"]
mod tests;
