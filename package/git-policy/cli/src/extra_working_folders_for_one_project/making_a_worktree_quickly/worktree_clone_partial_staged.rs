//! What:
//!  The second answer on the paths a partial clone takes:
//! Git's own live listing of the paths the source has staged against its `HEAD`,
//! and the refusal a path on both that list and the clone list earns.
//! Why:
//!  The split judges the index the source check copied,
//! and the source's index can move before the copies,
//! as another session's `git add` moves this machine's main checkout;
//! a staged path holds another blob than the tree names,
//! so a clone of it would put the person's bytes where the commit's belong,
//! and no later step sees it:
//! the new index records the stat data of the file the clone made,
//! so `git status` trusts it.
//! The listing is a second,
//!  differently built answer for the class where a mistake is worst,
//! and it lives here so `worktree_clone_partial.rs` stays under the file-size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staged = stagedPaths(context, source);
//! const refusal = aStagedPathAmongTheClones(staged, entries, clones);
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain;

/// What:
///  The paths the source's index holds another object or mode for than the tree of `HEAD`,
/// asked of Git in the source itself;
/// the error says why the question could not be answered.
/// Why:
///   The split decides which paths are staged from the index it read and the tree it flattened,
/// and that one comparison is the only thing between a staged path and a clone;
/// Git's own listing is a second,
///  differently built answer for the class where a mistake is worst,
/// and the rung refuses when the two disagree
///  rather than clone the person's bytes into a worktree that must hold the commit's.
/// The listing is against the source's `HEAD`,
///  because that is the tree the split and the new index are built from;
/// `read-tree -m -u` carries the difference to a new `HEAD` afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = stagedPaths(context, source); // throws the reason Git could not answer
/// ```
pub(crate) fn staged_paths(
    context: &GitContext,
    source: &SnapshotSource,
) -> Result<Vec<Vec<u8>>, String> {
    let mut request: GitRequest = GitRequest::new(
        source.root.as_path(),
        &[
            "--no-optional-locks",
            "diff-index",
            "--cached",
            "--name-only",
            "-z",
            source.clean.head_commit.as_str(),
        ],
    );
    request.without_prefix = true;
    let output = match run_git(context, &request) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "`git diff-index --cached --name-only` could not start ({error})"
            ));
        }
    };
    if output.code != Some(0) {
        return Err(format!(
            "`git diff-index --cached --name-only` ended with {:?}",
            output.code
        ));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for path in output.stdout.split(is_nul_byte) {
        if !path.is_empty() {
            paths.push(path.to_vec());
        }
    }
    return Ok(paths);
}

/// What:
///  The first path among the clones that Git's own listing names as staged,
/// in words,
/// or nothing
///  when the two answers agree.
/// Why:
///   A staged path holds another blob than the tree names,
/// so a clone of it would put the person's bytes where the commit's belong,
/// and no later step sees it:
/// the new index records the stat data of the file the clone made,
/// so `git status` trusts it.
/// An independent second answer,
/// whose wiring the control `a_path_staged_after_the_source_check_is_refused` guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = aStagedPathAmongTheClones(staged, entries, clones) ?? undefined;
/// ```
pub(crate) fn a_staged_path_among_the_clones(
    staged: &[Vec<u8>],
    entries: &[StatEntry],
    clones: &[usize],
) -> Option<String> {
    for at in clones {
        let Some(entry) = entries.get(*at) else {
            continue;
        };
        let mut staged_here: bool = false;
        for path in staged.iter() {
            if *path == entry.path {
                staged_here = true;
                break;
            }
        }
        if staged_here {
            let shown: String = String::from_utf8_lossy(entry.path.as_slice()).into_owned();
            return Some(format!(
                "{} is staged in the source and would have been cloned",
                plain(shown.as_str())
            ));
        }
    }
    return None;
}
