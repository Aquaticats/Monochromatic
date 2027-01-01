//! What:
//!  The failure notices one command shows from its worktree's notice folders:
//!  its own worktree's records,
//!  and the records of removed worktrees.
//! Why:
//!  A command shows both folders through one question whether any record exists,
//!  and a record whose commit a remote-tracking reference already contains ends without a word;
//!  the two folder reads and the remote question sit here,
//!  where the names of the notice folder live.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notices = pushNoticesFor(gitDir, commonDir, abbreviate, remote);
//! ```

use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::RemoteRecord;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::ORPHAN_NOTICE_DIRECTORY;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::orphaned_push_failures;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures_for;
use std::path::Path;

/// What:
///  The failures the service recorded since one was last shown,
/// except a record whose commit a remote-tracking reference already contains.
/// Why:
///   Each comes with what removes it once its words are out,
/// and when nothing failed the check is two directory reads and asks Git nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushNoticesFor(gitDir, commonDir, abbreviate, remote) // take the notices
/// ```
pub(crate) fn push_notices_for(
    git_dir: &Path,
    common_dir: &Path,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
) -> Vec<Notice> {
    let own: bool = notice_directory(git_dir).is_dir();
    let orphaned: bool = common_dir.join(ORPHAN_NOTICE_DIRECTORY).is_dir();
    if !own && !orphaned {
        return Vec::new();
    }
    let mut notices: Vec<Notice> = push_failures_for(git_dir, None, abbreviate, remote);
    notices.extend(orphaned_push_failures(common_dir, abbreviate, remote));
    return notices;
}
