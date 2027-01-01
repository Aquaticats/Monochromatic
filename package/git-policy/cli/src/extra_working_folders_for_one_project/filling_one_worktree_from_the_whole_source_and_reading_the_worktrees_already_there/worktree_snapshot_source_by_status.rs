//! What:
//!  The source check one `git status` answers for the ZFS preflight:
//!  whether the source is clean,
//!  its changed and untracked paths,
//!  and the index entries no status reports.
//! Why:
//!  Git's status walks the folders once through its untracked cache,
//!  compares every tracked file,
//!  and settles a stale stat record by content.
//!  The flags and submodules that status hides are read from the same index in process,
//!  and the status names the tracked paths whose directory shape is asked of them alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const source = await sourceByStatus({ context, root, gitDir, commonDir }, allowDirty);
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::{
    ChangedPaths,
    candidate_folders,
    changed_paths,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_reads::{
    configuration_refusal,
    read_configuration_timed,
    trash_location_ignored_timed,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_refusal::{
    Refusal,
    status_failed,
    unclean,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::{
    CleanSource,
    operation_in_progress,
    read_state,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tracked_proof::{
    entry_a_reset_cannot_undo_of,
    index_differs_from_tree,
};
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

const TAG: &str = "sourceByStatus";

/// What:
///  The source a status check read,
///  with the configuration and trash answer the source check hands the later steps.
/// Why:
///  The caller builds the snapshot source from these fields,
///  and the preflight reads the tracked-proof answer to decide its directory question.
pub(crate) struct SourceByStatus {
    /// The configuration the checks read.
    pub(crate) config: ConfigSnapshot,
    /// Whether Git ignores the place a snapshot sets its left-out directories aside.
    pub(crate) trash_ignored: bool,
    /// What `HEAD` names,
    /// with the index as read.
    pub(crate) clean: CleanSource,
    /// The status listing when the source has changes or a held `index.lock`.
    pub(crate) dirty: Option<ChangedPaths>,
    /// Whether the tracked proof and the status found only untracked paths.
    pub(crate) tracked_proof_passed: bool,
    /// The untracked and ignored folders the leave-out walk starts at.
    pub(crate) left_out_candidates: Vec<Vec<u8>>,
}

/// What:
///  Check the source with one `git status`,
///  reading the ordinary flags of its index in process,
///  and answer why it cannot be copied when it cannot.
/// Why:
///  The status answers the untracked files,
///  the tracked changes and the folder walk in one run,
///  while the index's own flags,
///  submodules and unreadable shapes keep their refusals without a second walk.
///
/// # Errors
/// The refusal the source earns,
/// or the status run's own failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourceByStatus({ context, root, gitDir, commonDir }, allowDirty): SourceByStatus;
/// ```
pub(crate) fn source_by_status(
    (context, root, git_dir, common_dir): (&GitContext, &Path, &Path, &Path),
    allow_dirty: bool,
) -> Result<SourceByStatus, Refusal> {
    let read_config: Option<ConfigSnapshot> = read_configuration_timed((context, root));
    let trash_ignored: bool = trash_location_ignored_timed((context, root, git_dir, common_dir));
    let listing: Result<ChangedPaths, String> = changed_paths(context, root);
    let Some(config) = read_config else {
        return Err(Refusal::unsupported(
            "the Git configuration could not be read",
        ));
    };
    if let Some(reason) = configuration_refusal(config.entries()) {
        return Err(Refusal::unsupported(reason));
    }
    let mark: Option<&'static str> = operation_in_progress(git_dir, false);
    if let Some(name) = mark
        && name != "index.lock"
    {
        return Err(unclean(CleanRefusal::new(
            CleanRefusalKind::OperationInProgress(name),
            format!("{name} exists in {}", git_dir.display()),
        )));
    }
    let state = read_state(git_dir, common_dir).map_err(unclean)?;
    let mut in_memory_why: Option<CleanRefusal> = None;
    if let Some(refusal) = index_differs_from_tree(state.entries.as_slice(), state.tree.as_slice())
    {
        if !refusal.kind.restorable() {
            return Err(unclean(refusal));
        }
        in_memory_why = Some(refusal);
    }
    if let Some(refusal) = entry_a_reset_cannot_undo_of(
        state.entries.as_slice(),
        state.tree.as_slice(),
        state.stats.as_slice(),
    ) {
        return Err(unclean(refusal));
    }
    if let Some(name) = mark {
        in_memory_why = Some(CleanRefusal::new(
            CleanRefusalKind::OperationInProgress(name),
            format!("{name} exists in {}", git_dir.display()),
        ));
    }
    let changed: ChangedPaths = listing.map_err(status_failed)?;
    let left_out_candidates: Vec<Vec<u8>> =
        candidate_folders(changed.untracked.as_slice(), changed.ignored.as_slice());
    if changed.attributes_changed {
        return Err(Refusal::changed_attributes(
            "a .gitattributes file is among the uncommitted changes, and its rules could change how the restore writes other files",
        ));
    }
    let force_dirty: bool = in_memory_why.is_some();
    let tracked_proof_passed: bool = changed.tracked == 0 && changed.count > 0 && !force_dirty;
    let dirty: Option<ChangedPaths> = if changed.has_changes() || force_dirty {
        Some(changed)
    } else {
        None
    };
    let why_for_log: Option<CleanRefusal> = match dirty.as_ref() {
        None => None,
        Some(changes) => match in_memory_why {
            Some(why) => Some(why),
            None if changes.tracked > 0 => Some(CleanRefusal::new(
                CleanRefusalKind::FileChanged,
                format!(
                    "{} differs from its index entry",
                    changes.first.as_deref().unwrap_or_default()
                ),
            )),
            None => {
                let name: String = changes.untracked.first().map_or_else(String::new, |bytes| {
                    return String::from_utf8_lossy(bytes.as_slice()).into_owned();
                });
                Some(CleanRefusal::new(
                    CleanRefusalKind::Untracked,
                    format!("{name} is untracked and not ignored"),
                ))
            }
        },
    };
    if let (Some(changes), Some(why)) = (dirty.as_ref(), why_for_log.as_ref()) {
        if !allow_dirty {
            return Err(unclean(why.clone()));
        }
        debug(
            TAG,
            format!(
                "{} is snapshotted with {} uncommitted paths, the first {:?}; the restore follows ({})",
                root.display(),
                changes.count,
                changes.first,
                why
            )
            .as_str(),
        );
    }
    let read: Vec<u8> = state.bytes.clone();
    let clean: CleanSource = state.into_source(read);
    return Ok(SourceByStatus {
        config,
        trash_ignored,
        clean,
        dirty,
        tracked_proof_passed,
        left_out_candidates,
    });
}
