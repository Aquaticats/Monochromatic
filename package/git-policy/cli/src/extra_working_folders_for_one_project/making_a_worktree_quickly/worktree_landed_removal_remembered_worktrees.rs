//! What:
//!  Examine every kept landed worktree a later sweep remembers,
//!  after proving the same worktree and branch still stand.
//! Why:
//!  A person may remove a worktree and add another at the same path,
//!  or replace its registration,
//!  and a changed registration is left alone even if the earlier request settled as done.
//!  A branch that moved or changed since the merge landed it is somebody's new work,
//!  which keeps the worktree.
//!  It is a file of its own because the sweep that drives it is over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! retryRemembered(place, told, earlierKept, registered, examinedThisSweep, sweep);
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredWorktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    RememberedKept,
    landing_still_stands,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_examined_outcome::{
    OutcomeOfOne,
    record_examined,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::tip_of_branch;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::{
    a_branch_builds_on_tip,
    finished_branches,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_one_candidate::{
    Examined,
    examine_and_remove,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::landed_sweep_progress::mark_worktree_looked_at;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    KeptWorktree,
    LandedPlace,
    LandedSweep,
    LandedSweepProgress,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use std::collections::{
    HashMap,
    HashSet,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The registration whose worktree is the path a kept record remembers,
///  or `None` when no registration names that path.
/// Why:
///   A kept worktree is remembered by its path,
///  so a worktree the person removed takes its retry record with it,
///  and a named function takes the place of a closure that captured the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registered.find((one) => one.worktree === worktree)
/// ```
fn registration_of_worktree<'a>(
    registered: &'a [RegisteredWorktree],
    worktree: &Path,
) -> Option<&'a RegisteredWorktree> {
    for one in registered {
        if one.worktree == worktree {
            return Some(one);
        }
    }
    return None;
}

/// What:
///  Examine every kept landed worktree a later sweep remembers,
///  after proving the same worktree and branch still stand.
/// Why:
///  A person may remove a worktree and add another at the same path,
///  or replace its registration,
///  and a changed registration is left alone even if the earlier request settled as done.
///  A branch that moved or changed since the merge landed it is somebody's new work,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retryRemembered(place, told, earlierKept, registered, examinedThisSweep, sweep)
/// ```
pub(super) fn retry_remembered(
    place: &LandedPlace<'_>,
    told: &dyn TheServiceTold,
    earlier_kept: &[RememberedKept],
    registered: &[RegisteredWorktree],
    examined_this_sweep: &HashSet<PathBuf>,
    lineage: &Lineage<'_>,
    sweep: &mut LandedSweep,
    progress: &LandedSweepProgress<'_>,
) {
    // What: the finished branches of each destination branch, read once for the whole pass.
    // Why:  every remembered worktree of one destination asks the same question and would otherwise start Git
    //       three or four times each.
    let mut finished_by_destination: HashMap<String, Result<HashSet<String>, String>> = HashMap::new();
    for remembered in earlier_kept {
        if progress.control.stop_if_requested(sweep) {
            return;
        }
        if examined_this_sweep.contains(&remembered.worktree)
            || progress.already_looked.contains(&remembered.registration)
        {
            continue;
        }
        if let Some(id) = progress.sweep_id
            && let Err(reason) =
                mark_worktree_looked_at(place.common_dir, id, remembered.registration.as_path())
        {
            sweep.failed = Some(reason);
            return;
        }
        progress
            .control
            .before_worktree(remembered.worktree.as_path());
        let Some(one) = registration_of_worktree(registered, remembered.worktree.as_path()) else {
            forget_kept(place.common_dir, remembered.worktree.as_path());
            continue;
        };
        // What: note the branch the earlier merge landed it on, for every line this sweep says about it.
        // Why:  this sweep's merge ran in another branch, often `main`, and the work did not land there.
        if remembered.destination != sweep.landed_branch {
            sweep
                .landed_earlier_on
                .insert(one.worktree.clone(), remembered.destination.clone());
        }
        // What: note that this sweep did not land the work of this worktree's branch.
        // Why:  a line that keeps it says where the work landed earlier, not that this merge put it there.
        sweep.tried_again.insert(one.worktree.clone());
        // Another landing can write this record after the queued merge took
        // its registration list. Only a merge that saw the worktree can retry it.
        if place.current_root == Some(one.worktree.as_path())
            || !place.registered_before.holds(one.admin.as_path())
        {
            continue;
        }
        match one.worktree.try_exists() {
            Ok(true) => {}
            Ok(false) => {
                forget_kept(place.common_dir, remembered.worktree.as_path());
                continue;
            }
            Err(error) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "checking whether the worktree still exists failed ({error}), so the next sweep will check again"
                    ),
                });
                continue;
            }
        }
        if one.admin != remembered.registration {
            let why: String = format!(
                "the worktree {} changed its registration since a sweep kept it, and a changed registration is left alone even if the superseded request settles as done",
                one.worktree.display()
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        let standing = match identity_standing_there(&one.worktree, &one.admin) {
            Ok(standing) => standing,
            Err(why) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why,
                });
                continue;
            }
        };
        if standing != remembered.identity {
            let why: String = format!(
                "the worktree {} changed its directory identity since a sweep kept it (was {}, now {}), so it is not the worktree the record was written for and it was left exactly as it is",
                one.worktree.display(),
                remembered.identity,
                standing
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        if one.branch.is_none() {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why: String::from(
                    "the worktree has no readable checked-out branch, so a later sweep will check it again",
                ),
            });
            continue;
        }
        if one.branch.as_deref() != Some(remembered.branch.as_str()) {
            let why: String = format!(
                "the worktree {} holds another branch than {} which a sweep kept, so it was left as it is",
                one.worktree.display(),
                remembered.branch
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        let current: Option<String> =
            tip_of_branch(place.context, place.common_dir, remembered.branch.as_str());
        if current.is_none() {
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why: format!(
                    "Git could not read the tip of {}, so a later sweep will check it again",
                    remembered.branch
                ),
            });
            continue;
        }
        if current.as_deref() != Some(remembered.tip.as_str()) {
            let why: String = format!(
                "the branch {} has moved since its work landed, so somebody began to work there again",
                remembered.branch
            );
            forget_kept(place.common_dir, remembered.worktree.as_path());
            sweep.kept.push(KeptWorktree {
                worktree: one.worktree.clone(),
                branch: remembered.branch.clone(),
                why,
            });
            continue;
        }
        match landing_still_stands(place.context, place.common_dir, remembered) {
            Ok(true) => {}
            Ok(false) => {
                forget_kept(place.common_dir, remembered.worktree.as_path());
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "{} no longer contains the recorded tip of {}: it has changed since the work landed there, so the old removal was canceled",
                        remembered.destination, remembered.branch
                    ),
                });
                continue;
            }
            Err(reason) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "the merge into {} could not be verified ({reason}), so a later sweep will check again",
                        remembered.destination
                    ),
                });
                continue;
            }
        }
        // A record an earlier release wrote can name a base that was only brought into a branch made from it
        // (issue 7271), so the direction is asked again, and such a record is dropped.
        if !lineage.landed(
            remembered.branch.as_str(),
            format!("refs/heads/{}", remembered.destination).as_str(),
        ) {
            forget_kept(place.common_dir, remembered.worktree.as_path());
            continue;
        }
        let finished_entry = finished_by_destination
            .entry(remembered.destination.clone())
            .or_insert_with(|| {
                return finished_branches(
                    place.context,
                    place.common_dir,
                    lineage,
                    remembered.destination.as_str(),
                );
            });
        let finished: &HashSet<String> = match finished_entry {
            Ok(found) => found,
            Err(reason) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "the branches that finished on {} could not be read ({reason}), so a later sweep will check again",
                        remembered.destination
                    ),
                });
                continue;
            }
        };
        match a_branch_builds_on_tip(
            place.context,
            place.common_dir,
            lineage,
            remembered.branch.as_str(),
            remembered.tip.as_str(),
            remembered.destination.as_str(),
            finished,
            remembered.landed_commit.as_deref(),
        ) {
            Ok(Some(builder)) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "the branch {builder} contains its tip and is still built on, so the worktree stays"
                    ),
                });
                continue;
            }
            Ok(None) => {}
            Err(reason) => {
                sweep.kept.push(KeptWorktree {
                    worktree: one.worktree.clone(),
                    branch: remembered.branch.clone(),
                    why: format!(
                        "the branches that contain its tip could not be read ({reason}), so a later sweep will check again"
                    ),
                });
                continue;
            }
        }
        let examined: Examined = examine_and_remove(
            place,
            told,
            one,
            registered,
            &LinuxOperations,
            Some(remembered),
        );
        record_examined(
            place,
            one,
            OutcomeOfOne {
                branch: remembered.branch.as_str(),
                examined,
            },
            sweep,
        );
    }
}
