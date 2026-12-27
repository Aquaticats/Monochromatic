//! What:
//!  Finds the paths of a merge that hold what an earlier commit of the branch held there,
//!  and of those the ones the merge would write conflict markers into.
//! Why:
//!  A landed commit can leave its old bytes on disk for a moment,
//!  and a person may set a file back on purpose.
//!  Nobody edited such a file in this merge,
//!  so markers in it look like somebody's work:
//!  the merge keeps the file whole and names it.
//!  This is a kindness beside the merge and never a condition of it:
//!  when a question here goes unanswered,
//!  the merge goes on as if no such file stood there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = pathsKeptWhole(git, root, head, target, pathsInTheWay);
//! ```

/// One path the merge keeps whole,
/// as the steps that write the merge take it.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    KeptStalePath,
    TAG,
};
/// Lines for the log of a person who asks for them.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Reading the word-level result of a three-way text merge.
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::{
    WordMerge,
    merge_by_word,
};
/// Reading the entries a tree holds at named paths.
use crate::what_a_landed_commit_owes_the_index::owed_index_entries::tree_entries;
/// The request and its answer.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The Git answers about history,
/// index,
/// disk and tree objects.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_stale_branch_paths_git_answers::{
    blob_bytes,
    disk_entry,
    earlier_commits,
    index_entries_all,
    merge_tree_object,
    short_commit,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// One path whose worktree content equals an earlier commit's content of that path on this branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StalePath = { path: Uint8Array; commit: string; object: string };
/// ```
struct StalePath {
    /// The repository-relative path.
    path: Vec<u8>,
    /// The earlier commit whose content this path holds.
    commit: String,
    /// The worktree content's object name.
    object: String,
}

/// The object format of a tree's entries,
/// by the length of their object names.
fn object_format_of<'a>(mut oids: impl Iterator<Item = &'a (String, String)> + 'a) -> crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat{
    if oids.any(|(_, oid)| return oid.len() == 64) {
        return crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha256;
    }
    return crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat::Sha1;
}

/// What:
///  The candidates whose worktree content equals an earlier commit's content of that path on this branch,
///  with an index entry that is that content or the branch's own.
/// Why:
///  Such a path may be a person's deliberate restore of earlier bytes,
///  so the merge must never overwrite it silently.
///  All candidates' branch tree,
///  index and disk state are read once;
///  only those left ask history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleBranchPaths(git, root, head, candidates): StalePath[];
/// ```
fn stale_branch_paths(
    git: &GitContext,
    root: &Path,
    head: &str,
    candidates: &[Vec<u8>],
) -> Result<Vec<StalePath>, String> {
    let mut stale: Vec<StalePath> = Vec::new();
    if candidates.is_empty() {
        return Ok(stale);
    }
    let head_entries = tree_entries(git, root, head, candidates)
        .map_err(|code| return format!("the branch tree cannot be read ({code:?})"))?;
    let index_entries_map = index_entries_all(git, root, candidates)?;
    let format: crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat = object_format_of(head_entries.values());
    for path in candidates {
        let Some(worktree_entry) = disk_entry(root, path.as_slice(), format) else {
            continue;
        };
        let head_entry: Option<(String, String)> = head_entries.get(path).cloned();
        // A path the branch does not hold is never kept whole,
        // and Git would walk the whole history to say that no commit names it.
        if head_entry.is_none() || head_entry.as_ref() == Some(&worktree_entry) {
            continue;
        }
        let index_entry: Option<(String, String)> = index_entries_map.get(path).cloned();
        if index_entry.as_ref() != Some(&worktree_entry) && index_entry != head_entry {
            continue;
        }
        let commits: Vec<String> = earlier_commits(git, root, head, path.as_slice())?;
        for commit in commits {
            if commit == head {
                continue;
            }
            let entries = tree_entries(git, root, commit.as_str(), std::slice::from_ref(path))
                .map_err(|code| {
                    return format!("an earlier tree cannot be read ({code:?})");
                })?;
            if entries.get(path) == Some(&worktree_entry) {
                stale.push(StalePath {
                    path: path.clone(),
                    commit,
                    object: worktree_entry.1.clone(),
                });
                break;
            }
        }
    }
    return Ok(stale);
}

/// What:
///  The stale paths on which carrying the bytes through the merge would write markers.
/// Why:
///  Only these are kept whole:
///  on every other one the two sides fit together,
///  and the merge writes the result as for any edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stalePathsThatWouldGetMarkers(git, root, head, mergeTree, stale): StalePath[];
/// ```
fn stale_paths_that_would_get_markers(
    git: &GitContext,
    root: &Path,
    head: &str,
    merge_tree: &str,
    stale: &[StalePath],
) -> Result<Vec<StalePath>, String> {
    let mut found: Vec<StalePath> = Vec::new();
    for path in stale {
        let head_entries = tree_entries(git, root, head, std::slice::from_ref(&path.path))
            .map_err(|code| return format!("the branch tree cannot be read ({code:?})"))?;
        let merged_entries = tree_entries(git, root, merge_tree, std::slice::from_ref(&path.path))
            .map_err(|code| return format!("the merge tree cannot be read ({code:?})"))?;
        let Some((_mode, head_oid)) = head_entries.get(&path.path) else {
            continue;
        };
        let Some((_merged_mode, merged_oid)) = merged_entries.get(&path.path) else {
            continue;
        };
        if head_oid == merged_oid {
            continue;
        }
        let base: Vec<u8> = blob_bytes(git, root, head_oid.as_str())?;
        let ours: Vec<u8> = blob_bytes(git, root, path.object.as_str())?;
        let theirs: Vec<u8> = blob_bytes(git, root, merged_oid.as_str())?;
        if matches!(
            merge_by_word(base.as_slice(), ours.as_slice(), theirs.as_slice()),
            WordMerge::Conflict { .. }
        ) {
            found.push(StalePath {
                path: path.path.clone(),
                commit: path.commit.clone(),
                object: path.object.clone(),
            });
        }
    }
    return Ok(found);
}

/// What:
///  The paths of the merge that are kept whole,
///  each with the short name of the commit whose content it holds,
///  or an error that says which question Git did not answer.
/// Why:
///  The question mark ends every step early,
///  and the one caller decides what an unanswered question means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPathsKeptWhole(git, root, head, target, inTheWay): KeptStalePath[]; // throws
/// ```
fn find_paths_kept_whole(
    git: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
    in_the_way: &[Vec<u8>],
) -> Result<Vec<KeptStalePath>, String> {
    let mut kept: Vec<KeptStalePath> = Vec::new();
    let stale: Vec<StalePath> = stale_branch_paths(git, root, head, in_the_way)?;
    if stale.is_empty() {
        return Ok(kept);
    }
    let Some(tree) = merge_tree_object(git, root, head, target)? else {
        return Ok(kept);
    };
    for found in
        stale_paths_that_would_get_markers(git, root, head, tree.as_str(), stale.as_slice())?
    {
        let short: String = short_commit(git, root, found.commit.as_str())?;
        kept.push(KeptStalePath {
            path: found.path,
            short_commit: short,
        });
    }
    return Ok(kept);
}

/// What:
///  The paths of the merge that are kept whole,
///  and none when a question to Git goes unanswered.
/// Why:
///  A merge must not fail,
///  nor go to native Git which refuses it over the person's own files,
///  because this look at history failed.
///  Without the answer the merge treats those files as it treats every edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsKeptWhole(git, root, head, target, inTheWay): KeptStalePath[];
/// ```
pub(crate) fn paths_kept_whole(
    git: &GitContext,
    root: &Path,
    head: &str,
    target: &str,
    in_the_way: &[Vec<u8>],
) -> Vec<KeptStalePath> {
    return match find_paths_kept_whole(git, root, head, target, in_the_way) {
        Ok(kept) => kept,
        Err(reason) => {
            debug(
                TAG,
                format!("files set back to an earlier commit were not looked for: {reason}")
                    .as_str(),
            );
            Vec::new()
        }
    };
}

/// The paths a person set back,
/// read from a real repository.
#[cfg(test)]
#[path = "merge_isolation_stale_branch_paths_tests.rs"]
mod tests;
