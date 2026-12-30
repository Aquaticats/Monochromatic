//! What:
//!  Whether a worktree is clean enough to be copied from,
//! or removed without asking Git:
//! no operation in progress,
//! an index equal to the tree of `HEAD`,
//! every tracked file unchanged by its recorded size,
//! times and inode,
//! and no untracked file that Git does not ignore.
//! Why:
//!  A snapshot or a clone carries the bytes of the source's files,
//! so any change the source has not committed would reach the new worktree,
//! and a removal by the subvolume ioctl cannot be undone.
//! The tracked-file checks read the index in process (no Git process) with the same comparison Git's fast path makes,
//! and refuse every shape they cannot prove:
//! a split or sparse index,
//! a skip-worktree or assume-valid entry,
//! a submodule,
//! an entry as new as the index file (Git re-hashes those,
//! so their stat fields prove nothing).
//! The one question the index cannot answer,
//! whether an untracked file is ignored,
//! goes to one `git ls-files` run.
//! Every refusal returns its reason in words for the log.
//!
//! The reading every check judges,
//! and the tracked-file proof itself,
//! are the sibling files `worktree_clean_state.rs` and `worktree_clean_tracked_proof.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const clean = await checkClean({ root, gitDir, commonDir }); // { headCommit, headTree } or throws a reason
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::{
    State,
    read_state,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tracked_proof::{
    a_refused_job_is_a_refusal,
    check_tracked,
    check_tracked_files,
    check_tracked_files_in_a_job,
    entry_a_reset_cannot_undo,
    the_clean_verdict,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_untracked_scan::{
    scan_for_untracked_file,
    scan_for_untracked_file_awaiting,
};
use std::path::Path;

// What:
//  How many times this thread asked `dirty_source` to read the source's state afresh.
// Why:
//  A control of the preflight reads this count rather than a duration,
//  so it shows that an untracked-only source reuses the tracked proof instead of reading the state again.
//
// In TS you'd write (pseudocode):
// ```ts
// let dirtySourceCalls = 0;
// ```
#[cfg(test)]
thread_local! {
    /// The calls this thread made.
    pub(crate) static DIRTY_SOURCE_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
///  What the tracked proof and the untracked scan answered.
/// Why:
///  The ZFS preflight reads an untracked-only refusal with the clean source the tracked proof returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CleanParts = [CleanSource | CleanRefusal, string | undefined | CleanRefusal];
/// ```
pub(crate) type CleanParts = (
    Result<CleanSource, CleanRefusal>,
    Result<Option<String>, CleanRefusal>,
);

/// What:
///  The tracked proof's answer and the untracked scan's answer in the checks' old order.
/// Why:
///  A tracked refusal hides the untracked answer,
///  and an untracked refusal alone keeps the clean source the tracked proof returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanSourceOrRefusal(parts: CleanParts): CleanSource | [CleanRefusal, CleanSource | undefined]
/// ```
pub(crate) fn clean_source_or_refusal(
    (tracked, untracked): CleanParts
) -> Result<CleanSource, (CleanRefusal, Option<Box<CleanSource>>)> {
    let clean: CleanSource = match tracked {
        Ok(found) => found,
        Err(refusal) => return Err((refusal, None)),
    };
    return match untracked {
        Ok(None) => Ok(clean),
        Ok(Some(name)) => Err((
            CleanRefusal::new(
                CleanRefusalKind::Untracked,
                format!("{name} is untracked and not ignored"),
            ),
            Some(Box::new(clean)),
        )),
        Err(refusal) => Err((refusal, Some(Box::new(clean)))),
    };
}

/// What:
///  The clean source and refusal a source check hands the ladder or the ZFS preflight.
/// Why:
///  A source only the untracked scan refused keeps the clean source the tracked proof proved,
///  and asks `dirty_source` only when the tracked proof refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveCleanParts(parts: CleanParts, dirtyAllowed: boolean, gitDir: string, commonDir: string): [CleanSource, CleanRefusal | undefined, boolean]
/// ```
pub(crate) fn resolve_clean_parts(
    parts: CleanParts,
    dirty_allowed: bool,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<(CleanSource, Option<CleanRefusal>, bool), CleanRefusal> {
    return match clean_source_or_refusal(parts) {
        Ok(clean) => Ok((clean, None, false)),
        Err((refusal, Some(clean))) if dirty_allowed && refusal.kind.restorable() => {
            Ok((*clean, Some(refusal), true))
        }
        Err((refusal, _)) if dirty_allowed && refusal.kind.restorable() => {
            let found = dirty_source(git_dir, common_dir, refusal)?;
            Ok((found.source, Some(found.why), false))
        }
        Err((refusal, _)) => Err(refusal),
    };
}

/// What:
///  The two parts of `check_clean_awaiting` before they are read in their old order.
/// Why:
///  The untracked scan and the tracked proof run side by side,
///  and the preflight needs the clean source the tracked proof returned beside an untracked refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkCleanPartsAwaiting(args): Promise<CleanParts>
/// ```
pub(crate) async fn check_clean_parts_awaiting(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> CleanParts {
    let (untracked, tracked): (
        Result<Option<String>, CleanRefusal>,
        Result<Result<CleanSource, CleanRefusal>, BlockingJobError>,
    ) = tokio::join!(
        scan_for_untracked_file_awaiting((context, root)),
        run_a_job_or_in_turn(
            (
                root.to_path_buf(),
                git_dir.to_path_buf(),
                common_dir.to_path_buf()
            ),
            check_tracked_files_in_a_job
        ),
    );
    let proof: Result<CleanSource, CleanRefusal> = match tracked {
        Ok(verdict) => verdict,
        Err(refused) => Err(a_refused_job_is_a_refusal(refused)),
    };
    return (proof, untracked);
}

/// What:
///  The same two parts one after another on this thread.
/// Why:
///  A caller outside the runtime asks them in turn,
///  so its verdict is the one the runtime gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCleanPartsInTurn(args): CleanParts
/// ```
pub(crate) fn check_clean_parts_in_turn(
    (context, root, git_dir, common_dir): (&GitContext, &Path, &Path, &Path)
) -> CleanParts {
    return (
        check_tracked_files((root, git_dir, common_dir)),
        scan_for_untracked_file((context, root)),
    );
}

/// What:
///  The checks of `check_clean` that read no untracked file:
/// no operation in progress,
/// an index equal to the tree of `HEAD`,
///  and every tracked file with the size,
/// times and inode its index entry recorded.
/// Why:
///   A caller that copies the whole worktree,
/// untracked files included (the conversion of a worktree into a subvolume),
///  needs a quiet and unmodified tracked state but has no reason to refuse for an untracked file,
/// and needs no Git process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCleanTracked(root: string, gitDir: string, commonDir: string): CleanSource; // throws the reason
/// ```
pub fn check_clean_tracked(
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<CleanSource, String> {
    return match check_tracked(root, git_dir, common_dir, None, false) {
        Ok(source) => Ok(source),
        Err(refusal) => Err(refusal.reason),
    };
}

/// What:
///  The cleanliness proof that settles every entry its stat data cannot vouch for by reading the file,
///  and scans for an untracked file as `check_clean` does.
/// Why:
///   A worktree added a moment ago holds files whose whole-second times are the index's,
/// and by Git's own racy rule that proves nothing either way;
/// Git settles such an entry by comparing the file with the commit,
/// and so does this proof,
/// which is the one the conversion path already trusts.
/// The untracked scan is the same one `check_clean` makes,
/// so a tree this proves clean is exactly a tree that check would prove clean could it settle the stat data,
/// and the volumes a removal goes around sit in untracked directories the scan does not read inside.
/// The facts about the Git this context forwards to are `for_context`'s,
///  and so is the place the wrapper records what it learned there:
/// the same answer the index reset of a landing reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkCleanByContent({ context, root, gitDir, commonDir }): Promise<CleanSource>;
/// ```
pub fn check_clean_by_content(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<CleanSource, CleanRefusal> {
    let environment: ConversionEnvironment =
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context(context);
    return the_clean_verdict((
        check_tracked(root, git_dir, common_dir, Some(&environment), false),
        scan_for_untracked_file((context, root)),
    ));
}

/// What:
///  `check_clean_tracked` that settles an entry the stat data cannot vouch for by comparing the file with the committed
///  blob in process,
/// under the configuration and attribute locations of `environment`.
/// Why:
///   The conversion copies the whole worktree and rewrites the index afterwards,
/// and an entry it could not prove keeps its old stat data,
/// so Git hashes it at the first status;
/// the snapshot rung settles the entries of the copy the same way before it
///  installs the index (`worktree_snapshot.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCleanTrackedByContent(root: string, gitDir: string, commonDir: string, environment: ConversionEnvironment, ownedIndexLock: boolean): CleanSource; // throws the reason
/// ```
pub fn check_clean_tracked_by_content(
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    environment: &ConversionEnvironment,
    owned_index_lock: bool,
) -> Result<CleanSource, String> {
    return match check_tracked(
        root,
        git_dir,
        common_dir,
        Some(environment),
        owned_index_lock,
    ) {
        Ok(source) => Ok(source),
        Err(refusal) => Err(refusal.reason),
    };
}

/// What:
///  Check that the worktree at `root`,
/// whose Git directory is `git_dir` and whose shared directory is `common_dir`,
/// is clean,
/// on the runtime:
/// the untracked scan awaited on this task and the tracked proof a job of the blocking pool beside it.
/// Why:
///   The two read different things and write nothing,
/// so neither waits for the other;
/// the scan's wait is bounded by its step terms and the proof walks every tracked file,
/// which must never run on the task that awaits that bounded wait.
/// A task of the runtime cannot start this child through the synchronous face,
/// so the scan is the awaited one.
/// Where the pool refuses a thread,
/// the proof runs in turn under a place of the process's bound (`blocking_jobs_within_the_budget.rs`,
/// `run_a_job_or_in_turn`),
/// so the answer is the same and only the overlap is lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkCleanAwaiting({ context, root, gitDir, commonDir }): Promise<CleanSource>; // throws the reason
/// ```
pub async fn check_clean_awaiting(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<CleanSource, CleanRefusal> {
    return match clean_source_or_refusal(
        check_clean_parts_awaiting(context, root, git_dir, common_dir).await,
    ) {
        Ok(clean) => Ok(clean),
        Err((clean_refusal, _source)) => Err(clean_refusal),
    };
}

/// What:
///  `check_clean_awaiting` for a caller that is not a task of the runtime:
/// it enters the process's runtime once and waits there,
/// and where no runtime can be built the two checks run one
///  after another on this thread.
/// Why:
///   The callers of this face are synchronous (the removal of a worktree and the choice of a snapshot's source),
/// so one of them enters the runtime for them;
/// from inside the runtime it refuses,
/// and `check_clean_awaiting` is the face such a caller uses.
/// The work done without a runtime is the same work,
/// with nothing running beside it,
/// so every verdict is the one the runtime gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkClean(args: { context: GitContext; root: string; gitDir: string; commonDir: string }): CleanSource; // throws a reason
/// ```
pub fn check_clean(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
) -> Result<CleanSource, CleanRefusal> {
    return match run_on_runtime(check_clean_awaiting(context, root, git_dir, common_dir)) {
        Ok(verdict) => verdict,
        Err(refusal) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "checkClean",
                format!(
                    "the tracked files and the untracked scan run one after another ({refusal})"
                )
                .as_str(),
            );
            match clean_source_or_refusal(check_clean_parts_in_turn((
                context, root, git_dir, common_dir,
            ))) {
                Ok(clean) => Ok(clean),
                Err((clean_refusal, _source)) => Err(clean_refusal),
            }
        }
    };
}

/// What:
///  What `HEAD` names for a worktree that is not clean,
/// and why it is not,
/// once it is known that the only trouble is ordinary changes.
/// Why:
///   The snapshot rung copies such a worktree and restores the copy to its `HEAD`;
/// the copy's own index is installed,
/// so the index bytes here are only as read:
/// they name the tracked paths and prove nothing about the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirtySource = { source: CleanSource; why: CleanRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DirtySource {
    /// What `HEAD` names;
    /// its `index_bytes` are the index as read,
    /// not proven equal to the files.
    pub source: CleanSource,
    /// The first reason the worktree is not clean.
    pub why: CleanRefusal,
}

/// What:
///  For a worktree `check_clean` refused with the change or the held `index.lock` `why`,
/// what `HEAD` names,
/// or the refusal that a restore cannot undo when the index holds one anywhere.
/// Why:
///   The first refusal hides the rest:
/// a staged edit can come before a submodule or a skip-worktree entry,
/// and only a look at every entry tells a change a reset undoes from a state it does not.
///  The index bytes of a source whose `index.lock` another command holds are whole,
/// because Git writes the lock and renames it over the index,
/// so the restore reads them as it reads any source with changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dirtySource(args: { gitDir: string; commonDir: string; why: CleanRefusal }): DirtySource; // throws a CleanRefusal
/// ```
pub fn dirty_source(
    git_dir: &Path,
    common_dir: &Path,
    why: CleanRefusal,
) -> Result<DirtySource, CleanRefusal> {
    // What: count this call on this thread for a control, in a test build only.
    // Why:  a control reads how often the preflight read the state afresh rather than timing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inTestBuild) dirtySourceCalls += 1;
    // ```
    #[cfg(test)]
    DIRTY_SOURCE_CALLS.with(|count| count.set(count.get() + 1));
    if !why.kind.restorable() {
        return Err(why);
    }
    let state: State = read_state(git_dir, common_dir)?;
    if let Some(refusal) = entry_a_reset_cannot_undo(&state) {
        return Err(refusal);
    }
    let read: Vec<u8> = state.bytes.clone();
    return Ok(DirtySource {
        source: state.into_source(read),
        why,
    });
}

#[cfg(test)]
#[path = "worktree_clean_tests.rs"]
mod tests;
