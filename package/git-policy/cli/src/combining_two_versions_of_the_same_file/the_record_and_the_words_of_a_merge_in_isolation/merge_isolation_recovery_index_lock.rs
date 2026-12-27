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
//! const mayWrite = (gitDir, installedBefore, stderr) => installedBefore ? mayInstall(wait(gitDir)) : !lockStands(gitDir + '/index');
//! ```

use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::removing_a_dead_lock_before_a_command_begins::remove_a_dead_lock_and_say_so;
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_holder_wait::wait_for_index_release_while_finishing_a_merge;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    THE_ENDING_SAYS_IT,
    dead_owner_diagnostic,
};
use crate::waiting_your_turn_to_change_git_files::looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go::index_lock_looks::{
    CLEARS_A_DEAD_OWNERS_LOCK,
    IndexLook,
    look_at_the_index_lock_again_within,
    look_at_the_index_lock_once,
};
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// How long a live Git command has to release the index lock before a saved merge is left for the next command.
/// Why:
///  The measured holds of Git's own short commands in this repository were 15 to 100 ms (2026-11-03,
///  measured beside `POLL_PAUSE` in `watching_the_lock_folder.rs`),
///  so this bound covers one such hold and is still a short bound a lock that stays ends at.
pub const LIVE_GIT_LOCK_LOOK_AGAIN_BOUND: Duration = Duration::from_millis(100);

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
/// const mayWrite = (gitDir, installedBefore, stderr) => installedBefore ? mayInstall(gitDir, wait(gitDir, stderr)) : lockOfANothingInstalledMergeStands(gitDir + '/index', stderr) === false;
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
            out,
        ),
        false => {
            !the_lock_of_a_merge_that_installed_nothing_stands_in_the_way(index.as_path(), out)
        }
    };
}

/// What:
///  Whether the merge may be written after this wait for the index lock.
/// Why:
///   A wait that ended with the lock still held by a program that lives means the index cannot be written,
/// and trying would fail with Git's own sentence in place of the record;
/// leaving the record and writing nothing is safe,
/// because the recovery is idempotent.
/// A wait that ended on a lock a gone process left is answered by clearing it and saying so to `out`.
///  The steps that write the index for a carry,
/// a clear and a putting back ask this same question
///  (`merge_isolation_carry_writes.rs`),
/// so the line a wait prints about such a lock is one every path that prints it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayInstall = (gitDir, waited, stderr) => waited.kind === 'not-held' || waited.kind === 'released' || (waited.kind === 'owner-gone' && removeADeadLockAndSaySo(gitDir + '/index', stderr));
/// ```
pub fn may_install<W: Write + ?Sized>(
    git_dir: &Path,
    waited: IndexWait,
    out: &mut W,
) -> bool {
    return match waited {
        IndexWait::NotHeld | IndexWait::Released(_) => true,
        IndexWait::GaveUp(_) | IndexWait::HeldByAnotherCommand(_) => false,
        IndexWait::OwnerGone(_) => {
            remove_a_dead_lock_and_say_so(git_dir.join("index").as_path(), out)
        }
    };
}

/// What:
///  Tell the person the lock a gone process left is cleared and clear it,
///  and answer whether it still stands.
/// Why:
///  Both the first look and the one bounded second look meet a dead owner's lock the same way,
///  so the line and the removal live here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cleared = (index, pid, stderr) => { stderr.write(deadOwnerDiagnostic(...)); return !removeADeadLockAndSaySo(index, stderr); };
/// ```
fn clear_the_lock_a_gone_process_left<W: Write + ?Sized>(
    index: &Path,
    pid: i64,
    out: &mut W,
) -> bool {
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
    return !remove_a_dead_lock_and_say_so(index, out);
}

/// What:
///  Whether the index may be written again after `git update-index --index-info` failed on a lock,
///  giving a live Git command or an unproven holder one bounded second look and clearing a dead owner's lock.
/// Why:
///  `git update-index` takes `index.lock` after the merge already looked at it,
///  so a brief live Git lock that appeared in between must get the same second look a saved merge gives one before its
///  look;
///  a lock that stays leaves the saved merge whole for the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayWriteAgain = (gitDir, stderr) => !theLockOfAMergeThatInstalledNothingStandsInTheWay(join(gitDir, 'index'), stderr);
/// ```
pub(crate) fn may_write_after_a_refused_update<W: Write + ?Sized>(
    git_dir: &Path,
    out: &mut W,
) -> bool {
    return !the_lock_of_a_merge_that_installed_nothing_stands_in_the_way(
        git_dir.join("index").as_path(),
        out,
    );
}

/// What:
///  Whether the index lock stands in the way of a merge that has nothing of itself in the checkout,
///  clearing it when a process that no longer runs left it.
/// Why:
///  Nothing of such a merge is installed,
/// so a lock cannot be in its way,
/// and a lock a gone process left is cleared on the commit service's proof of disuse.
/// A live Git command's lock,
///  or one whose holder nothing proved while the file still stands,
/// is given the one bounded second look before the merge is left for the next command;
/// a live holder that is not Git's still leaves it at once.
/// The first line names the lock and what clears it,
/// and the removal says that it is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = (index, stderr) => { const look = lookAtTheIndexLockOnce(index); if (look.kind === 'free') return false; if (look.kind === 'left-by-a-gone-process') return clearTheLockAGoneProcessLeft(index, look.pid, stderr); if (look.kind === 'held-by-a-live-holder-other-than-git') return true; const again = lookAtTheIndexLockAgainWithin(index, LIVE_GIT_LOCK_LOOK_AGAIN_BOUND); return again.kind === 'free' ? false : again.kind === 'left-by-a-gone-process' ? clearTheLockAGoneProcessLeft(index, again.pid, stderr) : true; };
/// ```
fn the_lock_of_a_merge_that_installed_nothing_stands_in_the_way<W: Write + ?Sized>(
    index: &Path,
    out: &mut W,
) -> bool {
    let looked: IndexLook = look_at_the_index_lock_once(index);
    return match looked {
        IndexLook::Free => false,
        IndexLook::LeftByAGoneProcess(pid) => clear_the_lock_a_gone_process_left(index, pid, out),
        IndexLook::HeldByALiveHolderOtherThanGit => true,
        IndexLook::HeldByALiveGitCommand | IndexLook::HeldByAnUnprovenHolder => {
            if reach_transaction_phase(Phase::MergeRecoveryLockSeen, None).is_err() {
                return true;
            }
            return match look_at_the_index_lock_again_within(index, LIVE_GIT_LOCK_LOOK_AGAIN_BOUND)
            {
                IndexLook::Free => false,
                IndexLook::LeftByAGoneProcess(pid) => {
                    clear_the_lock_a_gone_process_left(index, pid, out)
                }
                IndexLook::HeldByALiveHolderOtherThanGit
                | IndexLook::HeldByALiveGitCommand
                | IndexLook::HeldByAnUnprovenHolder => true,
            };
        }
    };
}
