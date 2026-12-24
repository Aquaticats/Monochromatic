//! What:
//!  Which branch one candidate's work landed on,
//!  when that is not the branch of the merge that is looking.
//! Why:
//!  The ignored files of a landed worktree are compared with the checkout of the branch it landed on,
//!  so a later merge in some other worktree must not become that branch (issue 7273).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const main = mainBranchAndWhatItHolds(context, commonDir); const earlier = anEarlierLandingStands(...);
//! ```

/// What:
///  `GitContext` is how to start real Git.
/// Why:
///  Both questions below ask Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext } from './request_and_reply_types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// What:
///  `RegisteredWorktree` is one linked worktree as its registration records it.
/// Why:
///  A remembered landing names the worktree and the registration it was made for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RegisteredWorktree } from './worktree_landed_registrations';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::RegisteredWorktree;
/// What:
///  `Landing` is a branch and its tip,
///  `branches_merged_into` lists the branches a commit contains,
///  `landing_still_stands` asks whether a remembered one is still contained,
///  and `RememberedKept` is what an earlier sweep wrote about a worktree it kept.
/// Why:
///  They are the two things the answer is read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { branchesMergedInto, landingStillStands, type Landing, type RememberedKept } from './worktree_branch_tips';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    Landing,
    RememberedKept,
    branches_merged_into,
    landing_still_stands,
};
/// What:
///  `Lineage` answers which of two branches was made from the other and which the main checkout has.
/// Why:
///  A branch contains another's tip also when it only took newer state from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lineage } from './worktree_branch_which_was_made_from_which';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The common Git directory is lent in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
///  The main checkout's branch and every branch whose work stands on it.
///  `Default` makes the empty value,
///  for a repository whose main checkout has no branch of its own.
/// Why:
///  Asked once for a sweep and read for every candidate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MainHolds = { name?: string; landed: Landing[] };
/// ```
#[derive(Default)]
pub(super) struct MainHolds {
    /// The short name of the main checkout's branch.
    name: Option<String>,
    /// The branches made before it took their work,
    /// with their tips.
    landed: Vec<Landing>,
}

impl MainHolds {
    /// What:
    ///     `&'a self` lends this record;
    ///     the answer borrows its name for as long.
    /// Why:
    ///     A candidate whose tip stands on the main branch landed there,
    ///     whichever merge is looking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// destinationOf(branch: string, tip: string): string | undefined
    /// ```
    pub(super) fn destination_of<'a>(
        &'a self,
        branch: &str,
        tip: &str,
    ) -> Option<&'a str> {
        // What: `for one in &self.landed` reads each entry without taking it.
        // Why:  both the name and the tip must agree.
        for one in &self.landed {
            if one.reference == branch && one.tip == tip {
                // What: `as_deref` views an optional owned text as an optional borrowed one.
                // Why:  the name stays in the record.
                return self.name.as_deref();
            }
        }
        // What: `None` is the absent answer.
        // Why:  the main branch does not hold this work.
        return None;
    }
}

/// What:
///  Read what the main checkout's branch holds.
///  `Result<MainHolds, String>` is the answer or the words of a failure.
/// Why:
///  A failed reading stops the sweep,
///  because without it the merge's own branch would be taken for the landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainHolds(context, commonDir, lineage): MainHolds // throws
/// ```
pub(super) fn main_holds(
    context: &GitContext,
    common_dir: &Path,
    lineage: &Lineage<'_>,
) -> Result<MainHolds, String> {
    // What: `let Some(..) = .. else` takes the present value or leaves at once.
    // Why:  a main checkout on a task branch, or on none, is nobody's destination.
    let Some(reference) = lineage.main_branch() else {
        return Ok(MainHolds::default());
    };
    // What: `?` returns the failure to the caller at once.
    // Why:  see the block above.
    let contained: Vec<Landing> = branches_merged_into(context, common_dir, reference)?;
    let mut landed: Vec<Landing> = Vec::new();
    // What: `for one in contained` takes each entry out of the list.
    // Why:  the main branch itself and a branch it was made from are no work that landed on it.
    for one in contained {
        if one.reference != reference && lineage.landed(one.reference.as_str(), reference) {
            landed.push(one);
        }
    }
    // What: `strip_prefix` cuts the leading words and `map` copies what is left into owned text.
    // Why:  destinations are recorded by their short names.
    let name: Option<String> = reference.strip_prefix("refs/heads/").map(str::to_owned);
    return Ok(MainHolds {
        name,
        landed,
    });
}

/// What:
///  Whether an earlier sweep remembers this very worktree,
///  branch and tip with a landing that still stands.
///  `&[RememberedKept]` is a borrowed view of the list.
/// Why:
///  That record names the branch the work landed on,
///  so the retry examines the worktree and the looking merge does not replace the branch with its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anEarlierLandingStands(context, commonDir, lineage, earlier, one, identity, branch, tip): boolean
/// ```
pub(super) fn an_earlier_landing_stands(
    context: &GitContext,
    common_dir: &Path,
    lineage: &Lineage<'_>,
    earlier: &[RememberedKept],
    one: &RegisteredWorktree,
    identity: &str,
    branch: &str,
    tip: &str,
) -> bool {
    for kept in earlier {
        if kept.worktree != one.worktree
            || kept.registration != one.admin
            || kept.identity != identity
            || kept.branch != branch
            || kept.tip != tip
        {
            continue;
        }
        // What: `format!` builds the full reference name; `matches!` is true only for that shape.
        // Why:  only an answer of "no longer contained" drops the record; a failed reading keeps it for the retry.
        let destination: String = format!("refs/heads/{}", kept.destination);
        return lineage.landed(branch, destination.as_str())
            && !matches!(landing_still_stands(context, common_dir, kept), Ok(false));
    }
    return false;
}
