//! What:
//!  What the private index says:
//!  whether it is still the file this command wrote,
//!  the intended tree written from it,
//!  the paths with unmerged stages,
//!  and the paths it changes against the recorded base.
//! Why:
//!  The tree is the exact content the commit will carry,
//!  a conflicted path cannot be committed by automatic fixes so preparation refuses it,
//!  and the changed paths are read against the base at invocation,
//!  so a landing that moved `HEAD` since then changes nothing here.
//!  Each listing is the records of a `-z` listing split on the NUL byte Git ends one with,
//!  because a pathname is a byte string and not text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tree = await writePrivateTree({ gitPath, cwd, indexPath });
//! const unmerged = await listUnmergedIndexPaths({ gitPath, cwd, indexPath });
//! ```

// What:
//  Whether one byte is the NUL byte that ends each record of a `-z` listing.
//  `&u8` borrows the byte,
// as `split` hands it over.
// Why:
//   `split` takes this function by path where a closure would otherwise stand.
//
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

/// What:
///  The one Git start of a private-index step.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_private_git::private_git;
/// The failure this file's refusal is,
/// with the words a person reads at its end.
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_transaction::{
    TransactionStop,
    failed,
};
/// One required Git start,
/// its request builder and the failure text.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::indexed_request;
/// The sentence a failure says about the person's own work when nothing in the repository changed.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::NOTHING_CHANGED_AND_THE_STAGED_WORK;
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
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Whether one byte is the tab that separates the stage columns from the path in `git ls-files -u`.
///  `&u8` borrows the byte,
/// as `position` hands it over.
/// Why:
///   `position` takes this function by path where a closure would otherwise stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTabByte = (byte: number) => byte === '\t'.charCodeAt(0);
/// ```
fn is_tab_byte(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  Whether the private index is the regular file this command wrote.
/// Why:
///   `git write-tree` answers with the empty tree for an index that is gone,
///  and a listing that compares the base against it names every path of the base as deleted,
///  so a commit that reads such a copy lands a tree that holds nothing.
///  The copy is a private file of this command's own,
///  so a symbolic link or a directory of that name is no index either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePrivateIndexIsThere = (index: string) => lstatSync(index, { throwIfNoEntry: false })?.isFile() ?? false;
/// ```
pub(crate) fn the_private_index_is_there(commit_index: &Path) -> bool {
    return match std::fs::symlink_metadata(commit_index) {
        Ok(metadata) => metadata.is_file(),
        Err(_) => false,
    };
}

/// What:
///  The private index a commit is about to read,
///  refused in the words this crate prints when the copy is no longer there.
/// Why:
///  `git write-tree` answers with the empty tree for an index that is gone,
///  and a listing against it names every path of the base as deleted,
///  so the presence is asked where each read that builds what the commit lands starts,
///  and no window is left between a question and the read it was for.
///  A commit that waits can lose the copy to the service's own removal,
///  to an age sweep,
///  or to an attempt that ended,
///  and the person's index was never written here,
///  so the sentence says what they still have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePrivateIndexOrRefuse = (index: string): void => {
///   if (thePrivateIndexIsThere(index)) return;
///   throw new TransactionFailure(
///     `The change this commit was prepared from cannot be read: the private index of this attempt, ${index}, is not there, ` +
///       `so this commit was not made. Run the commit again. ${NOTHING_CHANGED_AND_THE_STAGED_WORK}`,
///   );
/// };
/// ```
///
/// # Errors
///
/// `TransactionStop::Failed` with `EngineFailureCode::TransactionFailed` when the file is not a regular file.
pub(crate) fn the_private_index_or_refuse(commit_index: &Path) -> Result<(), TransactionStop> {
    if the_private_index_is_there(commit_index) {
        return Ok(());
    }
    return Err(failed(format!(
        "The change this commit was prepared from cannot be read: the private index of this attempt, {}, is not there, so \
         this commit was not made. Run the commit again. {NOTHING_CHANGED_AND_THE_STAGED_WORK}",
        commit_index.display()
    )));
}

/// What:
///  Writes the intended tree from the private index into the shadow object store.
/// Why:
///   The tree is the exact content the commit will carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writePrivateTree({ workspace, gitPath, cwd });
/// ```
pub fn write_private_tree(
    context: &GitContext,
    cwd: &Path,
    commit_index: &Path,
    object_directory: &Path,
) -> Result<String, TransactionStop> {
    // The presence is asked here, where this read starts, and not at one instant the reads after it no longer share.
    the_private_index_or_refuse(commit_index)?;
    let output: GitOutput = private_git(
        context,
        cwd,
        commit_index,
        object_directory,
        &[String::from("write-tree")],
    )?;
    let text: &str = match std::str::from_utf8(output.stdout.as_slice()) {
        Ok(decoded) => decoded,
        Err(_) => return Err(GitFailure(String::from("Git returned non-UTF-8 output.")).into()),
    };
    let oid: &str = text.trim();
    if oid.is_empty() {
        return Err(GitFailure(String::from("Git returned empty private tree identity.")).into());
    }
    return Ok(String::from(oid));
}

/// What:
///  Lists the repository paths with unmerged stages,
/// once each,
/// in first-seen order.
/// Why:
///   A conflicted path cannot be committed by automatic fixes,
/// so preparation refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listUnmergedIndexPaths({ gitPath, cwd, indexPath });
/// ```
pub fn list_unmerged_index_paths(
    context: &GitContext,
    cwd: &Path,
    commit_index: &Path,
) -> Result<Vec<Vec<u8>>, GitFailure> {
    // `--full-name`: the names are handed to `:(top,literal)<path>` specs and to the person, and a commit run
    // from a subdirectory would otherwise be answered with names read from that directory.
    let output: GitOutput = run_git_checked(
        context,
        &indexed_request(
            context,
            cwd,
            &["ls-files", "--unmerged", "-z", "--full-name"],
            Some(commit_index),
            None,
        ),
    )?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for record in output.stdout.split(is_nul_byte) {
        let Some(tab) = record.iter().position(is_tab_byte) else {
            continue;
        };
        let path: Vec<u8> = record[tab + 1..].to_vec();
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    return Ok(paths);
}

/// What:
///  Lists the tracked paths the working tree no longer holds whose deletion is not staged in the private index.
/// Why:
///  A commit of an index that names no paths keeps those files in the commit,
///  and a merge that finishes this way says so in one warning line per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listUnstagedDeletions({ gitPath, cwd, commitIndex });
/// ```
pub(crate) fn list_unstaged_deletions(
    context: &GitContext,
    cwd: &Path,
    commit_index: &Path,
) -> Result<Vec<Vec<u8>>, GitFailure> {
    let output: GitOutput = run_git_checked(
        context,
        &indexed_request(
            context,
            cwd,
            &["diff-files", "--name-only", "-z", "--diff-filter=D"],
            Some(commit_index),
            None,
        ),
    )?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for path in output.stdout.split(is_nul_byte) {
        if !path.is_empty() {
            paths.push(path.to_vec());
        }
    }
    return Ok(paths);
}

/// What:
///  Lists the paths the private index changes against the recorded base.
/// Why:
///   The base is the recorded one,
/// so a landing that moved `HEAD` since invocation changes nothing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listChangedIndexPaths({ gitPath, cwd, indexPath, baseRevision, objectDirectory });
/// ```
pub fn list_changed_index_paths(
    context: &GitContext,
    cwd: &Path,
    commit_index: &Path,
    base_revision: &str,
    object_directory: &Path,
) -> Result<Vec<Vec<u8>>, TransactionStop> {
    // The presence is asked here, where this read starts: a gone copy answers with every path of the base as deleted.
    the_private_index_or_refuse(commit_index)?;
    let output: GitOutput = run_git_checked(
        context,
        &indexed_request(
            context,
            cwd,
            &["diff", "--cached", "--name-only", "-z", base_revision],
            Some(commit_index),
            Some(object_directory),
        ),
    )?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for path in output.stdout.split(is_nul_byte) {
        if !path.is_empty() {
            paths.push(path.to_vec());
        }
    }
    return Ok(paths);
}
