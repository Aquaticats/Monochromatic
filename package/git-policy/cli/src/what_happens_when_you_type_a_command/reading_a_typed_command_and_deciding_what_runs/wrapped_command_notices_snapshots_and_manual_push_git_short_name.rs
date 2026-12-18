//! What:
//!  The commit namer that abbreviates a commit the way Git does at display time.
//! Why:
//!  The notices ask a named type rather than a closure that borrows the Git context,
//!  the directory and the object directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class GitShortName implements CommitNamer { nameOf(commit) { return shortName(context, cwd, objects, undefined, commit); } }
//! ```

use std::path::Path;

use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

/// What:
///  Abbreviate each commit the way Git does at the moment the notices are shown.
/// Why:
///  The notices abbreviate each commit the way Git does at the moment they are shown;
///  the Git context,
///  the directory and the object directory are the state each question needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitShortName implements CommitNamer { nameOf(commit) { return shortName(context, cwd, objects, undefined, commit); } }
/// ```
pub(super) struct GitShortName<'a> {
    /// The Git program and the directories the question uses.
    pub(super) context: &'a GitContext,
    /// The directory the question is asked in.
    pub(super) cwd: &'a Path,
    /// The repository's object directory.
    pub(super) objects: &'a Path,
}

impl CommitNamer for GitShortName<'_> {
    fn name_of(
        &self,
        commit: &str,
    ) -> String {
        return short_name(self.context, self.cwd, self.objects, None, commit);
    }
}
