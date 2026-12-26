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
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog::MergeMove;
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;

/// Which of two branches was made from the other.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;

/// Query shared with a retry after landing.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    Landing,
    branches_merged_into,
    branches_that_contain,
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
///   The merge alone sees the heads before and after and the merge it made,
///  and the same branch can land again later with new commits,
///  so the set and the tips are read once here and carried in the sweep record.
///  A branch already contained in the head before the merge is not work this merge brought in,
///  and neither is one that never moved since it was made or whose tip another branch's reflog names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const candidates = candidatesLandedByMerge(context, cwd, commonDir, before, now, landedBranch); // throws the reason
/// ```
pub(crate) fn candidates_landed_by_merge(
    context: &GitContext,
    cwd: &Path,
    common_dir: &Path,
    before: &str,
    now: &str,
    landed_branch: &str,
    lineage: &Lineage<'_>,
) -> Result<Vec<Landing>, String> {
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
    let mut candidates: Vec<Landing> = Vec::new();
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
        if another_branch_took_the_tip(
            landed.as_slice(),
            lineage,
            one.reference.as_str(),
            one.tip.as_str(),
            ThisMerge {
                branch: landed_branch,
                before,
                now,
            },
        ) {
            continue;
        }
        candidates.push(one.clone());
    }
    candidates.sort_by(landed_candidate_order);
    return Ok(candidates);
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

/// What:
///  The merge that just ran,
///  as much of it as says which reflog line the merge itself wrote.
/// Why:
///  The witness rule reads the reflog of every landed branch,
///  and a fast-forward writes one line in the branch the merge ran in that names the landed tip.
///  Skipping that one line needs the branch,
///  the commit it held before the merge and the one it holds now,
///  so a control names them together rather than as three loose strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thisMerge = { branch: 'main', before: 'a1b2c3d...', now: 'dfc6c4e...' };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct ThisMerge<'a> {
    /// The branch the merge ran in,
    /// in Git's short spelling,
    /// or the words for a `HEAD` that names no branch.
    pub(crate) branch: &'a str,
    /// The commit that branch held before the merge.
    pub(crate) before: &'a str,
    /// The commit it holds now.
    pub(crate) now: &'a str,
}

/// Whether `reference` is the branch `short` names,
/// which a caller gives in Git's own short spelling.
/// Why:
///   A landing names a reference in full,
///  and the branch a merge ran in is named the way Git prints it,
///  so the two are compared through the one prefix Git puts in front of a branch name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesABranch('refs/heads/main', 'main') // true
/// ```
fn names_a_branch(
    reference: &str,
    short: &str,
) -> bool {
    return reference.strip_prefix("refs/heads/") == Some(short);
}

/// Whether another branch's own reflog names `tip`,
/// which is a commit the branch named by `reference` did not make.
/// Why:
///  A person who runs `git reset --hard main` in a task worktree moves its branch onto main's commit and makes nothing.
///  The tip then differs from the commit that worktree's own reflog says the branch was made at,
///  so the rule above read the move as work of the branch's own and the merge that brought main in removed the worktree
///  (a cross-vendor review of the landed sweep,
///  round 208).
///  The branch whose reflog is asked need not still sit on that commit:
///  one that committed again after the reset names the same commit in an older line,
///  and a rule that demanded the tip equal the candidate's found no witness at all,
///  which took the worktree as surely as the equal-tip state did.
///  The one line this merge wrote in the branch it ran in is no witness:
///  a fast-forward leaves that branch on the landed tip,
///  so its own move there would otherwise read as another branch's work.
///  What stays unseen is the mirror state:
///  a branch moved onto a commit this candidate made keeps the worktree too,
///  because Git records no owner of a commit,
///  and so does a landed worktree whose tip another branch's history passed through.
///  Both are worktrees this rule cannot prove it may remove,
///  and they stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// anotherBranchTookTheTip(landed, lineage, 'refs/heads/task-z', 'dfc6c4e...', { branch: 'main', before, now })
/// ```
pub(crate) fn another_branch_took_the_tip(
    landed: &[Landing],
    lineage: &Lineage<'_>,
    reference: &str,
    tip: &str,
    this_merge: ThisMerge<'_>,
) -> bool {
    for other in landed {
        if other.reference == reference {
            continue;
        }
        let merge_move: Option<MergeMove<'_>> =
            match names_a_branch(other.reference.as_str(), this_merge.branch) {
                true => Some(MergeMove {
                    from: this_merge.before,
                    to: this_merge.now,
                }),
                false => None,
            };
        if lineage.moved_onto(other.reference.as_str(), tip, merge_move) {
            return true;
        }
    }
    return false;
}

/// What:
///  The branches that have finished on the receiving branch or on main.
/// Why:
///  A branch whose work already landed on the receiving branch or on main is no working branch building on another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = finishedBranches(context, cwd, lineage, 'integration');
/// ```
pub(crate) fn finished_branches(
    context: &GitContext,
    cwd: &Path,
    lineage: &Lineage<'_>,
    receiving_branch: &str,
) -> Result<HashSet<String>, String> {
    let mut finished: HashSet<String> = HashSet::new();
    let receiving: String = format!("refs/heads/{receiving_branch}");
    finished.insert(receiving.clone());
    for one in branches_merged_into(context, cwd, receiving.as_str())? {
        finished.insert(one.reference);
    }
    if let Some(main) = lineage.main_branch() {
        finished.insert(main.to_owned());
        for one in branches_merged_into(context, cwd, main)? {
            finished.insert(one.reference);
        }
    }
    return Ok(finished);
}

/// What:
///  Another branch that still builds on `tip`,
///  or nothing.
/// Why:
///  A branch whose tip another branch contains and which is neither the receiving branch nor finished
///  is still built on:
///  its worktree stays,
///  and the reason names that other branch.
///  Once main holds `tip`,
///  every branch made from main contains it,
///  so main holding it is a landing and no such branch is still building on this one.
///  A branch that contains the landing as well,
///  which is the receiving branch with a merge commit on top of `tip`,
///  got `tip` through that landing:
///  the work went on into it,
///  and nobody built on this branch there.
///  So does a branch the receiving branch was itself made from:
///  the work goes back there,
///  also when the landing only moved the receiving branch forward and left no commit of its own.
///  Both cover a main branch no checkout holds,
///  which `lineage` cannot name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const builder = aBranchBuildsOnTip(context, cwd, lineage, reference, tip, 'integration', finished);
/// ```
pub(crate) fn a_branch_builds_on_tip(
    context: &GitContext,
    cwd: &Path,
    lineage: &Lineage<'_>,
    reference: &str,
    tip: &str,
    receiving_branch: &str,
    finished: &HashSet<String>,
) -> Result<Option<String>, String> {
    let receiving: String = format!("refs/heads/{receiving_branch}");
    let holders: Vec<Landing> = branches_that_contain(context, cwd, tip)?;
    if let Some(main) = lineage.main_branch()
        && holders.iter().any(|other| return other.reference == main)
    {
        return Ok(None);
    }
    // Take the receiving branch's own tip when the landing left it past `tip`.
    // Why: a landing that only moved the receiving branch forward has no commit of its own that could tell a branch the
    //      work went on into from one that was built on this branch, so there only the branches' origins can tell.
    let landed_at: Option<String> = holders
        .iter()
        .find(|one| return one.reference == receiving && one.tip != tip)
        .map(|one| return one.tip.clone());
    // The branches that contain the landing, read once and only when a branch would keep the worktree.
    let mut went_on_into: Option<HashSet<String>> = None;
    for other in holders {
        if other.reference == reference || other.reference == receiving {
            continue;
        }
        if finished.contains(other.reference.as_str()) {
            continue;
        }
        if other.tip != tip {
            if lineage.made_at(other.reference.as_str()).as_deref() == Some(tip) {
                continue;
            }
            if lineage.landed(receiving.as_str(), other.reference.as_str()) {
                continue;
            }
            if let Some(landing) = landed_at.as_deref() {
                if went_on_into.is_none() {
                    let mut found: HashSet<String> = HashSet::new();
                    for one in branches_that_contain(context, cwd, landing)? {
                        found.insert(one.reference);
                    }
                    went_on_into = Some(found);
                }
                if went_on_into
                    .as_ref()
                    .is_some_and(|found| return found.contains(other.reference.as_str()))
                {
                    continue;
                }
            }
            return Ok(Some(other.reference));
        }
        if lineage.moved_onto(other.reference.as_str(), tip, None) {
            return Ok(Some(other.reference));
        }
    }
    return Ok(None);
}

/// Controls of the candidates where the ref store is moved to a path.
#[cfg(test)]
#[path = "worktree_landed_removal_landed_branches_moved_ref_store_tests.rs"]
mod moved_ref_store_tests;
