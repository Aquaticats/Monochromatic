//! What:
//!  What a removal says and records when it keeps a worktree:
//!  the reason,
//!  the commits a reference lock held,
//!  and the notice the next command of the repository shows.
//! Why:
//!  A worktree this program kept is the person's until they say otherwise,
//!  and the command that would have said so is over:
//!  the record is the only thing left that speaks,
//!  and the notice is what reaches the person on their next command.
//!  The verdict is a failure,
//!  because a `done` record means the worktree is gone,
//!  which this one is not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheWorktree(item, target, registration, why, keptCommits): Verdict
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::record_kept_worktree;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration;
use std::path::Path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// The branch a notice names when nothing it reads says which branch the worktree has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_BRANCH = 'a head with no branch';
/// ```
const NO_BRANCH: &str = "a head with no branch";

/// What:
///  Keep the worktree,
///  say why in the repository's kept-worktree notices,
///  and answer the failing verdict that keeps the record from being read as a removal that happened.
/// Why:
///  A worktree this program kept is the person's until they say otherwise,
///  and the command that would have said so is over:
///  the record is the only thing left that speaks,
///  and the notice is what reaches the person on their next command.
///  The verdict is a failure because a `done` record means the worktree is gone,
///  which this one is not.
///
/// `registration` is the administrative directory whose `HEAD` names the branch,
///  and nothing when the removal could not read one,
///  which is the reading that keeps the worktree in the first place:
///  the notice then names no branch instead of guessing at one
///  (issue 6355).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keepTheWorktree(item, target, registration ?? undefined, why): Verdict
/// ```
pub(crate) fn keep_the_worktree(
    item: &WorkItem,
    target: &Path,
    registration: Option<&Path>,
    why: &str,
    kept_commits: &[String],
) -> Verdict {
    // What:     `match registration { Some(admin) => ..., None => ... }` reads the branch from the registration's `HEAD`
    //           when there is a registration to read, and answers the notice's own words for a branch nobody can name.
    // Why:      A person who reads why their worktree stayed is told which branch it held wherever a record still says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branch = registration === undefined ? NO_BRANCH : branchOfRegistration(registration) ?? NO_BRANCH;
    // ```
    let branch: String = match registration {
        Some(admin) => {
            match branch_of_registration(admin) {
                Some(branch) => branch,
                None => String::from(NO_BRANCH),
            }
        }
        None => String::from(NO_BRANCH),
    };
    // A commit a reference lock held reached a reference of this repository before anything was read here, and a person
    //  who reads why their worktree stayed should read that too.
    let extra: Vec<String> =
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_removed_notices::take_removal_extra(
            item.git_dir.as_path(),
            item.id().as_str(),
        );
    let all_commits: Vec<String> = kept_commits.iter().cloned().chain(extra).collect();
    let said: String = match all_commits.is_empty() {
        true => why.to_owned(),
        false => format!("{}. {why}", all_commits.join(". ")),
    };
    if let Err(reason) = record_kept_worktree(
        item.git_dir.as_path(),
        target,
        branch.as_str(),
        said.as_str(),
    ) {
        warn(format!(
            "the worktree {} was left in place and the notice about it could not be written: {reason}",
            target.display()
        ).as_str());
    }
    return Verdict::Failed(format!(
        "the worktree was left in place, and the next command of this repository names it: {said}"
    ));
}
