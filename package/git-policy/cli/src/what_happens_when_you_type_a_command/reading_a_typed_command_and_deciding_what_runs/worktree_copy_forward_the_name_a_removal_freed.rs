//! What:
//!  What a served invocation answered,
//!  who answered for the folder at the name a removal freed,
//!  and the line a folder that a removal did not leave makes the command answer with.
//! Why:
//!  A removal that reports success promises a folder that is gone,
//!  and a program of this wrapper may write the folder back after the pass that took it,
//!  so Git's own walk leaves one fact to look at:
//!  what stands at the name now
//!  (`worktree_removal_the_folder_a_removal_left.rs`).
//!  A removal this program performed takes that same look itself,
//!  reports what it left,
//!  and answers `RemovedAround` for a worktree that holds a volume someone else put inside it,
//!  where the folder at the name is the design's answer and not a writer nobody accounts for.
//!  The two facts are different and the removal knows which of them it made,
//!  so the answer travels with it instead of being guessed again from the disk,
//!  which is what made a removal of such a worktree fail after it had done what it was asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const served = { run, theRemovalAnsweredForTheName };
//! const report = theFolderAServedRemovalLeft(facts, served); // undefined when the name is free, or nothing is owed
//! ```

// What:     `use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{CopyFacts, RemovePlan};` imports the facts one
//           forwarded invocation is served from and the removal plan they may carry.
// Why:      The name a removal frees is read from that plan, and the records of a writer are read
//           through the repository the facts name.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CopyFacts, RemovePlan } from './worktree_command_facts';
// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    CopyFacts,
    RemovePlan,
};
// What:     `use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;` imports the endings one
//           forwarded run reports, and the status a removal this program performed answers with.
// Why:      The ending says whether a removal happened at all, which is the first of the two facts
//           the line below rests on.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type ForwardedRun } from './a_finished_command';
// ```
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
// What:     `use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::REMOVED_EXIT_CODE;`
//           imports the status a bound slot's removal answers with once the slot is gone.
// Why:      That status is how such a removal reports a worktree gone without `Ran`, so the answer's
//           own ending is read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REMOVED_EXIT_CODE } from './worktree_clone_removal_proof_and_plan/removal_command_path';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::REMOVED_EXIT_CODE;
// What:     `use std::path::Path;` imports a borrowed filesystem path.
// Why:      The folder a removal left is named through the plan, which borrows its path.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// What:
///  What a served invocation answered,
///  and whether a removal this program performed already answered for the freed name.
/// Why:
///  A removal that ended well promises a folder that is gone,
///  so the run that served it looks at that name once more,
///  because a program of this wrapper may write the folder back;
///  a removal this program performed takes that same look itself and reports what it left,
///  so the ending and who answered for the name travel together,
///  and nothing reads the disk to guess which of the two happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServedAnswer = { run: ForwardedRun; theRemovalAnsweredForTheName: boolean };
/// ```
#[cfg(unix)]
pub(crate) struct ServedAnswer {
    /// What the invocation answered,
    /// which the caller reports,
    /// stops the removed worktree's units by,
    /// and judges.
    pub(crate) run: ForwardedRun,
    /// Whether a removal this program performed looked at the name it freed,
    /// so no later look at that name is owed.
    the_removal_answered_for_the_name: bool,
}

#[cfg(unix)]
impl ServedAnswer {
    /// What:
    ///  The answer of a run whose removal,
    ///  when the command is one,
    ///  is Git's own walk,
    ///  which leaves the name it freed for the look that follows.
    /// Why:
    ///  Git's walk deletes the files and knows nothing of what a program of this wrapper writes
    ///  after it,
    ///  so this answer owes the look that proves the name free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const served = withTheNameOpen(run); // the look is still owed
    /// ```
    pub(crate) fn with_the_name_open(run: ForwardedRun) -> ServedAnswer {
        // What:     the answer, marked as one nobody has looked at the freed name for.
        // Why:      the caller then makes the look and judges whatever stands there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { run, theRemovalAnsweredForTheName: false };
        // ```
        return ServedAnswer {
            run,
            the_removal_answered_for_the_name: false,
        };
    }

    /// What:
    ///  The answer of a removal this program performed,
    ///  which looked at the name before it answered and said what it left,
    ///  a volume someone else put inside the worktree included.
    /// Why:
    ///  That look is the one the caller would otherwise make,
    ///  so a folder standing at the name is what this answer already said,
    ///  and reading it again would name the removal itself as a writer it cannot account for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const served = withTheNameAnswered(run); // the look already happened
    /// ```
    pub(crate) fn with_the_name_answered(run: ForwardedRun) -> ServedAnswer {
        // What:     the answer, marked as one that already covers the name it freed.
        // Why:      the caller reports it without a second look, which is what its own report said.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { run, theRemovalAnsweredForTheName: true };
        // ```
        return ServedAnswer {
            run,
            the_removal_answered_for_the_name: true,
        };
    }

    /// What:
    ///  Whether the removal a served run answered took the worktree,
    ///  so the steps after a removal belong to it.
    /// Why:
    ///   Two of a run's steps act on what a removed worktree leaves,
    ///   the units it ran and the pool it filled,
    ///   and they run only when the removal ended well:
    ///   a removal Git refused leaves the worktree and its units alone.
    ///   A removal Git runs answers `Ran(0)`,
    ///   and a bound slot's removal answers in Git's place with the status it ends in
    ///   (`BoundSlotRemovalAnswer`),
    ///   whose `0` is `REMOVED_EXIT_CODE`:
    ///   a finished removal of a bound slot therefore ended well without `Ran`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ended = run.kind === 'ran' ? run.code === 0 : run.kind === 'failed' && run.code === REMOVED;
    /// ```
    pub(crate) fn the_removal_ended_well(&self) -> bool {
        // What:     the two endings that report a worktree gone, read from the answer this run gave.
        // Why:      a run a signal ended, and one that failed, took no worktree at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.run.kind === 'ran' ? this.run.code === 0 : this.run.kind === 'failed' && this.run.code === REMOVED_EXIT_CODE;
        // ```
        return match &self.run {
            ForwardedRun::Ran(code) => *code == 0,
            ForwardedRun::Failed {
                code,
                ..
            } => *code == REMOVED_EXIT_CODE,
            ForwardedRun::Killed(_) => false,
        };
    }
}

/// What:
///  The folder a removal left at the name the person asked to be free,
///  after what stands there has been taken,
///  or nothing when the name is free.
/// Why:
///  A program of this wrapper may be writing into a worktree after its add returned,
///  which beats Git's own walk;
///  this is the one place the run answers for that,
///  and the records it reads are the repository's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = leftAfterAFinishedRemoval(facts, plan); // undefined when the folder is gone
/// ```
#[cfg(unix)]
fn left_after_a_finished_removal(
    facts: &CopyFacts,
    plan: &RemovePlan,
) -> Option<String> {
    let common_dir: &Path = facts.common_dir.as_deref()?;
    let records = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::TheRecordsPresent {
        common_dir,
    };
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left(
        plan.target.as_path(),
        &records,
    );
}

/// What:
///  The line a served run fails its command with when a folder stands at the freed name,
///  or nothing when the name is free or when no look at it is owed.
/// Why:
///  Only a removal that did not answer for that name leaves it to be judged here,
///  which is Git's own walk and the status a bound slot's removal answered;
///  a removal this program performed looked at the name itself and reported what it left,
///  so a folder standing there is what its own report said and never a writer nothing accounts
///  for.
///  The two facts are told apart by the answer and not by the disk,
///  because the disk shows one folder and cannot say who put it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theFolderAServedRemovalLeft(facts, served); // undefined when nothing is owed or the name is free
/// ```
#[cfg(unix)]
pub(crate) fn the_folder_a_served_removal_left(
    facts: &CopyFacts,
    served: &ServedAnswer,
) -> Option<String> {
    if served.the_removal_answered_for_the_name {
        return None;
    }
    if !served.the_removal_ended_well() {
        return None;
    }
    let plan: &RemovePlan = facts.remove_plan.as_ref()?;
    return left_after_a_finished_removal(facts, plan);
}

/// Controls of the name a served removal freed stay out of the release executable.
#[cfg(all(test, unix))]
#[path = "worktree_copy_forward_the_name_a_removal_freed_tests.rs"]
mod tests;
