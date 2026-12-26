//! What:
//!  Whether a merge whose commit and carried work a record names is already in the branch.
//! Why:
//!  A merge made again has another commit id,
//!  so a second finisher asking only for the saved commit would merge again work the branch already holds;
//!  and a branch holding the second parent alone does not hold work carried outside the commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const landed = await theMergeIsInTheBranch({ place, root, intent, head });
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRefusal;
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    is_ancestor_awaiting,
    resolve_commit_awaiting,
};
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::{
    CapturedFile,
    CapturedIndex,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_checked_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use std::path::Path;

/// What:
///  Whether a merge whose commit is named by a record is already in the branch at `head`:
///  the merge commit itself,
///  or its second parent with the work its capture holds already in the branch.
/// Why:
///   A merge made again has another commit id,
///  so a second finisher that asks only for the saved commit sees "not contained"
///  and merges the saved merge on top although its second parent landed long ago.
///  A merge whose work is not all in the branch has not landed:
///  a captured file with other bytes than the branch's,
///  a conflict answer,
///  or a second parent the branch does not hold keeps the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theMergeIsInTheBranch({ place, root, intent, head }): Promise<boolean>;
/// ```
pub(crate) async fn the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    head: &str,
) -> Result<bool, MergeRefusal> {
    if is_ancestor_awaiting(place, root, intent.new_oid.as_str(), head).await? {
        return Ok(true);
    }
    let second: String = format!("{}^2", intent.new_oid);
    let found: Option<String> = match resolve_commit_awaiting(place, root, second.as_str()).await {
        Ok(found) => found,
        Err(error) => {
            return Err(MergeRefusal {
                error,
                began: false,
            });
        }
    };
    let Some(second_parent) = found else {
        return Ok(false);
    };
    return is_ancestor_awaiting(place, root, second_parent.as_str(), head).await;
}

/// What:
///  Whether the merge's work is in the branch and its record may go,
///  including any carried uncommitted bytes and parked conflict answers.
/// Why:
///  A branch holding the second parent alone does not hold work carried outside the commit,
///  and dropping that record would lose the person's bytes.
pub(crate) async fn the_merge_is_in_the_branch_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    head: &str,
) -> Result<bool, MergeRefusal> {
    if is_ancestor_awaiting(place, root, intent.new_oid.as_str(), head).await? {
        return Ok(true);
    }
    // A parked conflict holds answers that are in no commit of the branch, so only its own commit counts.
    if intent.conflict_paths.is_some() {
        return Ok(false);
    }
    if !the_merge_commit_or_its_second_parent_is_in_the_branch_awaiting(place, root, intent, head)
        .await?
    {
        return Ok(false);
    }
    let Some(capture) = intent.carried.as_ref() else {
        return Ok(true);
    };
    return capture_is_in_commit_awaiting(place, root, capture, head).await;
}

/// What:
///  Whether every worktree and index layer a capture holds is the entry of `commit` at that path.
/// Why:
///   Uncommitted edits the merge captured are not in the branch yet,
///  so a merge whose second parent landed before they were committed has work left to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function captureIsInCommit({ place, root, capture, commit }): Promise<boolean>;
/// ```
async fn capture_is_in_commit_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    capture: &crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::Capture,
    commit: &str,
) -> Result<bool, MergeRefusal> {
    let request: GitRequest =
        GitRequest::new(root, &["ls-tree", "-r", "-z", "--full-tree", commit]);
    let listing: Vec<u8> = match run_git_checked_awaiting(&place.git, &request).await {
        Ok(done) => done.stdout,
        Err(error) => {
            return Err(MergeRefusal {
                error: RecoveryError(error.to_string()),
                began: true,
            });
        }
    };
    let mut by_path: std::collections::HashMap<&[u8], usize> = std::collections::HashMap::new();
    for (at, path) in capture.paths.iter().enumerate() {
        by_path.insert(path.path.as_slice(), at);
    }
    let mut entries: Vec<Option<(Vec<u8>, Vec<u8>)>> = vec![None; capture.paths.len()];
    for field in listing.split(is_zero) {
        let Some(tab) = field.iter().position(is_a_tab) else {
            continue;
        };
        let Some(&at) = by_path.get(&field[tab + 1..]) else {
            continue;
        };
        let mut words = field[..tab].split(is_a_space);
        let Some(mode) = words.next() else { continue };
        let Some(_kind) = words.next() else { continue };
        let Some(oid) = words.next() else { continue };
        entries[at] = Some((mode.to_vec(), oid.to_vec()));
    }
    for (at, captured) in capture.paths.iter().enumerate() {
        let worktree = captured.worktree.as_ref().map(worktree_bytes);
        let index = captured.index.as_ref().map(index_bytes);
        for layer in [worktree, index].into_iter().flatten() {
            let Some((mode, oid)) = entries[at].as_ref() else {
                return Ok(false);
            };
            if layer.0 != mode.as_slice() || layer.1 != oid.as_slice() {
                return Ok(false);
            }
        }
    }
    return Ok(true);
}

/// The separator of a `-z` listing.
fn is_zero(byte: &u8) -> bool {
    return *byte == 0;
}

/// The byte between a tree record's words and its path.
fn is_a_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The byte between a tree record's words.
fn is_a_space(byte: &u8) -> bool {
    return *byte == b' ';
}

/// The mode and blob a captured worktree file holds.
fn worktree_bytes(file: &CapturedFile) -> (&[u8], &[u8]) {
    return (file.mode.as_bytes(), file.blob.as_bytes());
}

/// The mode and object id a captured index entry holds.
fn index_bytes(entry: &CapturedIndex) -> (&[u8], &[u8]) {
    return (entry.mode.as_bytes(), entry.oid.as_bytes());
}
