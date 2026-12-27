//! What:
//!  What the moved head holds for the merge's paths,
//!  and the ending of a merge that left nothing of itself in the checkout.
//! Why:
//!  A file holding the merge's content is evidence of an install only where the moved head does not already hold
//!  that content,
//!  and a merge with no evidence goes by its record alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const installed = holdsTheMerge(judged) && movedHeadHoldsItsOwnEntry(beyond, path);
//! ```

/// The changes of the merge whose target moved.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::{
    record_uses_install_marker,
    worktree_file_may_be_evidence,
};
/// The record removal of a settled merge.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_steps::remove_record;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryAction,
    MergeRefusal,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_the_merges_paths_judged::{
    Judged,
    Standing,
};
/// The maps of records a settling asks by path.
use std::collections::HashMap;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Whether the index or the files of a moved-branch settlement show that the merge's install began.
/// Why:
///  An index entry the new head holds still counts when its file is old;
///  a worktree file counts under the release's marker rule;
///  both read this record's marker beside the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shows = movedCheckoutShowsBegunInstall(indexBegan, changes, worktree, beyond, record); // { indexShows, wroteFile }
/// ```
pub(super) fn moved_checkout_shows_begun_install(
    index_began: bool,
    changes: &[Change],
    worktree: &[Judged],
    beyond_by_path: &HashMap<&[u8], &Change>,
    record: &Path,
) -> (bool, bool) {
    let tracked: bool = record_uses_install_marker(record);
    let marked: bool = worktree_file_may_be_evidence(record);
    let mut index_shows: bool = false;
    if index_began {
        for (change, judged) in changes.iter().zip(worktree.iter()) {
            if !moved_head_holds_its_own_entry(beyond_by_path, change.path.as_slice())
                || !holds_the_merge(judged)
            {
                index_shows = true;
                break;
            }
        }
    }
    let mut wrote_file: bool = false;
    for (judged, change) in worktree.iter().zip(changes.iter()) {
        if holds_the_merge(judged)
            && if tracked {
                marked
            } else {
                moved_head_holds_its_own_entry(beyond_by_path, change.path.as_slice())
            }
        {
            wrote_file = true;
            break;
        }
    }
    return (index_shows, wrote_file);
}

/// Whether one judgement holds the merge's content,
/// which is the evidence that Git wrote that path.
pub(super) fn holds_the_merge(judged: &Judged) -> bool {
    return judged.standing == Standing::New;
}

/// What:
///  Whether the moved head holds an entry of its own for one path,
///  rather than the merge's own entry there.
/// Why:
///   Where the moved head left a path alone,
/// it holds the merge's entry and so its content,
/// and a file holding
///  that content is explained by the head without an install;
/// an entry of its own is what makes the file evidence that the merge wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movedHeadHoldsItsOwnEntry(beyond, path): boolean; // beyond.has(path)
/// ```
pub(super) fn moved_head_holds_its_own_entry(
    beyond: &HashMap<&[u8], &Change>,
    path: &[u8],
) -> bool {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::note_looked_at(1);
    return beyond.contains_key(path);
}

/// What:
///  Drop the record of a merge that left nothing of itself in the checkout,
///  and say the branch moved.
/// Why:
///   The record is the only thing of such a merge,
/// so it goes and nothing else is written;
/// a record that cannot be removed is reported with what the caller knows of the install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyTheRecordGoes(record, began): 'branch-moved'; // rm(record)
/// ```
pub(super) fn only_the_record_goes(
    record: &Path,
    began: bool,
    keep_record: bool,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    if !keep_record && let Err(error) = remove_record(record) {
        return Err(MergeRefusal {
            error,
            began,
        });
    }
    return Ok(MergeRecoveryAction::BranchMoved);
}
