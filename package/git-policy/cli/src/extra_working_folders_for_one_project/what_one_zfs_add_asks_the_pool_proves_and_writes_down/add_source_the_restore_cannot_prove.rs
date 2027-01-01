//! What:
//!  The reasons a main checkout cannot be the source of the clone this route fills,
//!  because the fill's own restore would refuse it after the clone is made:
//!  a Git repository of its own that `git clean --force -d` keeps,
//!  and a directory where the index records a file.
//! Why:
//!  The fill restores the mounted clone through the snapshot rung's own restore
//!  (`add_fill.rs`,
//!  `worktree_dirty_restore.rs`),
//!  and both shapes end that restore after the snapshot has been taken:
//!  the clean keeps a repository of its own and the proof names it as untracked,
//!  and the removal before the reset cannot unlink a directory with the tools it holds.
//!  Nothing of this release settles a failed restore at a slot:
//!  the claim,
//!  the locked registration,
//!  the mounted clone and the origin snapshot stay,
//!  and the settle that destroys them is plan step 14's
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  and `SPEC.md`,
//!  "What this release does not yet do").
//!  So the preflight asks these questions before the claim,
//!  and an add whose source holds one takes the ladder,
//!  whose failed restore destroys its own stage and falls back to Git's own checkout.
//!  A clean source is asked nothing:
//!  the fill restores nothing then.
//!  Neither question starts Git:
//!  the untracked names are the ones the source check's `git status` listed,
//!  and the index is the one that check read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reasons = reasonsTheRestoreCannotProve(source); // []: the fill can hold this source
//! ```

use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean_nested_repositories::repositories_beneath;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain;
/// Import what the source check's status listed.
/// What:
///     the counts and names `git status` gave for a source with uncommitted changes.
/// Why:
///     The untracked folders are judged from these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangedPaths } from '../filling_one_worktree/worktree_snapshot_source_changed_paths';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::ChangedPaths;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "addSourceTheRestoreCannotProve";

// What:
//  How many times this thread asked whether a tracked path holds a directory.
// Why:
//  A control of the preflight reads this count rather than a duration,
//  so it shows that a source whose tracked proof passed asks this question no second time.
//
// In TS you'd write (pseudocode):
// ```ts
// let directoryQuestionCalls = 0;
// ```
#[cfg(test)]
thread_local! {
    /// The calls this thread made.
    pub(crate) static DIRECTORY_QUESTION_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
///  Every reason the fill's restore could not prove a copy of this source,
///  or why one of the questions could not be asked.
/// Why:
///  The preflight asks this before the claim,
///  and a reason here makes the whole route decline:
///  the ladder serves the add and settles a restore that fails there.
///  An answer the wrapper could not get is an error rather than a reason,
///  because a question that was never answered proves nothing about the source,
///  and the caller declines on either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonsTheRestoreCannotProve(source): string[]; // throws when a question cannot be asked
/// ```
pub fn reasons_the_restore_cannot_prove(source: &SnapshotSource) -> Result<Vec<String>, String> {
    return reasons_the_restore_cannot_prove_when(source, false);
}

/// What:
///  `reasons_the_restore_cannot_prove` told whether the source's tracked proof passed.
/// Why:
///  A passed tracked proof already compared every index entry with its file's type and stat data,
///  so asking whether a tracked path holds a directory would be the same walk a second time.
///  Every other source asks that question exactly as before,
///  and the reasons stay in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonsTheRestoreCannotProveWhen(source: SnapshotSource, trackedProofPassed: boolean): string[]
/// ```
pub(crate) fn reasons_the_restore_cannot_prove_when(
    source: &SnapshotSource,
    tracked_proof_passed: bool,
) -> Result<Vec<String>, String> {
    let mut reasons: Vec<String> = Vec::new();
    // What: `let Some(changes) = ... else` takes the status listing out of the source, and leaves where there is none.
    // Why:  only a source with uncommitted changes has one, and only such a source is restored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source.dirty === undefined) return []; const changes = source.dirty;
    // ```
    let Some(changes) = source.dirty.as_ref() else {
        return Ok(reasons);
    };
    if !tracked_proof_passed
        && let Some(path) =
            a_directory_where_the_index_records_a_file(source, changes.tracked_paths.as_slice())?
    {
        reasons.push(format!("{} is a directory where the index records a file, so the restored worktree could not equal Git's own checkout", shown(path.as_slice())));
    }
    let mut kept: Vec<String> =
        repositories_the_clean_keeps_untracked((source.root.as_path(), changes))?;
    reasons.append(&mut kept);
    for reason in &reasons {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(TAG, reason.as_str());
    }
    return Ok(reasons);
}

/// What:
///  The paths of the source whose names are printed in a refusal,
///  with every control character replaced.
/// Why:
///   A path in a sentence a person reads must not carry an escape sequence or start a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = (path: Buffer) => plain(path.toString());
/// ```
fn shown(path: &[u8]) -> String {
    return plain(String::from_utf8_lossy(path).as_ref());
}

/// What:
///  The first tracked path that holds a directory in the source,
///  if any,
///  among the tracked paths a status named as changed.
/// Why:
///   The restore removes the files whose bytes its reset cannot see before it resets,
///   and it removes each of them as a file or a link.
///   A directory at a tracked path cannot be removed that way,
///   so the restore ends,
///   and Git's own checkout would have replaced it with the commit's file.
///  Only the tracked paths the status named are examined,
///  in index order,
///  so no unchanged tracked path is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aDirectoryWhereTheIndexRecordsAFile(source): string | undefined;
/// ```
fn a_directory_where_the_index_records_a_file(
    source: &SnapshotSource,
    tracked_paths: &[Vec<u8>],
) -> Result<Option<Vec<u8>>, String> {
    if tracked_paths.is_empty() {
        return Ok(None);
    }
    // What: count this call on this thread for a control, in a test build only.
    // Why:  a control reads how often the preflight asked this question rather than timing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inTestBuild) directoryQuestionCalls += 1;
    // ```
    #[cfg(test)]
    DIRECTORY_QUESTION_CALLS.with(|count| count.set(count.get() + 1));
    let Some(entries) = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    ) else {
        return Err(String::from(
            "the index of the main checkout has a layout the reader does not know",
        ));
    };
    let wanted: HashSet<&[u8]> = tracked_paths
        .iter()
        .map(|path| return path.as_slice())
        .collect();
    let held: std::fs::File = match open_root(source.root.as_path()) {
        Ok(held) => held,
        Err(error) => {
            return Err(format!(
                "the main checkout cannot be opened without following a link ({error})"
            ));
        }
    };
    let Ok(mut chain) = DirectoryChain::new(&held) else {
        return Err(String::from("the main checkout cannot be examined"));
    };
    for entry in &entries {
        if !wanted.contains(entry.path.as_slice()) {
            continue;
        }
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(entry.path.as_slice())))
        else {
            continue;
        };
        let Some((name, parents)) = names.split_last() else {
            continue;
        };
        let Some(directory) = chain.directory(parents).ok() else {
            continue;
        };
        let Ok(metadata) = entry_metadata_at(directory, name.as_os_str()) else {
            continue;
        };
        if metadata.is_dir() {
            return Ok(Some(entry.path.clone()));
        }
    }
    return Ok(None);
}

/// What:
///  The reasons the copy's clean would leave an untracked path behind,
///  one per Git repository of the source's own that the proof would then name.
///  `&ChangedPaths` borrows what the source check's `git status` listed.
/// Why:
///   `git clean --force -d` keeps every directory that holds a `.git` entry of its own (`builtin/clean.c`,
///  `REMOVE_DIR_KEEP_NESTED_GIT`),
///   and the proof lists what it left as still untracked.
///   A directory Git lists as untracked is not one the restore carries:
///  the two listings are Git's own and a directory is either untracked or ignored,
///  so the proof names every such directory and the route declines it.
///  The untracked names are the ones `git status` listed for the source check,
///  with a wholly untracked directory as one name,
///  so this question starts no Git process;
///  a repository under an ignored directory is not among them.
///  They are of the moment of that status,
///  like the counts the restore is judged by.
///  A repository made later is in no list here,
///  as one made after this question never was:
///  the restore's own proof names what its clean left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoriesTheCleanKeepsUntracked(root, changes): string[]; // throws when a directory cannot be read
/// ```
fn repositories_the_clean_keeps_untracked(
    (root, changes): (&Path, &ChangedPaths)
) -> Result<Vec<String>, String> {
    let mut reasons: Vec<String> = Vec::new();
    for name in &changes.untracked {
        if !name.ends_with(b"/") {
            continue;
        }
        let Ok(names) = plain_components(Path::new(OsStr::from_bytes(name.as_slice()))) else {
            continue;
        };
        if repositories_beneath(root, names.as_slice())?.is_empty() {
            continue;
        }
        reasons.push(format!("{} holds a Git repository of its own, which `git clean --force -d` keeps, and no ignore rule covers the directory, so the restored worktree would still name it as untracked", shown(name.as_slice())));
    }
    return Ok(reasons);
}

/// Source shapes the restore cannot prove stay out of the release executable.
#[cfg(test)]
#[path = "add_source_the_restore_cannot_prove_tests.rs"]
mod tests;
