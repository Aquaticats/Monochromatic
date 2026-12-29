//! What:
//!  The kept-worktree reason and retry record of one landed candidate.
//! Why:
//!  The sweep and its retry record the same facts,
//!  and keeping these helpers apart holds their files under the line budget.

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredWorktree;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    KeptWorktree,
    LandedPlace,
    LandedSweep,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_of_a_branch::checkout_of_branch;
use std::path::PathBuf;

/// What:
///  The facts one kept worktree record is built from.
/// Why:
///  One struct keeps the record builder under the argument limit.
struct KeptRecordFields<'a> {
    /// Where the sweep looks.
    place: &'a LandedPlace<'a>,
    /// The worktree registration the record names.
    one: &'a RegisteredWorktree,
    /// The branch the worktree holds.
    branch: &'a str,
    /// The commit the branch held when the merge landed it.
    tip: &'a str,
    /// The branch the work landed on.
    destination: &'a str,
    /// The commit the destination branch held when the work landed.
    landing_commit: Option<&'a str>,
    /// The words a person reads about the worktree.
    why: &'a str,
    /// Why the tip's maker could not be proven,
    /// when that is what kept the worktree.
    tip_kept_reason: Option<&'a str>,
}

/// What:
///  One candidate kept for its unproven tip maker.
/// Why:
///  One struct keeps the push under the argument limit.
pub(super) struct TipKeptCandidate<'a> {
    /// Where the sweep looks.
    pub(super) place: &'a LandedPlace<'a>,
    /// The worktree registration the candidate has.
    pub(super) one: &'a RegisteredWorktree,
    /// The branch the worktree holds.
    pub(super) branch: String,
    /// The commit the branch held when the merge landed it.
    pub(super) tip: &'a str,
    /// The branch the work landed on.
    pub(super) destination: &'a str,
    /// The commit the destination branch held when the work landed.
    pub(super) landing_commit: Option<&'a str>,
    /// Why the maker could not be proven.
    pub(super) reason: &'a str,
    /// The branch this sweep's merge ran in.
    pub(super) sweep_destination: &'a str,
}

/// The words a kept-for-a-builder line carries,
/// after writing the retry record a later sweep reads.
pub(super) fn kept_for_a_builder(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    branch: &str,
    tip: &str,
    destination: &str,
    landing_commit: Option<&str>,
    builder: &str,
) -> String {
    let why: String = format!(
        "the branch {builder} contains its tip and is still built on, so the worktree stays"
    );
    return kept_with_a_reason(KeptRecordFields {
        place,
        one,
        branch,
        tip,
        destination,
        landing_commit,
        why: why.as_str(),
        tip_kept_reason: None,
    });
}

/// The words and retry record of a worktree kept because its tip's maker cannot be told.
pub(super) fn kept_for_a_tip(
    place: &LandedPlace<'_>,
    one: &RegisteredWorktree,
    branch: &str,
    tip: &str,
    destination: &str,
    landing_commit: Option<&str>,
    why: &str,
) -> String {
    return kept_with_a_reason(KeptRecordFields {
        place,
        one,
        branch,
        tip,
        destination,
        landing_commit,
        why,
        tip_kept_reason: Some(why),
    });
}

/// Push one candidate kept for its unproven tip maker and write its retry record.
pub(super) fn keep_candidate_for_a_tip(
    candidate: TipKeptCandidate<'_>,
    sweep: &mut LandedSweep,
) {
    let TipKeptCandidate {
        place,
        one,
        branch,
        tip,
        destination,
        landing_commit,
        reason,
        sweep_destination,
    } = candidate;
    if destination != sweep_destination {
        sweep
            .landed_earlier_on
            .insert(one.worktree.clone(), destination.to_owned());
    }
    let why: String = kept_for_a_tip(
        place,
        one,
        branch.as_str(),
        tip,
        destination,
        landing_commit,
        reason,
    );
    sweep.kept.push(KeptWorktree {
        worktree: one.worktree.clone(),
        branch,
        why,
    });
}

/// Write the retry record and answer the words a person reads,
/// naming a record that could not be written.
fn kept_with_a_reason(fields: KeptRecordFields<'_>) -> String {
    let KeptRecordFields {
        place,
        one,
        branch,
        tip,
        destination,
        landing_commit,
        why,
        tip_kept_reason,
    } = fields;
    let record_problem: Option<String> =
        match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
            &one.worktree,
            &one.admin,
        ) {
            Ok(standing) => {
                let checkout: Option<PathBuf> = checkout_of_branch(
                    place.context,
                    place.common_dir,
                    destination,
                    one.worktree.as_path(),
                )
                .ok()
                .flatten();
                let remembered = RememberedKept {
                    worktree: one.worktree.clone(),
                    registration: one.admin.clone(),
                    identity: standing,
                    branch: branch.to_owned(),
                    destination: destination.to_owned(),
                    tip: tip.to_owned(),
                    landed_commit: landing_commit.map(str::to_owned),
                    source_root: checkout,
                    notice: None,
                    tip_kept_reason: tip_kept_reason.map(str::to_owned),
                };
                crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
                    place.common_dir,
                    &remembered,
                )
                .err()
            }
            Err(reason) => Some(reason),
        };
    return match record_problem {
        None => why.to_owned(),
        Some(reason) => format!("{why}; no retry record was written ({reason})"),
    };
}
