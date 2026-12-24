//! What:
//!  What a removal deletes beside the files Git keeps,
//!  and the sweep's last look that asks it again inside the removal.
//! Why:
//!   A removal deletes the worktree's own Git directory,
//!  which holds the push failures nobody has seen and the pushes the service has not run,
//!  and it deletes every worktree a registration names below it,
//!  with that worktree's files and its own record.
//!  Both can arrive while the sweep works:
//!  the push service records a refused push at any moment,
//!  and a command that adds a worktree inside this one is in the registrations only once it has finished.
//!  The sweep asks this before it examines a candidate,
//!  which answers early and keeps the expensive proof from starting,
//!  and the removal asks it again in the window it destroys in,
//!  which is what actually keeps them
//!  (a cross-vendor review of the landed sweep,
//!  round 208).
//!  It is its own file because `worktree_landed_removal.rs` is at the crate's line ceiling,
//!  and because the question and the type that asks it are read together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! nothingNewWouldGoWithIt(commonDir, registration); // throws the sentence a person reads
//! new NothingNewWouldGoWithIt({ commonDir, registration }).ask();
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredWorktree,
    registrations_a_removal_takes,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::nested_worktree_reason_of_every_registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_one;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::LastLook;
use std::path::Path;

/// What:
///  Why a worktree whose own records could not all be copied stays,
///  naming the Git directory that still holds them.
/// Why:
///  The copy is the only thing left of those records once a removal deletes that directory,
///  so a copy that could not be made keeps the worktree,
///  and the person reads where the records still are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unsavedRecordsReason(admin, unsaved) // the sentence a kept worktree prints
/// ```
pub(super) fn unsaved_records_reason(
    admin: &Path,
    unsaved: &[String],
) -> String {
    return format!(
        "the unshown push failures and the unfinished pushes its own Git directory holds could not all be copied into a removal snapshot, so nothing is removed and they stay in {}: {}",
        admin.display(),
        unsaved.join(" ")
    );
}

/// What:
///  The sweep's own last look for one candidate:
///  the question what a removal deletes beside the files Git keeps.
/// Why:
///  A named type stands where a closure would capture the directory and the registration,
///  because this codebase keeps closures out of calls like this one
///  (`LastLook` in `worktree_remove.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NothingNewWouldGoWithIt implements LastLook { ask() { return nothingNewWouldGoWithIt(this.commonDir, this.one) } }
/// ```
pub(super) struct NothingNewWouldGoWithIt<'a> {
    /// Read the destination branch after the worktree's cleanliness check.
    pub(super) context: &'a crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    /// The common Git directory the removal works in.
    pub(super) common_dir: &'a Path,
    /// The registration the removal takes.
    pub(super) one: &'a RegisteredWorktree,
}

impl LastLook for NothingNewWouldGoWithIt<'_> {
    fn ask(&self) -> Result<(), String> {
        nothing_new_would_go_with_it(self.common_dir, self.one)?;
        return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing(
            self.context, self.common_dir, &self.one.worktree, &self.one.admin,
        );
    }
}

/// What:
///  Why nothing may be removed from the worktree `one` now,
///  or `Ok(())` when what a removal deletes beside the files Git keeps is still what the sweep read.
/// Why:
///  A removal deletes the worktree's own Git directory,
///  which holds the push failures nobody has seen and the pushes the service has not run,
///  and it deletes every worktree a registration names below it,
///  with that worktree's files and its own record.
///  Both can arrive while the sweep works:
///  the push service records a refused push at any moment,
///  and a command that adds a worktree inside this one is in the registrations only once it has finished.
///  The sweep asks this before it examines a candidate,
///  which answers early and keeps the expensive proof from starting,
///  and the removal asks it again in the window it destroys in,
///  which is what actually keeps them
///  (a cross-vendor review of the landed sweep,
///  round 208).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nothingNewWouldGoWithIt(place, registration) // throws the sentence a person reads
/// ```
pub(super) fn nothing_new_would_go_with_it(
    common_dir: &Path,
    one: &RegisteredWorktree,
) -> Result<(), String> {
    let unsaved: Vec<String> = snapshot_one(common_dir, one.admin.as_path());
    if !unsaved.is_empty() {
        return Err(unsaved_records_reason(
            one.admin.as_path(),
            unsaved.as_slice(),
        ));
    }
    let inside_now: Vec<RegisteredWorktree> = match registrations_a_removal_takes(
        common_dir,
        one.worktree.as_path(),
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Err(format!(
                "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
            ));
        }
    };
    if !inside_now.is_empty() {
        let named: Vec<&RegisteredWorktree> = inside_now.iter().collect();
        return Err(nested_worktree_reason_of_every_registration(
            named.as_slice(),
        ));
    }
    return Ok(());
}
