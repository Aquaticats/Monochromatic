//! What:
//!  Which branches the merge that just ran landed:
//!  the branches fully contained in its new head and not in the head before it,
//!  the branches the merge brought to their own base or to the main branch
//!  (`worktree_branch_which_was_made_from_which.rs`),
//!  the branches whose own reflog says they have committed,
//!  and the branches whose tip another branch's reflog names.
//! Why:
//!   The event that ends a worktree's use is its branch landing,
//!  and a branch that never moved since it was made holds no commit of its own,
//!  so a merge that brings in another branch's commits must not take its worktree
//!  (a cross-vendor audit of `574063773d`,
//!  finding F4).
//!  A person who runs `git reset --hard main` in a task worktree moves its branch onto main's commit and makes nothing,
//!  so the tip alone says nothing,
//!  and another branch's own reflog naming that commit is what a branch that moved onto it looks like
//!  (a cross-vendor review of the landed sweep,
//!  round 208).
//!  What no reflog can prove keeps the worktree:
//!  Git records no owner of a commit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const landed = branchesMergedInto(place, now); // throws the reason
//! const candidates = landedBranches(place, earlier, landed, thisMerge);
//! ```

/// Import the look for a setting that moves the ref store to a path.
/// What:
///  A function of this package.
/// Why:
///  The reflogs this module reads are not Git's under such a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { movedRefStore } from './the-ref-store-a-setting-moves-to-a-path';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_ref_store_a_setting_moves_to_a_path::moved_ref_store;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_tip_origin::{
    ThisMerge,
    TipOrigin,
    TipOriginQuery,
    remote_tracking_branches,
    tip_origin,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;

/// Which of two branches was made from the other.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;

/// Query shared with a retry after landing.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    Landing,
    branches_merged_into,
};

/// The reference a landing names,
/// for the set of branches that were already contained in a head.
pub(crate) fn reference_of(one: Landing) -> String {
    return one.reference;
}

/// What:
///  The branches this merge brought in,
///  each with the tip its branch held when the merge landed it.
/// Why:
///   Kept for the controls that read the candidate list alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const candidates = candidatesLandedByMerge(context, cwd, commonDir, before, now, landedBranch); // throws the reason
/// ```
#[cfg(test)]
pub(crate) fn candidates_landed_by_merge(
    context: &GitContext,
    cwd: &Path,
    common_dir: &Path,
    before: &str,
    now: &str,
    landed_branch: &str,
    lineage: &Lineage<'_>,
) -> Result<Vec<Landing>, String> {
    let all: Vec<LandedWithReason> = candidates_landed_by_merge_with_reasons(
        context,
        cwd,
        common_dir,
        before,
        now,
        landed_branch,
        lineage,
    )?;
    return Ok(all.into_iter().map(|one| return one.landing).collect());
}

/// What:
///  One landed candidate and,
///  when its tip's maker cannot be proven,
///  the reason its worktree must stay and name the other branch.
/// Why:
///  A branch whose tip another branch made first is passed over in silence,
///  a tie or a missing reflog time cannot tell which branch made it,
///  and a branch that made its own tip is a candidate like any other.
#[derive(Clone, Debug)]
pub(crate) struct LandedWithReason {
    /// The branch and the tip it held when the merge landed it.
    pub(crate) landing: Landing,
    /// Why its worktree stays instead of being examined for removal.
    pub(crate) kept_reason: Option<String>,
}

/// What:
///  The branches this merge brought in,
///  each with the reason it must stay when its tip's maker is unproven.
/// Why:
///  Each candidate is asked once whether it made its tip,
///  as its own first reflog move onto the tip and the witnesses that held the tip before that second say.
///  A taker is passed over in silence,
///  a maker is a candidate like any other,
///  and a tie or an unanswerable witness keeps the worktree with the reason recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const candidates = candidatesLandedByMergeWithReasons(context, cwd, commonDir, before, now, landedBranch, lineage);
/// ```
pub(crate) fn candidates_landed_by_merge_with_reasons(
    context: &GitContext,
    cwd: &Path,
    common_dir: &Path,
    before: &str,
    now: &str,
    landed_branch: &str,
    lineage: &Lineage<'_>,
) -> Result<Vec<LandedWithReason>, String> {
    let landed: Vec<Landing> = branches_merged_into(context, cwd, now)?;
    let earlier: HashSet<String> = branches_merged_into(context, cwd, before)?
        .into_iter()
        .map(reference_of)
        .collect();
    // Under a ref store at a path the reflogs under the common directory are not the ones Git writes, and they are what
    //  says which branches did work of their own: no worktree is taken. `vars_os` is `process.env` as pairs.
    let environment: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os().collect();
    if moved_ref_store(common_dir, environment.as_slice()).is_some() {
        return Ok(Vec::new());
    }
    // What: `format!` builds the full reference name from the short one.
    // Why:  the listing names branches in full.
    let receiving: String = format!("refs/heads/{landed_branch}");
    let remote_tracking: Vec<Landing> = remote_tracking_branches(context, cwd, landed_branch)?;
    let mut candidates: Vec<LandedWithReason> = Vec::new();
    for one in &landed {
        if earlier.contains(one.reference.as_str()) {
            continue;
        }
        // The branch that received the merge is not a branch the merge brought in,
        // and its tip after the merge would make two merges of the same branches differ.
        if one.reference.strip_prefix("refs/heads/") == Some(landed_branch) {
            continue;
        }
        // A branch the receiving one was made from only brought it up to date (issue 7271).
        if !lineage.landed(one.reference.as_str(), receiving.as_str()) {
            continue;
        }
        if !holds_its_own_commits(lineage, one.reference.as_str(), one.tip.as_str()) {
            continue;
        }
        let origin: TipOrigin = tip_origin(TipOriginQuery {
            context,
            cwd,
            landed: landed.as_slice(),
            remote_tracking: remote_tracking.as_slice(),
            lineage,
            reference: one.reference.as_str(),
            destination_reference: receiving.as_str(),
            destination_tip: now,
            tip: one.tip.as_str(),
            this_merge: ThisMerge {
                before,
                now,
            },
        })?;
        let kept_reason: Option<String> = match origin {
            TipOrigin::Made => None,
            TipOrigin::Taken => continue,
            TipOrigin::Keep(why) => Some(why),
        };
        candidates.push(LandedWithReason {
            landing: one.clone(),
            kept_reason,
        });
    }
    candidates.sort_by(landed_with_reason_order);
    return Ok(candidates);
}

/// What:
///  Order two landed candidates by their reference name.
/// Why:
///  `sort_by` asks a named function rather than a closure this crate cannot keep.
fn landed_with_reason_order(
    left: &LandedWithReason,
    right: &LandedWithReason,
) -> std::cmp::Ordering {
    return landed_candidate_order(&left.landing, &right.landing);
}

/// What:
///  Order two landed candidates by their reference name.
/// Why:
///  `sort_by` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function landedCandidateOrder(left: LandedCandidate, right: LandedCandidate): number {
///   return left.reference.localeCompare(right.reference);
/// }
/// ```
fn landed_candidate_order(
    left: &Landing,
    right: &Landing,
) -> std::cmp::Ordering {
    return left.reference.cmp(&right.reference);
}

/// What:
///  The commit a branch reference points at now,
///  or nothing when Git cannot answer for it.
/// Why:
///   A merge recorded the tip each candidate branch held when it landed it,
///  and a branch whose tip is another commit now has work that began after the merge,
///  which keeps its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tip = tipOfBranch(context, cwd, 'refs/heads/feature'); // string | undefined
/// ```
pub(crate) fn tip_of_branch(
    context: &GitContext,
    cwd: &Path,
    reference: &str,
) -> Option<String> {
    let arguments: Vec<OsString> = [
        OsString::from("rev-parse"),
        OsString::from("--verify"),
        OsString::from(reference),
    ]
    .to_vec();
    let output: GitOutput = run_git(context, &GitRequest::new(cwd, arguments.as_slice())).ok()?;
    if output.code != Some(0) {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return (!text.is_empty()).then_some(text);
}

/// Whether the branch holds a commit of its own,
/// which is false only when its reflog says it has not moved since it was made.
/// Why:
///   A branch made at a commit another branch holds and left there did no work of its own,
///  so nothing of it can land,
///  and a merge that brings that other branch in must not take its worktree
///  (a cross-vendor audit of `574063773d`,
///  finding F4).
///  A repository that keeps no reflog for the branch proves nothing about it,
///  so it stays a candidate as it was before this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsItsOwnCommits(lineage, 'refs/heads/task-z', 'dfc6c4e...') // false when its reflog begins at that commit
/// ```
pub(crate) fn holds_its_own_commits(
    lineage: &Lineage<'_>,
    reference: &str,
    tip: &str,
) -> bool {
    return lineage.made_at(reference) != Some(tip.to_owned());
}

/// Controls of the candidates where the ref store is moved to a path.
#[cfg(test)]
#[path = "worktree_landed_removal_landed_branches_moved_ref_store_tests.rs"]
mod moved_ref_store_tests;
