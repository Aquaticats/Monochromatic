//! What:
//!  How much a copy of one source's ignored state would take,
//!  counted without writing anything.
//! Why:
//!  A plain `git worktree add` says how much it will copy before Git runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { files, bytes } = amountACopyWouldTake(context, sourceRoot, registeredRoots, selection);
//! ```

/// Import the bound a walk may stop at,
/// here none.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
/// Import the walk that lists every entry the copy would carry.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    LeftOut,
    WorktreeCopyEntry,
    collect_pruned_manifest,
};
/// Import the leave-out rule a selection walks with.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
/// Import the package leave-outs chromapm answers and the path listing Git gives.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::{
    PackageLeaveOuts,
    package_leave_outs_in_thread_silently,
    tracked_paths_from_git,
};
/// Import the side-by-side runner for two waits that do not depend on each other.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_beside_caller;
/// Import the selection and its job beside the package leave-out question.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::{
    select_roots,
    select_roots_for_a_job,
};
/// Import the owned reference two threads share one answer through.
use std::sync::Arc;
/// Import the join of a source folder with a repository path.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::filesystem_path;
/// Import the choice of files a source hands over.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
/// Import the worktrees a source holds,
/// which a copy leaves out.
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out_paths::{
    nested_under,
    source_exclusions,
    the_roots_a_copy_walks,
};
/// Import the context a Git question is asked in.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the error of the copy.
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
/// What:
///  `Path` and `PathBuf` are a borrowed and an owned filesystem path of raw bytes
///  (the siblings `&str` and `String` carry text that must be UTF-8).
/// Why:
///  A file name need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How much a copy of one source's ignored state would take:
///  the count of files and links,
///  and the sum of their lengths.
///  `u64` is an unsigned 64-bit whole number
///  (the sibling `usize` is 32 bits on some machines,
///  and `u32` ends at four billion bytes).
/// Why:
///   A person hears how much will be copied before the copying starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CopyAmount = { files: number; bytes: number };
/// ```
pub(crate) struct CopyAmount {
    /// The files and links the copy carries.
    pub(crate) files: u64,
    /// The sum of their lengths as the source reports them.
    pub(crate) bytes: u64,
}

/// What:
///  Walk the source's ignored state with the copy's own selection and leave-out rule,
///  and add up what it holds,
///  writing nothing.
///  `Result<CopyAmount, WorktreeCopyError>` is the answer or an error.
/// Why:
///   A plain add says what it will copy before Git runs,
///  and a second choice of files made only for that sentence would let the two differ.
///
/// # Errors
/// Git cannot list the ignored files,
/// or the walk cannot read the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function amountACopyWouldTake(context, sourceRoot, registeredRoots, selection): CopyAmount;
/// ```
pub(crate) fn amount_a_copy_would_take(
    context: &GitContext,
    source_root: &Path,
    registered_roots: &[PathBuf],
    selection: &CopySelection,
) -> Result<CopyAmount, WorktreeCopyError> {
    let nested: Vec<PathBuf> = nested_under(source_root, registered_roots);
    let (package_leave_outs, selected): (
        Arc<PackageLeaveOuts>,
        Result<Vec<Vec<u8>>, WorktreeCopyError>,
    ) = match tracked_paths_from_git(context, source_root) {
        Ok(tracked_paths) => {
            let (threaded, selected) = run_beside_caller(
                (
                    (source_root.to_path_buf(), tracked_paths),
                    package_leave_outs_in_thread_silently,
                ),
                (
                    (context, source_root, nested.as_slice(), selection),
                    select_roots_for_a_job,
                ),
            );
            let leave_outs: Arc<PackageLeaveOuts> = match threaded {
                Ok(found) => found,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            (leave_outs, selected)
        }
        Err(_) => (
            Arc::new(PackageLeaveOuts::none()),
            select_roots(context, source_root, nested.as_slice(), selection),
        ),
    };
    let git_selected: Vec<Vec<u8>> = selected?;
    // There is no stage yet, so the source itself stands in: its own name excludes nothing below it.
    let excluded_source_roots: Vec<PathBuf> =
        source_exclusions(source_root, registered_roots, source_root);
    let prune: Prune = selection
        .prune()
        .with_package_leave_outs(package_leave_outs);
    let candidate_roots: Vec<Vec<u8>> = the_roots_a_copy_walks(
        source_root,
        git_selected,
        excluded_source_roots.as_slice(),
        prune.clone(),
    );
    // What: `&mut left_out` lends an empty record the walk fills with what it could not carry.
    // Why: the copy says those lines itself, and this count only needs the entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = collectPrunedManifest(sourceRoot, roots, excluded, prune, leftOut, noCeiling);
    // ```
    let mut left_out: LeftOut = LeftOut::default();
    let entries: Vec<WorktreeCopyEntry> = collect_pruned_manifest(
        source_root,
        candidate_roots.as_slice(),
        excluded_source_roots.as_slice(),
        prune,
        &mut left_out,
        &CopyCeiling::unbounded(),
    )?;
    let mut amount: CopyAmount = CopyAmount {
        files: 0,
        bytes: 0,
    };
    for entry in &entries {
        let Ok(path) = filesystem_path(source_root, entry.relative_path.as_slice()) else {
            continue;
        };
        // What: `symlink_metadata` reads what stands at the path without following a link.
        // Why: a link is copied as a link, so the length of what it names is not written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = lstatSync(path);
        // ```
        let Ok(found) = std::fs::symlink_metadata(path) else {
            continue;
        };
        if found.is_dir() {
            continue;
        }
        amount.files = amount.files.saturating_add(1);
        amount.bytes = amount.bytes.saturating_add(found.len());
    }
    return Ok(amount);
}
