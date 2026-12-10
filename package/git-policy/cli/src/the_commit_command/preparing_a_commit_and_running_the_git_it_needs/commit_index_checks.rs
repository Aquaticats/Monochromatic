//! What:
//!  The questions about the private index that this process answers without a Git start:
//!  whether it holds exactly the base revision's tree,
//!  and which of the selected paths the real index stages as additions.
//! Why:
//!  An index that already holds the base has nothing for `read-tree --reset` to remove,
//!  so the in-process reader saves a Git start and the rewrite of the whole index;
//!  a question the reader declines is answered the slow way,
//!  never by guessing.
//!  Native `git commit -- <path>` takes an addition's worktree content without asking an ignore rule,
//!  and the private index starts from the base,
//!  so those additions have to be carried into it (issue #1807).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readerAnswer(['diff-index', '--cached', '--name-only', '-z', '--no-renames', base], privateIndex)?.stdout.length === 0
//! ```

/// The one in-process write that carries them with the stat data the real index recorded.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_carried_additions::{
    CarriedAdditions,
    write_carried_additions,
};
/// The selection a commit names,
///  whose pathspec file this step reads.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_selection::IndexSelection;
/// The staged additions carried into the explicit-path index,
/// and the pathspec-file reader.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_staged_additions::{
    StagedAddition,
    carry_additions,
    pathspecs_of_file,
    staged_additions_selected,
};
/// The private index and object store a commit's preparation selects,
///  and the request builder of its Git starts.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::private_index_request::{
    CaptureIndexes,
    indexed_request,
};
/// The transaction Git wrapper:
///  the context a question is asked in,
///  and the failure a carried addition reports.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;
/// What:
///  The access and modification times one index file has,
///  or nothing when they cannot be read.
/// Why:
///  The private index is written with the times of the index its carried stat data came from,
///  which is what makes Git's racy rule judge exactly the files native Git judges.
///  A file whose times this cannot read is one the carry declines,
///  and Git's own `update-index` then writes the entries without stat data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexFileTimes = (file) => { try { const s = stat(file); return [s.atime, s.mtime]; } catch { return undefined; } };
/// ```
pub(crate) fn index_file_times(
    file: &Path
) -> Option<(std::time::SystemTime, std::time::SystemTime)> {
    // What: the file's own recorded facts, or nothing when the operating system cannot answer about it.
    // Why:  one answer carries both times, so the file is asked once.
    let held: std::fs::Metadata = std::fs::metadata(file).ok()?;
    // What: the access time, which is absent in the same way the answer above is.
    // Why:  publication sets both times together, so one missing time is a file this carry cannot date.
    let accessed: std::time::SystemTime = held.accessed().ok()?;
    // What: the modification time, which is the one Git's racy rule compares.
    // Why:  it is the date the record of every carried entry was taken under.
    let modified: std::time::SystemTime = held.modified().ok()?;
    // What: the pair as one answer, and `Some` is the present variant of `Option`.
    // Why:  the caller writes both times onto the private index in one publication.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [accessed, modified];
    // ```
    return Some((accessed, modified));
}

/// What:
///  Whether the private index holds exactly the tree of the base revision,
/// answered without starting Git.
/// Why:
///   The in-process reader of `diff-index --cached` lists the paths whose entry differs from the tree;
/// it declines an index
///  it does not fully understand (unmerged,
/// intent-to-add,
/// sparse,
/// split) and a tree it cannot read,
/// and a declined question
///  is "not known to be equal",
/// which takes the slow way.
///  The private index is the one asked and not the captured one it was copied from:
///  a copy the intent-to-add entries were left out of is missing files the base holds,
///  and the reset below is what puts them back into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readerAnswer(['diff-index', '--cached', '--name-only', '-z', '--no-renames', base], privateIndex)?.stdout.length === 0
/// ```
pub(crate) fn index_equals_base(
    context: &GitContext,
    cwd: &Path,
    indexes: &CaptureIndexes,
    base_revision: &str,
) -> bool {
    // The question is answered in process from the whole captured index and the base tree, which no Git child covers, so the
    // record names it: an explicit-path preparation whose milliseconds went here would otherwise look unexplained.
    let began: std::time::Instant = std::time::Instant::now();
    let equals: bool = reads_itself_as_the_base(context, cwd, indexes, base_revision);
    crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::note_span(
        crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::INDEX_EQUALS_BASE,
        began.elapsed(),
    );
    return equals;
}

/// What:
///  `index_equals_base` without the note of how long the question took.
/// Why:
///   The note covers the question a reader declined as well as the one it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readerAnswer(...)?.stdout.length === 0
/// ```
fn reads_itself_as_the_base(
    context: &GitContext,
    cwd: &Path,
    indexes: &CaptureIndexes,
    base_revision: &str,
) -> bool {
    let request = indexed_request(
        context,
        cwd,
        &[
            "diff-index",
            "--cached",
            "--name-only",
            "-z",
            "--no-renames",
            base_revision,
        ],
        Some(indexes.commit_index.as_path()),
        Some(indexes.object_directory.as_path()),
    );
    return match crate::running_the_real_git_program::answering_questions_without_starting_git::trying_in_process_answers_first::try_request(context, &request) {
        Some(answer) => answer.code == Some(0) && answer.stdout.is_empty(),
        None => false,
    };
}

/// What:
///  Makes the selected paths that the real index stages as additions tracked in the private index.
/// Why:
///   Native `git commit -- <path>` takes such a path's worktree content without asking an ignore rule,
///  and the private index,
/// which starts from the base,
/// would otherwise apply the rule (issue #1807).
///  A pathspec file that this wrapper cannot read leaves the selection to Git alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await carrySelectedStagedAdditions({ context, cwd, indexes, selection });
/// ```
pub(crate) fn carry_selected_staged_additions(
    context: &GitContext,
    cwd: &Path,
    indexes: &CaptureIndexes,
    selection: &IndexSelection,
) -> Result<(), GitFailure> {
    let mut pathspecs: Vec<OsString> = selection.pathspecs.to_vec();
    if let Some(file) = selection.pathspec_file {
        // A file that cannot be read now fails in `git add` with Git's own message.
        // The read is the plain one, so a named pipe at the name answers at once instead of holding the commit, and the
        //  handle's own type decides what is read; the bound is the one the selection readers take.
        let Ok(bytes) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
            file,
            crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_selection::PATHSPEC_FILE_LIMIT,
        ) else {
            return Ok(());
        };
        let Some(listed) = pathspecs_of_file(bytes.as_slice(), selection.pathspec_file_nul) else {
            return Ok(());
        };
        pathspecs.extend(listed);
    }
    // What: an addition is a path the real index holds while the base index this commit just reset to does not, and
    //  both are files this command already holds.
    // Why:  the page measured the additions question at 6,601 ms over 20,000 new paths, and a start per chunk of the
    //  same names is what the staged-deletion question already pays; a selection that names anything but single files
    //  is Git's to match, and then the start below answers exactly as before.
    let named: Vec<&OsString> = pathspecs.iter().collect();
    // What: the answer the in-process reader gives, or nothing when a selection of anything but single files is Git's
    //  own to match.
    // Why:  one reading of the real index and the base index answers the whole selection without a Git start.
    let carried: Option<CarriedAdditions> = if named.is_empty() {
        None
    } else {
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_entries_at_named_paths::additions_at_named_paths(
            context,
            cwd,
            indexes.captured_index.as_path(),
            indexes.commit_index.as_path(),
            named.as_slice(),
        )
    };
    if let Some(additions) = carried.as_ref() {
        // An answer with no entry in it carries nothing, so no index is read, written or started for it.
        if additions.entries.is_empty() {
            return Ok(());
        }
        // What: the carry written in process, with the stat data the real index recorded for every carried file.
        // Why:  `git update-index --cacheinfo` records no stat data, so the staging that follows reads and hashes each
        //  carried file again although the real index already hashed it when it staged it; an entry written with that
        //  record makes the staging find every unchanged file current.
        //  The private index takes the times of the copy those records were read from, because Git hashes an entry
        //  whose record is not older than the index file's own date: an index dated by its own write is newer than
        //  every record, and Git then trusts one a same-size rewrite inside the tick left equal
        //  (`publish_unsynced` in `index_reset_publish.rs`).
        //  A copy whose times cannot be read leaves the carry to Git's own `update-index`, which records no stat data
        //  and hashes every carried path.
        if let Some(times) = index_file_times(indexes.captured_index.as_path())
            && write_carried_additions(indexes.commit_index.as_path(), additions, times)
        {
            return Ok(());
        }
    }
    // What: the answer Git's own listing gives, and the `update-index` that writes it without stat data.
    // Why:  this is the path for a selection of anything but single files, and for a private index this process could
    //  not read or write in Git's shape; it is the carry exactly as it stood before the in-process write.
    let additions: Vec<StagedAddition> = staged_additions_selected(
        context,
        cwd,
        indexes.captured_index.as_path(),
        selection.base_revision,
        pathspecs.as_slice(),
    )?;
    return carry_additions(
        context,
        cwd,
        indexes.commit_index.as_path(),
        indexes.object_directory.as_path(),
        additions.as_slice(),
    );
}
