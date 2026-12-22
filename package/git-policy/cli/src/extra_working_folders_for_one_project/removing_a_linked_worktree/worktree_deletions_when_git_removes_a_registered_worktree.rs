//! Resolve the worktree registration at the handover to Git.
//! A path without a registration still receives Git's ordinary refusal.

use super::worktree_removal_deletions::record_the_entries_a_removal_takes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// What:
///  Write the deletion record for a worktree whose removal this wrapper hands to Git.
/// Why:
///  A delegated removal deletes the entries Git ignores just as the wrapper's own destroy does,
///  so it writes the same record immediately before Git starts.
///  The administrative directory is resolved from the registration Git will remove,
///  and a path no registration names is left to Git's own refusal without a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordTheEntriesARemovalGitPerformsTakes(context, commonDir, target); // resolve admin, append, never throws
/// ```
pub(crate) fn record_the_entries_a_removal_git_performs_takes(
    context: &GitContext,
    common_dir: &Path,
    target: &Path,
) {
    let Ok(registration) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(
        common_dir,
        target,
    ) else {
        return;
    };
    record_the_entries_a_removal_takes(context, common_dir, registration.admin.as_path(), target);
}
