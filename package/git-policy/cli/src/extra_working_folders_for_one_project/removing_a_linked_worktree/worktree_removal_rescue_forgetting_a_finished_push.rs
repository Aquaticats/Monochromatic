//! What:
//!  Removes one push's saved record from the snapshot of its removed worktree,
//!  and the snapshot itself once it holds nothing else.
//! Why:
//!  A push that arrived after its worktree was removed is no unfinished push to report,
//!  and the service that ran it clears its copy before it ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! forgetSnapshotOfAFinishedPush(gitDir, pushId);
//! ```

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::{
    GIT_DIR_FILE,
    SNAPSHOT_DIRECTORY,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue_removal_state::named_git_dir;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_snapshot_promotion::{
    NOTICES,
    WORK,
    files_of,
    name_of,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    id_of_entry,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Removes one push's saved record from the snapshot of its removed worktree,
///  and the snapshot itself once it holds nothing else.
/// Why:
///  A push that arrived after its worktree was removed is no unfinished push to report,
///  and the service that ran it clears its copy before it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forget_snapshot_of_a_finished_push(gitDir, pushId);
/// ```
pub(crate) fn forget_snapshot_of_a_finished_push(
    git_dir: &Path,
    push_id: &str,
) {
    // What: The common Git directory under which a linked worktree's snapshot lives.
    // Why:  its snapshot holds the copy this push's service clears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktrees = gitDir.parent(); if (worktrees?.name !== 'worktrees') return; const common = worktrees.parent();
    // ```
    let Some(worktrees) = git_dir.parent() else {
        return;
    };
    if worktrees.file_name() != Some(OsStr::new("worktrees")) {
        return;
    }
    let Some(common_dir) = worktrees.parent() else {
        return;
    };
    let Ok(listing) = std::fs::read_dir(common_dir.join(SNAPSHOT_DIRECTORY)) else {
        return;
    };
    for entry in listing.flatten() {
        let snapshot: PathBuf = entry.path();
        let Ok(recorded) = read_plain_file(snapshot.join(GIT_DIR_FILE).as_path(), SMALL_FILE_LIMIT)
        else {
            continue;
        };
        let Ok(named) = String::from_utf8(recorded) else {
            continue;
        };
        if named_git_dir(named.as_str()).as_deref() != Some(git_dir) {
            continue;
        }
        let work: PathBuf = snapshot.join(WORK);
        for path in files_of(work.as_path()) {
            let name: String = name_of(path.as_path());
            let prefix: String = format!("{CLAIMED}-");
            let Some(claim) = name.strip_prefix(prefix.as_str()) else {
                continue;
            };
            if id_of_entry(claim) != push_id {
                continue;
            }
            let _removed = std::fs::remove_file(path.as_path());
        }
        if files_of(work.as_path()).is_empty()
            && files_of(snapshot.join(NOTICES).as_path()).is_empty()
        {
            let _removed = std::fs::remove_dir_all(snapshot.as_path());
        }
    }
}
