//! What:
//! Inspect copied worktrees in bounded groups before moving them out of a snapshot.
//! Why:
//! A copied worktree can include a complete dependency installation.
//! Independent readers can wait on the disk together.
//! Only the caller changes the snapshot and the ordered manifest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await setAsideNested(aside, copies);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::note;
use super::set_aside_entries::{Aside, CheckedCopy};
use std::path::{Path, PathBuf};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources, sliced_workers,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_all_side_by_side;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_leaf_copying::PARALLEL_COPY_MAX_WORKERS;

/// A single worktree and foreground removal keep the ordinary walk.
pub(super) fn set_aside_nested(
    aside: &mut Aside,
    copies: &[PathBuf],
) -> Result<(), String> {
    let workers = if copies.len() < 2 || aside.trash.is_none() {
        1
    } else {
        sliced_workers(
            copies.len(),
            PARALLEL_COPY_MAX_WORKERS,
            &HostResources::read(),
        )
    };
    // A single copy or a small budget can make this a sequential run.
    // Keep those measurements distinct from a genuinely concurrent scan.
    note("copiedWorktrees", &copies.len().to_string());
    note("copyScanWorkers", &workers.min(copies.len()).to_string());
    return set_aside_copies(aside, copies, workers);
}

/// One borrowed reader job for the shared thread budget.
fn inspect_copy((aside, path): (&Aside, &Path)) -> Result<CheckedCopy, String> {
    return aside.inspect_copy(path);
}

/// What:
/// Check a bounded group of copied worktrees side by side.
/// Commit moves and removals in the original order after the readers have stopped.
/// Why:
/// Walking the ignored contents of one copied worktree can keep a whole disk queue idle.
/// Restrict the number of open trees to the worker budget.
/// Each reader borrows the same snapshot handle and opens only directories beneath it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checked = await Promise.all(group.map(inspectCopy));
/// for (const [i, path] of group.entries()) putCopy(path, checked[i]);
/// ```
fn set_aside_copies(
    aside: &mut Aside,
    copies: &[PathBuf],
    workers: usize,
) -> Result<(), String> {
    for group in copies.chunks(workers.max(1)) {
        if let [single] = group {
            aside.put_copy(single, None)?;
            continue;
        }
        // The workers only borrow the snapshot. Joining them in start order
        // gives the caller its exclusive access back before the first move.
        let mut jobs = Vec::with_capacity(group.len());
        for relative in group {
            jobs.push((&*aside, relative.as_path()));
        }
        let results = run_all_side_by_side(jobs, inspect_copy);
        for (relative, answer) in group.iter().zip(results) {
            let checked = match answer {
                Ok(Ok(checked)) => checked,
                Ok(Err(reason)) => return Err(reason),
                Err(_) => {
                    return Err(format!(
                        "the reader checking the copied worktree {} panicked. Check the folder before retrying the add.",
                        aside.stage.join(relative).display(),
                    ));
                }
            };
            aside.put_copy(relative, Some(checked))?;
        }
    }
    return Ok(());
}

/// Checks of both worker counts on disposable copies.
#[cfg(test)]
#[path = "worktree_trash_copied_worktrees_tests.rs"]
mod tests;
