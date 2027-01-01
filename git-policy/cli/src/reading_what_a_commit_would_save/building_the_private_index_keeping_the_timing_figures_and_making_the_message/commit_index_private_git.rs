//! What:
//!  The one Git start every private-index step makes,
//!  and the empty index a repository with no index file starts from.
//! Why:
//!  A private-index step runs Git against the private index and the shadow object store,
//!  never against the person's index,
//!  so one request shape is written once and every step asks through it.
//!  A repository nothing was ever staged in has no index file at all,
//!  and the empty index a commit needs there is written beside the private copies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runTransactionGit({ gitPath, cwd, indexPath, objectDirectory, args });
//! ```

/// One required Git start,
/// its request builder and the failure text.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
/// The transaction Git wrapper:
///  the context a step runs in,
///  the failure it reports,
///  the output it prints and the start that requires success.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
    GitOutput,
};
/// `OsStr` is borrowed operating-system text of raw bytes.
use std::ffi::OsStr;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// What:
///  Runs one Git command against the private index and the shadow object store,
///  requiring success.
/// Why:
///   Every private-index step uses the same index and object directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTransactionGit({ gitPath, cwd, indexPath, objectDirectory, args });
/// ```
pub(crate) fn private_git<S: AsRef<OsStr>>(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    object_directory: &Path,
    arguments: &[S],
) -> Result<GitOutput, GitFailure> {
    return run_git_checked(
        context,
        &indexed_request(context, cwd, arguments, Some(index), Some(object_directory)),
    );
}

/// The one start that writes an empty index,
/// for a repository whose index file does not exist yet.
/// It writes a private copy and never the person's index.
pub(crate) const EMPTY_INDEX: &[&str] = &["read-tree", "--empty"];
