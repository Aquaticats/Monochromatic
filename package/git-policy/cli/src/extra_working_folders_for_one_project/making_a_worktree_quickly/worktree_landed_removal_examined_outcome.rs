//! What:
//!  What one examined worktree came to,
//!  put into the sweep's answer,
//!  and the retry record remembered or forgotten by that answer.
//! Why:
//!   A worktree kept now is tried again by a later sweep,
//!  one handed over is remembered until the service finishes it,
//!  and one that is gone or cannot be proven the wrapper made is answered for.
//!  The current candidate and a remembered one record the same facts,
//!  and one value keeps the booking function within a readable parameter count.
//!  It is a file of its own because the sweep that drives it is over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type OutcomeOfOne = { branch: string; examined: Examined; past: string[] };
//! recordExamined(place, registration, outcome, sweep);
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredWorktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_forgetting::forget_kept_if_it_is_the_record;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_one_candidate::Examined;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::HandedOverWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::KeptWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedPlace;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweep;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::RemovedAroundWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::RemovedWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::UnfinishedWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::UnprovenWorktree;
use std::path::Path;

/// What:
///  What one examined worktree came to,
///  with the branch its outcome needs.
/// Why:
///  The current candidate and a remembered one record the same facts,
///  and one value keeps the booking function within a readable parameter count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutcomeOfOne = { branch: string; examined: Examined };
/// ```
pub(super) struct OutcomeOfOne<'a> {
    /// The branch the worktree held.
    pub(super) branch: &'a str,
    /// What the examination came to.
    pub(super) examined: Examined,
}

/// What:
///  Put what one examined worktree came to into the sweep's answer,
///  and remember or forget its retry record by that answer.
/// Why:
///  A worktree kept now is tried again by a later sweep,
///  one handed over is remembered until the service finishes it,
///  and one that is gone or cannot be proven the wrapper made is answered for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordExamined(place, registration, outcome, sweep)
/// ```
pub(super) fn record_examined(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    outcome: OutcomeOfOne<'_>,
    sweep: &mut LandedSweep,
) {
    record_examined_with_read_record(place, one, outcome, None, sweep);
}

/// What:
///  Put what one retried worktree came to into the sweep's answer,
///  forgetting only the record that retry read.
/// Why:
///  A candidate pass may have written a newer record for the same worktree since the retry read its own.
///
pub(super) fn record_examined_after_retry(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    outcome: OutcomeOfOne<'_>,
    record_read: &RememberedKept,
    sweep: &mut LandedSweep,
) {
    record_examined_with_read_record(place, one, outcome, Some(record_read), sweep);
}

/// What:
///  Put one examination into the sweep's answer and forget its retry record by identity.
/// Why:
///  Both the candidate pass and the retry pass share every outcome branch and differ only in which record is dropped.
///
fn record_examined_with_read_record(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    outcome: OutcomeOfOne<'_>,
    read_record: Option<&RememberedKept>,
    sweep: &mut LandedSweep,
) {
    let OutcomeOfOne {
        branch,
        examined,
    } = outcome;
    match examined {
        Examined::Removed => {
            forget_after_examination(place, one.worktree.as_path(), read_record);
            crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::ComparisonMemory::service()
                .forget_worktree(one.worktree.as_path());
            sweep.removed.push(RemovedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
            });
        }
        Examined::RemovedAround(left) => {
            forget_after_examination(place, one.worktree.as_path(), read_record);
            crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::ComparisonMemory::service()
                .forget_worktree(one.worktree.as_path());
            sweep.removed_around.push(RemovedAroundWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                left,
            });
        }
        Examined::EmptiedAround => {
            forget_after_examination(place, one.worktree.as_path(), read_record);
            crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::ComparisonMemory::service()
                .forget_worktree(one.worktree.as_path());
            sweep.removed_emptied.push(RemovedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
            });
        }
        Examined::Unfinished(report) => {
            forget_after_examination(place, one.worktree.as_path(), read_record);
            crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::ComparisonMemory::service()
                .forget_worktree(one.worktree.as_path());
            sweep.unfinished.push(UnfinishedWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                report,
            });
        }
        Examined::Refused(report) => {
            sweep.refused.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                why: report,
            });
        }
        Examined::Handed(record) => {
            sweep.handed_over.push(HandedOverWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                record,
            });
        }
        Examined::Kept(why) => {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
                why,
            });
        }
        Examined::Unproven => {
            forget_after_examination(place, one.worktree.as_path(), read_record);
            sweep.unproven.push(UnprovenWorktree {
                worktree: one.worktree.clone(),
                branch: branch.to_owned(),
            });
        }
        Examined::Held => sweep.held += 1,
    }
}

/// What:
///  Forget the record one examination makes stale.
/// Why:
///  A retry deletes only the record it read;
///  a fresh candidate deletes any record at the worktree's name.
///
fn forget_after_examination(
    place: &LandedPlace<'_>,
    worktree: &Path,
    read_record: Option<&RememberedKept>,
) {
    if let Some(record) = read_record {
        forget_kept_if_it_is_the_record(place.common_dir, record);
        return;
    }
    forget_kept(place.common_dir, worktree);
}
