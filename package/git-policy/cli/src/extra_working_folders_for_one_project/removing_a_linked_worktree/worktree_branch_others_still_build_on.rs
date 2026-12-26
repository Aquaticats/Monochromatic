//! What:
//!  Whether another branch still builds on a branch whose work landed,
//!  and which branches are finished and so build on nothing.
//! Why:
//!  A landed branch's worktree goes,
//!  unless somebody still works on a branch that was built on its tip.
//!  The sweep after a merge and the later look at a kept worktree ask the same question,
//!  so the answer stands below both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = finishedBranches(context, cwd, lineage, 'integration');
//! const builder = aBranchBuildsOnTip(context, cwd, lineage, reference, tip, 'integration', finished);
//! ```

/// Which of two branches was made from the other.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;

/// The branches a commit contains,
/// and the branches that contain a commit,
/// each with its tip.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    Landing,
    branches_merged_into,
    branches_that_contain,
};

/// What every Git question is asked with.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// The names of finished branches,
/// asked once per branch that contains the tip.
use std::collections::HashSet;

/// The folder Git is asked in.
use std::path::Path;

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
/// const builder = aBranchBuildsOnTip(context, cwd, lineage, reference, tip, 'integration', finished, landed);
/// ```
pub(crate) fn a_branch_builds_on_tip(
    context: &GitContext,
    cwd: &Path,
    lineage: &Lineage<'_>,
    reference: &str,
    tip: &str,
    receiving_branch: &str,
    finished: &HashSet<String>,
    landed_commit: Option<&str>,
) -> Result<Option<String>, String> {
    let receiving: String = format!("refs/heads/{receiving_branch}");
    let holders: Vec<Landing> = branches_that_contain(context, cwd, tip)?;
    if let Some(main) = lineage.main_branch()
        && holders.iter().any(|other| return other.reference == main)
    {
        return Ok(None);
    }
    // Take the commit the destination held when the work landed, when the record names one past `tip`.
    // Why: a later merge moves the receiving branch past that commit, and a branch made from it before that merge still
    //      contains the landing commit and is not built on this branch. Without a recorded commit, an earlier release's
    //      record or a fast-forward landing falls back to the receiving branch's own tip, which only a merge past `tip`
    //      can supply.
    let landed_at: Option<String> = match landed_commit {
        Some(landed) if landed != tip => Some(landed.to_owned()),
        Some(_) => None,
        None => holders
            .iter()
            .find(|one| return one.reference == receiving && one.tip != tip)
            .map(|one| return one.tip.clone()),
    };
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
