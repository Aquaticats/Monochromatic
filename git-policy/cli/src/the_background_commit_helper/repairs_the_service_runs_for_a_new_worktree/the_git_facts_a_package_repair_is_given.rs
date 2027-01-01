//! What:
//!  The Git fact a package repair is given by its caller:
//! the repository's common Git directory.
//! Why:
//!  The repair library runs no Git of its own:
//! its caller hands in the ask for the common directory,
//! which the repair makes at most once and only where it reads it
//! (`CommonDirectoryAskedAtMostOnce`),
//! so the repair depends on no module of this program
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! "The repair is given the manifest folders").
//! The fact is read here rather than in the repair
//! because it is Git's answer.
//! A caller asks for the fact only where the repair reads it:
//! an add whose repair answers before it reads it,
//! such as `git worktree add --no-checkout` or one with no relink need,
//! starts no Git process here at all,
//! and hands the request no answer for a fact nothing reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const common = await commonDirectory(git, destination);
//! ```

/// The Git child awaited on the runtime.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// The real Git and one request it runs.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// A borrowed and an owned filesystem path.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The repository's common Git directory,
/// as Git names it for a worktree,
/// with the child awaited on the runtime.
/// Why:
///  A relink record lives where the repository's service drains its work,
/// and `is_acceptable` refuses a record whose Git directory is not the one it was read from,
/// so the common directory is asked of Git rather than assembled from paths.
/// `--path-format=absolute` answers an absolute path even when Git's answer is relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commonDirectoryAwaiting(git, destination): Promise<string>;
/// ```
pub(crate) async fn common_directory_awaiting(
    git: &GitContext,
    destination: &Path,
) -> Result<PathBuf, String> {
    let request: GitRequest = GitRequest::new(
        destination,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let output = match run_git_awaiting(git, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "git could not name the repository's common directory ({error})"
            ));
        }
    };
    if !output.succeeded() {
        return Err(format!(
            "git could not name the repository's common directory: {}",
            output.error_text()
        ));
    }
    let named: &[u8] = without_the_terminator(output.stdout.as_slice());
    return if named.is_empty() {
        Err(String::from(
            "git named no common directory for the worktree",
        ))
    } else {
        Ok(path_of_the_answer(named))
    };
}

/// What:
///  One answer of Git without the single line feed it ends a path with.
/// Why:
///   Exactly one line feed is the terminator;
/// a pathname that ends in a space is that pathname and keeps it.
///  Git ends the common directory with one line feed;
/// every other byte is the path's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.endsWith('\n') ? bytes.slice(0, -1) : bytes
/// ```
fn without_the_terminator(answer: &[u8]) -> &[u8] {
    return match answer.strip_suffix(b"\n".as_slice()) {
        Some(body) => body,
        None => answer,
    };
}

/// What:
///  A pathname from the bytes Git printed for it.
/// Why:
///   A pathname is a byte string here,
/// so a directory whose name is not UTF-8 is named exactly as Git named it.
///  It is written in this file rather than read from `hooks_path_values`
/// because the folder that holds `hooks_path_values` is no folder this one uses today,
/// so reading it would add a use inside a loop the allow list tolerates,
/// and a tolerated loop may only lose uses (`layout-allow-list/folder-rule.txt`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes); // Node pathnames are byte strings
/// ```
fn path_of_the_answer(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    return PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
}

/// What:
///  One answer to an ask for a repository's common Git directory,
///  pinned and boxed so the ask is `'static`.
/// Why:
///  The boxed ask below returns this shape,
///  and naming it once keeps `clippy::type_complexity` satisfied without a lint suppression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommonDirectoryAnswer = Promise<Result<PathBuf, string>>;
/// ```
type CommonDirectoryAnswer =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<PathBuf, String>> + Send>>;

/// What:
///  Box one ask for a repository's common Git directory.
/// Why:
///  `CommonDirectoryAskedAtMostOnce::of` takes a boxed callable,
///  and this names a `'static` bound
///  where callers pass closures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxedCommonDirectoryAsk(ask: () => Promise<Path>): () => Promise<Path> {
///   return ask;
/// }
/// ```
pub(crate) fn boxed_common_directory_ask<Ask>(
    ask: Ask
) -> Box<dyn Fn() -> CommonDirectoryAnswer + Send + Sync>
where
    Ask: Fn() -> CommonDirectoryAnswer + Send + Sync + 'static,
{
    return Box::new(ask);
}

/// The repair of a new worktree's own controls,
/// every one of whose scenes hands the repair the facts this file answers,
/// so they stand with the program's read of them and not in the library:
/// a file the placement data places in `fix-packages-after-copying-a-folder` may name no program file.
#[cfg(test)]
#[path = "the_repairs_a_new_worktree_gets_tests.rs"]
pub(crate) mod the_repairs_a_new_worktree_gets_tests;
