//! What:
//!  The words for an older half-removed plain worktree and the question that finds it.
//! Why:
//!  A person can delete files on purpose,
//!  so an unforced removal names what it is and
//!  the force command that finishes it instead of finishing it unasked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = oldHalfRemovedPlainWorktree(context, common, target, admin);
//! ```

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_of_a_plain_worktree::record_of_removal;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_of_a_plain_worktree_resume::quoted_operand;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_only_deletions::{
    Reported,
    reported_outside,
};
use std::path::Path;

/// What:
///  The sentence for a half-removed worktree of the older releases:
///  what it is and which command finishes it,
///  printed where an unforced removal meets one and never finished there.
/// Why:
///  A person can delete files on purpose,
///  so only deletions against HEAD with every remaining file unchanged and the commit named elsewhere
///  do not prove the deletions were a removal's own;
///  without a record of this program the person decides with `--force`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typedRefusalHalfRemoved(target, reason)
/// ```
pub(crate) fn half_removed_plain_worktree_report(
    target: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the worktree {} is half removed: entries Git tracks are missing from it and every remaining file is unchanged from its HEAD, whose commit is named by a branch or a remote, so it is what a removal killed part way leaves (an older release's removal of a plain worktree). Nothing was removed here, because deleted files can be a person's own. `git worktree remove --force -- {}` finishes it, and nothing else in it goes beyond the files Git already reports missing ({reason}).",
        target.display(),
        quoted_operand(target)
    );
}

/// What:
///  The report for an unforced removal of an older half-removed plain worktree,
///  when only entries missing from its HEAD stand against it and no record of this program names it,
///  or nothing when the tree is anything else.
/// Why:
///  A person can delete files on purpose,
///  so this is reported and never finished unasked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// oldHalfRemovedPlainWorktree(context, target, admin): string | undefined;
/// ```
pub(crate) fn old_half_removed_plain_worktree(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    common_dir: &Path,
    target: &Path,
    admin: &Path,
) -> Option<String> {
    if crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root(target).unwrap_or(false) {
        return None;
    }
    let reported: Reported = reported_outside(context, target, admin, &[]);
    if reported != Reported::OnlyDeletions {
        return None;
    }
    if record_of_removal(common_dir, target).is_some() {
        return None;
    }
    return Some(half_removed_plain_worktree_report(
        target,
        "the removal that left it has no record this release can read",
    ));
}
