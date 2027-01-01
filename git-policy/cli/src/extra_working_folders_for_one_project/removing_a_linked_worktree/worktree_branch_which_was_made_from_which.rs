//! What:
//!  Which of two branches a merge stood between was made from the other,
//!  and so whether the merge landed the merged-in branch's work
//!  or only brought the branch that moved up to date.
//! Why:
//!  A merge brings commits both ways,
//!  and Git's commits do not say which way a person meant.
//!  Only a landing ends the use of the merged-in branch's worktree.
//!  Issue 7271 was the other one:
//!  `git merge <base>` in a branch made from it removed the base's worktree.
//!  The rule,
//!  in the order it is asked:
//!  a branch that moved and was made from the merged-in one was brought up to date;
//!  a merged-in branch made from the branch that moved landed on it;
//!  anything else landed only when the branch that moved is the main checkout's.
//!  The main checkout's branch is made from no other branch,
//!  so it never lands anywhere.
//!  "Made from" follows the start points from branch to branch,
//!  so a branch made from a branch made from a base counts for that base.
//!  What cannot be told keeps the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lineage = Lineage.read(context, commonDir);
//! lineage.landed('refs/heads/topic', 'refs/heads/integration'); // true: topic was made from integration
//! lineage.landed('refs/heads/integration', 'refs/heads/topic'); // false: topic only took integration's state
//! ```

/// What:
///  `run_git` starts the real Git and waits for it.
/// Why:
///  Git says which branch the main checkout holds,
///  however it stores references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// What:
///  `GitContext` is which Git to start and with what,
///  `GitRequest` one command of it,
///  and `GitOutput` what it answered.
/// Why:
///  The one question this file asks Git uses all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext, GitRequest, GitOutput } from './git_requests';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// What:
///  `BranchReflogs` reads the start point a branch's first reflog line names,
///  and remembers what one sweep has learnt about a branch's reflog.
///  `MergeMove` is the one move a merge wrote in its own branch,
///  which the witness question skips.
/// Why:
///  The start point is the only record of what a branch was made from,
///  and a sweep asks about the same branches many times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BranchReflogs, MergeMove } from './worktree_branch_reflog';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog::BranchReflogs;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog_tip_move::{
    MergeMove,
    TipMove,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_reflog_witness::WitnessReflog;
/// What:
///  `HashSet` is a set with constant-time membership,
///  the sibling of the ordered `BTreeSet`.
/// Why:
///  A walk over start points must end even where names were reused into a ring.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>()
/// ```
use std::collections::HashSet;
/// What:
///  `OsString` is a program argument,
///  which need not be UTF-8.
/// Why:
///  Git's arguments are passed as that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an argument is a string.
/// ```
use std::ffi::OsString;
/// What:
///  `Path` is a borrowed filesystem path,
///  the sibling of the owned `PathBuf`.
/// Why:
///  This file only reads below a folder its caller owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
///  What one reading of a repository needs to judge any pair of its branches.
///  `<'a>` says the record borrows the folder's path and lives no longer than it.
///  `Option<String>` is the full reference name,
///  or nothing.
/// Why:
///  A sweep judges many branches and asks Git for the main checkout's branch once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Lineage = { commonDir: string; mainBranch: string | undefined };
/// ```
pub(crate) struct Lineage<'a> {
    /// What this sweep has learnt about the branches it has read,
    /// so a reflog is read again only when its size or modification time changed.
    reflogs: BranchReflogs<'a>,
    /// The branch the main checkout holds,
    /// unless its own reflog says it was made from something else.
    main_branch: Option<String>,
}

impl<'a> Lineage<'a> {
    /// What:
    ///  Read which branch is the repository's main one.
    /// Why:
    ///  It is the branch `HEAD` of the common Git directory names,
    ///  which is the main checkout's,
    ///  or a bare repository's default.
    ///  A main checkout can be parked on a task's branch,
    ///  whose reflog then names what it was made from,
    ///  and such a branch is not the main one:
    ///  merging its base into it would otherwise remove the base's worktree.
    ///  A detached `HEAD` names none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(context: GitContext, commonDir: string): Lineage
    /// ```
    pub(crate) fn read(
        context: &GitContext,
        common_dir: &'a Path,
    ) -> Lineage<'a> {
        // What: `BranchReflogs::new` makes the reader every question of this judgment shares.
        // Why:  the first question already read the main branch's reflog.
        let reflogs: BranchReflogs<'a> = BranchReflogs::new(common_dir);
        let main_branch: Option<String> = main_checkout_branch(context, common_dir, &reflogs);
        // What: `Lineage { .. }` builds the record; a field named like a variable takes its value.
        // Why:  the caller judges its pairs with it.
        return Lineage {
            reflogs,
            main_branch,
        };
    }

    /// What:
    ///  The full name of the main checkout's branch,
    ///  when it has one of its own.
    ///  `Option<&str>` is borrowed text or nothing.
    /// Why:
    ///  A sweep asks what that branch holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mainBranch(): string | undefined
    /// ```
    pub(crate) fn main_branch(&self) -> Option<&str> {
        // What: `as_deref` views the owned name, if there is one, as borrowed text.
        // Why:  the record keeps it.
        return self.main_branch.as_deref();
    }

    /// What:
    ///  Whether `reference` is the branch the main checkout holds.
    /// Why:
    ///  A fast-forward onto the main branch is a landing even when the receiver's tip is the merged tip.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lineage.isMainBranch('refs/heads/main')
    /// ```
    pub(crate) fn is_main_branch(
        &self,
        reference: &str,
    ) -> bool {
        return self.main_branch.as_deref() == Some(reference);
    }

    /// What:
    ///  Whether a merge that brought `merged` into `receiving` landed `merged`'s work.
    ///  Both are full reference names.
    /// Why:
    ///  Only then may `merged`'s worktree go.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// landed(merged: string, receiving: string): boolean
    /// ```
    pub(crate) fn landed(
        &self,
        merged: &str,
        receiving: &str,
    ) -> bool {
        // Start points that name each other, from a branch name used again, prove no direction.
        if made_from(&self.reflogs, receiving, merged) {
            return false;
        }
        // The main branch never lands anywhere by these two:
        // its reflog names no local branch it was made from, and a branch is not merged into itself.
        // What: `as_deref` views the owned name, if there is one, as borrowed text.
        // Why:  compare it with the other name without copying.
        return made_from(&self.reflogs, merged, receiving) || self.is_main_branch(receiving);
    }

    /// What:
    ///  The commit the branch named by `reference` was made at,
    ///  read from this judgment's remembered reflogs.
    /// Why:
    ///  The sweep asks whether a candidate's tip is that commit,
    ///  and the same branch's oldest line may already be read for the start-point walk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lineage.madeAt('refs/heads/feature')
    /// ```
    pub(crate) fn made_at(
        &self,
        reference: &str,
    ) -> Option<String> {
        return self.reflogs.made_at(reference);
    }

    /// What:
    ///  Whether the reflog of `reference` records a move onto `commit`,
    ///  read from this judgment's remembered reflogs.
    /// Why:
    ///  The witness question asks about every landed branch beside each candidate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lineage.movedOnto('refs/heads/main', commit, mergeMove)
    /// ```
    pub(crate) fn moved_onto(
        &self,
        reference: &str,
        commit: &str,
        merge_move: Option<MergeMove<'_>>,
    ) -> bool {
        return self.reflogs.moved_onto(reference, commit, merge_move);
    }

    /// What:
    ///  When the reflog of `reference` first records a move onto `commit`.
    /// Why:
    ///  The maker of a tip is the branch whose own reflog moved onto it first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lineage.movedOntoWhen('refs/heads/main', commit, mergeMove)
    /// ```
    pub(crate) fn moved_onto_when(
        &self,
        reference: &str,
        commit: &str,
        merge_move: Option<MergeMove<'_>>,
    ) -> TipMove {
        return self.reflogs.moved_onto_when(reference, commit, merge_move);
    }

    /// Whether the witness has a readable reflog.
    pub(crate) fn has_reflog(
        &self,
        reference: &str,
    ) -> bool {
        return self.reflogs.has_reflog(reference);
    }

    /// What:
    ///  What one witness reflog says about whether it held a tip before a branch moved onto it.
    /// Why:
    ///  The maker question reads witness reflogs through the same remembered reader as every other question.
    pub(crate) fn witness_before(
        &self,
        reference: &str,
        second: i64,
        skip_push: bool,
        landing_move: Option<MergeMove<'_>>,
    ) -> WitnessReflog {
        return self
            .reflogs
            .witness_before(reference, second, skip_push, landing_move);
    }
}

/// What:
///  The full name of the branch `HEAD` of `common_dir` names,
///  unless that branch is a task's,
///  or nothing.
/// Why:
///  Git answers it for loose files and for a reftable store alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mainCheckoutBranch(context, commonDir) // 'refs/heads/main' | undefined
/// ```
fn main_checkout_branch(
    context: &GitContext,
    common_dir: &Path,
    reflogs: &BranchReflogs<'_>,
) -> Option<String> {
    // What: `map(OsString::from)` turns each text into an argument, and `to_vec` makes a growable list.
    // Why:  `--git-dir` names the common directory, whose `HEAD` is the main checkout's.
    let mut arguments: Vec<OsString> = [OsString::from("--git-dir")].to_vec();
    arguments.push(common_dir.as_os_str().to_owned());
    arguments.extend(["symbolic-ref", "--quiet", "HEAD"].map(OsString::from));
    let output: GitOutput =
        run_git(context, &GitRequest::new(common_dir, arguments.as_slice())).ok()?;
    if output.code != Some(0) {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    // What: `then_some` gives `Some(text)` when the test is true and nothing otherwise.
    // Why:  an empty answer names no branch, and a task's branch parked in the main checkout is not the main one.
    return (!text.is_empty() && is_nobodys_task_branch(reflogs, text.as_str())).then_some(text);
}

/// What:
///  Whether `reference`'s reflog does not say it was made from another branch or commit.
/// Why:
///  A repository's main branch is begun by its first commit or a clone,
///  or made from the remote's copy of itself,
///  as `git switch -c main origin/main` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isNobodysTaskBranch(commonDir, 'refs/heads/main') // true when made from 'origin/main' or nothing
/// ```
fn is_nobodys_task_branch(
    reflogs: &BranchReflogs<'_>,
    reference: &str,
) -> bool {
    // What: `let Some(x) = .. else { .. }` takes the value out, or leaves the function.
    // Why:  no line naming a start point means nothing says it is a task's branch.
    let Some(word) = reflogs.created_from(reference) else {
        return true;
    };
    // What: `trim_start_matches` drops a leading run of this text; `split_once` cuts at the first `/`.
    // Why:  `origin/main` and `refs/remotes/origin/main` are `main`'s copy at a remote.
    let at_a_remote: Option<(&str, &str)> =
        word.trim_start_matches("refs/remotes/").split_once('/');
    return match at_a_remote {
        Some((_remote, name)) => reference.strip_prefix("refs/heads/") == Some(name),
        None => false,
    };
}

/// The full name a start point word means when it is a local branch's.
/// Why:
///  Git records the word the person typed.
///  A word that names no local branch gives a name with no reflog,
/// which ends a walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchNamed('heads/x') // 'refs/heads/x'
/// ```
fn branch_named(word: &str) -> String {
    if word.starts_with("refs/") {
        return word.to_owned();
    }
    let short: &str = word.strip_prefix("heads/").unwrap_or(word);
    return format!("refs/heads/{short}");
}

/// What:
///  Whether `branch` was made from `base`,
///  directly or through branches made from it.
/// Why:
///  It is the direction of a merge between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// madeFrom(commonDir, 'refs/heads/c', 'refs/heads/a') // true when c was made from b and b from a
/// ```
fn made_from(
    reflogs: &BranchReflogs<'_>,
    branch: &str,
    base: &str,
) -> bool {
    let mut seen: HashSet<String> = HashSet::new();
    let mut current: String = branch.to_owned();
    // What: `while let` repeats as long as the call finds a start point; `insert` answers false for one already seen.
    // Why:  walk towards the base, and stop in a ring.
    while seen.insert(current.clone()) {
        let Some(word) = reflogs.created_from(current.as_str()) else {
            return false;
        };
        current = branch_named(word.as_str());
        if current == base {
            return true;
        }
    }
    return false;
}

/// The controls of this judgment stay out of the release executable.
#[cfg(test)]
#[path = "worktree_branch_which_was_made_from_which_tests.rs"]
mod tests;
