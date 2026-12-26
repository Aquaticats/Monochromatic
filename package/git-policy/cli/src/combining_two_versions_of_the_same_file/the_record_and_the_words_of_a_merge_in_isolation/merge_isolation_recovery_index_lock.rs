//! What:
//!  Whether the recovery of an interrupted merge may write the index now:
//!  the wait a merge that has part of itself in the checkout makes,
//!  the one look a merge that has nothing there makes,
//!  and the clearing of a lock a process that no longer runs left.
//! Why:
//!  `git update-index` takes `index.lock` and dies when another program holds it,
//! so the decision that reads the lock
//!  and the decision that writes are the same decision;
//!  it lives in a file of its own so the steps that write the index stay under the package's line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mayWrite = (gitDir, installedBefore, stderr) => installedBefore ? mayInstall(wait(gitDir)) : !lockStands(gitDir);
//! ```

use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::{
    remove_if_unowned,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Unheld;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_while_finishing_a_merge;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::the_bounded_holder_scan_where_only_a_writer_counts;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    THE_ENDING_SAYS_IT,
    dead_owner_diagnostic,
};
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::{
    CLEARS_A_DEAD_OWNERS_LOCK,
    IndexLook,
    look_at_the_index_lock_once,
};
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
use std::io::Write;
use std::path::Path;

/// What:
///  Whether the recovery may write the index of `git_dir` now,
///  clearing a lock a process that no longer runs left.
/// Why:
///   A merge that finished part of its own checkout must finish it before anything reads the checkout,
/// so it waits
///  for the index lock,
/// bounded and naming it.
/// A merge with nothing of itself in the checkout has nothing to wait for:
/// it is kept on its record and its side ref,
/// and the next command finishes it once the lock is free.
/// Waiting cost every command,
/// a `git rev-parse HEAD` included,
/// the whole ceiling again for as long as the lock stood
///  (finding 3 of the merge-and-pull audit of 2026-11-09).
///  A lock a gone process left is released by nobody,
/// so it is cleared on the commit service's proof of disuse,
/// exactly
///  as the merge's own path clears it,
/// and the merge goes on rather than every command exiting 2 until the person
///  deletes the file (finding 4 of the same audit).
/// A lock that proof does not cover stays where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayWrite = (gitDir, installedBefore, stderr) => installedBefore ? mayInstall(gitDir, wait(gitDir, stderr)) : lockOfANothingInstalledMergeStands(gitDir, stderr) === false;
/// ```
pub fn may_write<W: Write + ?Sized>(
    git_dir: &Path,
    installed_before: bool,
    out: &mut W,
) -> bool {
    let index: std::path::PathBuf = git_dir.join("index");
    return match installed_before {
        true => may_install(
            git_dir,
            wait_for_index_release_while_finishing_a_merge(index.as_path(), out),
        ),
        false => !the_lock_of_a_merge_that_installed_nothing_stands_in_the_way(
            git_dir,
            index.as_path(),
            out,
        ),
    };
}

/// What:
///  Whether the merge may be written after this wait for the index lock.
/// Why:
///   A wait that ended with the lock still held by a program that lives means the index cannot be written,
/// and trying would fail with Git's own sentence in place of the record;
/// leaving the record and writing nothing is safe,
/// because the recovery is idempotent.
/// A wait that ended on a lock a gone process left is answered by clearing it.
///  The steps that write the index for a carry,
/// a clear and a putting back ask this same question
///  (`merge_isolation_carry_writes.rs`),
/// so the line a wait prints about such a lock is one every path that prints it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayInstall = (gitDir, waited) => waited.kind === 'not-held' || waited.kind === 'released' || (waited.kind === 'owner-gone' && clearTheLockAGoneOwnerLeft(gitDir));
/// ```
pub fn may_install(
    git_dir: &Path,
    waited: IndexWait,
) -> bool {
    return match waited {
        IndexWait::NotHeld | IndexWait::Released(_) => true,
        IndexWait::GaveUp(_) | IndexWait::HeldByAnotherCommand(_) => false,
        IndexWait::OwnerGone(_) => clear_the_lock_a_gone_owner_left(git_dir),
    };
}

/// What:
///  Whether the index lock stands in the way of a merge that has nothing of itself in the checkout,
///  clearing it when a process that no longer runs left it.
/// Why:
///  Nothing of such a merge is installed,
/// so a lock cannot be in its way,
/// and a lock a gone process left is cleared on the commit service's proof of disuse.
/// The line that says so is the wait's own,
/// so a person who removes such a lock by hand learns nothing they did not already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = (gitDir, index, stderr) => match (lookAtTheIndexLockOnce(index)) {
///   case 'free': return false;
///   case 'left-by-a-gone-process': stderr.write(deadOwnerDiagnostic(...)); return !clearTheLockAGoneOwnerLeft(gitDir);
///   case 'held': return true;
/// };
/// ```
fn the_lock_of_a_merge_that_installed_nothing_stands_in_the_way<W: Write + ?Sized>(
    git_dir: &Path,
    index: &Path,
    out: &mut W,
) -> bool {
    return match look_at_the_index_lock_once(index) {
        IndexLook::Free => false,
        IndexLook::LeftByAGoneProcess(pid) => {
            // This path clears the lock next, so its ending states that and the line does not first say the merge waits.
            let _noted = out.write_all(
                dead_owner_diagnostic(
                    crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of(index).as_path(),
                    pid,
                    THE_ENDING_SAYS_IT,
                    CLEARS_A_DEAD_OWNERS_LOCK,
                )
                .as_bytes(),
            );
            !clear_the_lock_a_gone_owner_left(git_dir)
        }
        IndexLook::Held => true,
    };
}

/// What:
///  Whether the index lock a process that no longer runs left is gone now.
/// Why:
///   The merge's own path and the recovery of an interrupted merge clear such a lock on one proof,
/// so neither can drift from the other's conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cleared = (gitDir) => removeIfUnowned(gitDir) === 'removed' || (changed && !exists(gitDir + '/index.lock'));
/// ```
fn clear_the_lock_a_gone_owner_left(git_dir: &Path) -> bool {
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        git_dir.join("index").as_path(),
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    return matches!(outcome, Unheld::Removed(_))
        || (matches!(outcome, Unheld::Changed)
            && std::fs::symlink_metadata(git_dir.join("index.lock").as_path()).is_err());
}
