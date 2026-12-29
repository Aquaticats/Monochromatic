//! What:
//!  The tracked-file proof of a clean check:
//! the reason the index differs from the tree of `HEAD`,
//! every tracked file unchanged by the size,
//! times and inode its entry recorded or,
//! where those cannot vouch for it,
//! by its content,
//! the first entry a reset to a commit cannot undo,
//! and the answer two verdicts make.
//! Why:
//!  A caller that copies the whole worktree,
//! untracked files included,
//! needs a quiet and unmodified tracked state and no Git process.
//! A proof that panicked proves nothing,
//! and a pool that refused the work says which state it is in,
//! so either becomes a refusal rather than a claim.
//! The judgement of a state a caller read for its own reason is `the_tracked_proof_of`,
//! so a worktree whose state two callers read is judged by one rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const source = checkTrackedFiles([root, gitDir, commonDir]); // throws the reason
//! const verdict = theCleanVerdict([tracked, untracked]); // throws the first reason
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    MODE_GITLINK,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    ASSUME_VALID,
    CleanRefusal,
    CleanRefusalKind,
    StatEntry,
    the_flags_an_entry_carries,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::{
    CleanSource,
    State,
    operation_in_progress,
    read_state,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk::tree_refusal;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::{
    ContentTarget,
    tree_differs_from_index_by_content_within,
};
use std::collections::HashSet;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The reason the index differs from the tree of `HEAD`,
/// or nothing when the two are the same files.
/// Why:
///   A staged change,
/// a staged deletion or an intent-to-add entry is an uncommitted state the copy must not carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indexDiffersFromTree(index: IndexEntry[], tree: FlatEntry[]): string | undefined;
/// ```
pub(crate) fn index_differs_from_tree(
    index: &[IndexEntry],
    tree: &[FlatEntry],
) -> Option<CleanRefusal> {
    if index.len() != tree.len() {
        // What:     A `HashSet` is an unordered collection of unique values that answers "is this one in it" without
        //           walking the whole list.
        // Why:      The first path only one of the two lists names is what a person reads, and a search of the tree for
        //           each of the index's paths would be one loop inside another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const committed = new Set(tree.map(function path(entry) { return entry.path; }));
        // ```
        let mut committed: HashSet<&[u8]> = HashSet::new();
        for entry in tree.iter() {
            committed.insert(entry.path.as_slice());
        }
        for staged in index {
            if committed.contains(staged.path.as_slice()) {
                continue;
            }
            // What:     `Some(CleanRefusal::new(..))` is the present variant of `Option`, holding this path's refusal as
            //           the tail expression of the arm, so it is the return value.
            // Why:      A file the index holds and the commit does not is a staged addition, and a person must read its
            //           name instead of a count of files. An entry carrying a merge stage or an extended flag is named by
            //           that flag first: an intent-to-add entry is exactly a path the commit does not hold, and telling
            //           its holder that something is staged sends them to unstage a file whose content no commit has.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return refusal(`${path} is staged as added`);
            // ```
            if staged.stage != 0 || staged.extended != 0 {
                let (kind, words): (CleanRefusalKind, &'static str) =
                    the_flags_an_entry_carries(staged.stage, staged.extended).unwrap_or((
                        CleanRefusalKind::NotPlain,
                        "carries an index flag this proof does not judge",
                    ));
                return Some(CleanRefusal::new(
                    kind,
                    format!("{} {words}", String::from_utf8_lossy(&staged.path)),
                ));
            }
            return Some(CleanRefusal::new(
                CleanRefusalKind::StagedChange,
                format!(
                    "{} is staged as added",
                    String::from_utf8_lossy(&staged.path)
                ),
            ));
        }
        let mut staged_paths: HashSet<&[u8]> = HashSet::new();
        for entry in index.iter() {
            staged_paths.insert(entry.path.as_slice());
        }
        for committed_entry in tree {
            if staged_paths.contains(committed_entry.path.as_slice()) {
                continue;
            }
            // What:     The same `Some(..)` answer for the other direction: a file the commit holds and the index does
            //           not.
            // Why:      A staged deletion is the change this arm names, and the counts alone named no path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return refusal(`${path} is staged as deleted`);
            // ```
            return Some(CleanRefusal::new(
                CleanRefusalKind::StagedChange,
                format!(
                    "{} is staged as deleted",
                    String::from_utf8_lossy(&committed_entry.path)
                ),
            ));
        }
        // What:     `return Some(..)` with the count sentence is this function's last answer: the counts differ and no
        //           path tells the two lists apart, which only a proof of an inconsistent pair reaches.
        // Why:      The caller still refuses, and its words say what it does know.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return refusal('the index and the tree of HEAD hold different numbers of files');
        // ```
        return Some(CleanRefusal::new(
            CleanRefusalKind::StagedChange,
            "the index and the tree of HEAD hold different numbers of files",
        ));
    }
    for (staged, committed) in index.iter().zip(tree) {
        if staged.stage != 0 || staged.extended != 0 {
            let (kind, words): (CleanRefusalKind, &'static str) =
                the_flags_an_entry_carries(staged.stage, staged.extended).unwrap_or((
                    CleanRefusalKind::NotPlain,
                    "carries an index flag this proof does not judge",
                ));
            return Some(CleanRefusal::new(
                kind,
                format!("{} {words}", String::from_utf8_lossy(&staged.path)),
            ));
        }
        if staged.mode == MODE_GITLINK {
            return Some(CleanRefusal::new(
                CleanRefusalKind::Submodule,
                format!("{} is a submodule", String::from_utf8_lossy(&staged.path)),
            ));
        }
        if staged.path != committed.path
            || staged.mode != committed.mode
            || staged.id != committed.id
        {
            return Some(CleanRefusal::new(
                CleanRefusalKind::StagedChange,
                format!(
                    "{} is staged with a change",
                    String::from_utf8_lossy(&staged.path)
                ),
            ));
        }
    }
    return None;
}

/// The checks of `check_clean_tracked`,
/// by stat data alone or,
/// given a `scope`,
/// by content where the stat data is not enough.
pub(crate) fn check_tracked(
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    environment: Option<&ConversionEnvironment>,
    owned_index_lock: bool,
) -> Result<CleanSource, CleanRefusal> {
    if let Some(name) = operation_in_progress(git_dir, owned_index_lock) {
        return Err(CleanRefusal::new(
            CleanRefusalKind::OperationInProgress(name),
            format!("{name} exists in {}", git_dir.display()),
        ));
    }
    let read_index_and_tree_entered: bool = begin_step("readIndexAndTree");
    // Both proofs read the repository's own store, as `main`'s reader did: the question is about this worktree's own files.
    let read_index_and_tree_outcome = read_state(git_dir, common_dir);
    end_step(read_index_and_tree_entered);
    let state: State = read_index_and_tree_outcome?;
    if let Some(refusal) =
        the_tracked_proof_of((root, git_dir, common_dir), &state, environment, None)
    {
        return Err(refusal);
    }
    let bytes: Vec<u8> = state.bytes.clone();
    return Ok(state.into_source(bytes));
}

/// What:
///  The first refusal of a worktree's tracked files against the index it read,
///  or nothing when every one of them is the file its entry names.
/// Why:
///   A caller that read the same state for its own reason judges it by this one proof,
///  so a worktree two callers prove is never proven by two rules.
///  The index and the tree of `HEAD` are compared first,
///  because a staged change is the state a person ends before they look at a file,
///  and then every tracked file,
///  by its stat data or,
///  given the conversion environment,
///  by its content where the stat data proves nothing.
///  A removal has the original index time down to nanoseconds.
///  A proof for a copy keeps the whole-second bound its later checks use.
///
pub(crate) fn the_tracked_proof_of(
    root: (&Path, &Path, &Path),
    state: &State,
    environment: Option<&ConversionEnvironment>,
    original_index_nanos: Option<u32>,
) -> Option<CleanRefusal> {
    return the_tracked_proof_of_within(root, state, environment, original_index_nanos, None).err();
}

/// What:
///  The same proof within `read_limit` bytes of content reads,
///  answering how many tracked files it read.
/// Why:
///  A removal bounds the bytes its content proof reads and reports the files it read;
///  the other callers keep the unbounded walk.
///
pub(crate) fn the_tracked_proof_of_within(
    (root, git_dir, common_dir): (&Path, &Path, &Path),
    state: &State,
    environment: Option<&ConversionEnvironment>,
    original_index_nanos: Option<u32>,
    read_limit: Option<u64>,
) -> Result<u64, CleanRefusal> {
    let index_against_tree_entered: bool = begin_step("indexAgainstTree");
    let index_against_tree_outcome =
        index_differs_from_tree(state.entries.as_slice(), state.tree.as_slice());
    end_step(index_against_tree_entered);
    if let Some(refusal) = index_against_tree_outcome {
        return Err(refusal);
    }
    return match environment {
        None => {
            let walk_source_entered: bool = begin_step("walkSource");
            let walked: Option<CleanRefusal> =
                tree_refusal(root, state.stats.as_slice(), state.index_seconds);
            end_step(walk_source_entered);
            match walked {
                Some(refusal) => Err(refusal),
                None => Ok(0),
            }
        }
        Some(found) => tree_differs_from_index_by_content_within(
            &ContentTarget {
                root,
                git_dir,
                common_dir,
                environment: found,
                format: state.format,
            },
            state.stats.as_slice(),
            state.entries.as_slice(),
            (state.index_seconds, original_index_nanos),
            read_limit,
        ),
    };
}

/// What:
///  The first entry of a worktree's index or tree that a reset to a commit cannot be proven to undo,
/// if any:
/// unmerged,
///  intent-to-add and skip-worktree entries,
/// assume-unchanged entries,
/// and submodules in the index or in the tree of `HEAD`.
/// Why:
///   The first refusal of the clean check can be an ordinary change that hides one of these further on;
/// a restore needs all of the index looked at,
/// not the first offender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryAResetCannotUndo(state: State): CleanRefusal | undefined;
/// ```
pub(crate) fn entry_a_reset_cannot_undo(state: &State) -> Option<CleanRefusal> {
    return entry_a_reset_cannot_undo_of(
        state.entries.as_slice(),
        state.tree.as_slice(),
        state.stats.as_slice(),
    );
}

/// What:
///  The same reading for a caller that holds the index and,
///  where it can read one,
///  the flattened tree of `HEAD`.
/// Why:
///   A worktree whose `HEAD` names no commit has an index and no tree,
///  and the flags an entry carries are read without a tree at all,
///  so the state that hides a changed file from Git's own status is refused there
///  by the same reading as everywhere else.
///  The order is the one this reading has always had:
///  the index's flags and gitlinks,
///  then the commit's gitlinks,
///  then the entries the index marks assume-unchanged.
///
pub(crate) fn entry_a_reset_cannot_undo_of(
    entries: &[IndexEntry],
    tree: &[FlatEntry],
    stats: &[StatEntry],
) -> Option<CleanRefusal> {
    for staged in entries {
        let shown: String = String::from_utf8_lossy(&staged.path).into_owned();
        if staged.stage != 0 || staged.extended != 0 {
            let (kind, words): (CleanRefusalKind, &'static str) =
                the_flags_an_entry_carries(staged.stage, staged.extended).unwrap_or((
                    CleanRefusalKind::NotPlain,
                    "carries an index flag this proof does not judge",
                ));
            return Some(CleanRefusal::new(kind, format!("{shown} {words}")));
        }
        if staged.mode == MODE_GITLINK {
            return Some(CleanRefusal::new(
                CleanRefusalKind::Submodule,
                format!("{shown} is a submodule"),
            ));
        }
    }
    for entry in tree {
        if entry.mode == MODE_GITLINK {
            return Some(CleanRefusal::new(
                CleanRefusalKind::Submodule,
                format!(
                    "{} is a submodule in HEAD",
                    String::from_utf8_lossy(&entry.path)
                ),
            ));
        }
    }
    for entry in stats {
        if entry.flags & ASSUME_VALID != 0 {
            return Some(CleanRefusal::new(
                CleanRefusalKind::AssumeUnchanged,
                format!(
                    "{} is marked assume-unchanged",
                    String::from_utf8_lossy(&entry.path)
                ),
            ));
        }
    }
    return None;
}

/// What:
///  The tracked-file proof of `check_clean`,
/// which runs as a job of the blocking pool while the untracked scan is awaited.
/// Why:
///   The proof reads the index,
/// the tree of `HEAD` and a stat of every tracked file,
/// none of which is a question
///  for a task that also awaits a bounded Git child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTrackedFiles([root, gitDir, commonDir]: [string, string, string]): CleanSource;
/// ```
pub(crate) fn check_tracked_files(
    (root, git_dir, common_dir): (&Path, &Path, &Path)
) -> Result<CleanSource, CleanRefusal> {
    return check_tracked(root, git_dir, common_dir, None, false);
}

/// What:
///  `check_tracked_files` for a job of the blocking pool,
/// which owns the paths it reads.
/// Why:
///   A job of the pool must own everything it reads,
/// and the caller's paths live on a stack that the job outlives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkTrackedFilesInAJob([root, gitDir, commonDir]: [string, string, string]): CleanSource; // throws the reason
/// ```
pub(crate) fn check_tracked_files_in_a_job(
    (root, git_dir, common_dir): (PathBuf, PathBuf, PathBuf)
) -> Result<CleanSource, CleanRefusal> {
    return check_tracked_files((root.as_path(), git_dir.as_path(), common_dir.as_path()));
}

/// What:
///  The answer two verdicts make:
/// the tracked proof's refusal first,
/// then the untracked file's.
/// Why:
///   The two checks read different things and their verdicts were always read in this order,
/// so both faces of the check answer the same state with the same reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCleanVerdict([tracked, untracked]: [CleanSource | Refusal, string | undefined | Refusal]): CleanSource;
/// ```
pub(crate) fn the_clean_verdict(
    (tracked, untracked): (
        Result<CleanSource, CleanRefusal>,
        Result<Option<String>, CleanRefusal>,
    )
) -> Result<CleanSource, CleanRefusal> {
    let clean: CleanSource = tracked?;
    if let Some(name) = untracked? {
        return Err(CleanRefusal::new(
            CleanRefusalKind::Untracked,
            format!("{name} is untracked and not ignored"),
        ));
    }
    return Ok(clean);
}

/// What:
///  Keep the reason of a tracked proof that could not run as a job of the pool.
/// Why:
///   A proof that panicked proves nothing,
/// and a pool that refused the work says which state it is in;
/// the check reports either as a refusal rather than unwinding a caller or claiming a verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRefusedJobIsARefusal(error: BlockingJobError): Refusal;
/// ```
pub(crate) fn a_refused_job_is_a_refusal(error: BlockingJobError) -> CleanRefusal {
    return match error {
        BlockingJobError::Panicked => {
            CleanRefusal::unreadable("the proof of the tracked files stopped unexpectedly")
        }
        other => {
            CleanRefusal::unreadable(format!("the tracked files could not be proven ({other})"))
        }
    };
}
