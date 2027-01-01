//! What:
//!  The looks at Git's `index.lock` and what each proves:
//!  the last look's proof (a holder proven alive,
//!  a PID number this process table does not have,
//!  or nothing),
//!  the two looks a command makes without waiting,
//!  and the sentences those looks are reported in.
//! Why:
//!  A merge that has nothing of itself in the checkout must not wait for a lock,
//!  and a merge about to apply must know who holds it,
//!  so both read the same proof the wait reads
//!  and a lock a gone process left is treated the same way by all three.
//!  The proof is one classification and one set of words,
//!  so a caller reads a lock through the mechanism the wait uses and never through its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const look = lookAtTheIndexLockOnce(realIndex); // 'free' | 'held' | { leftByAGoneProcess: pid }
//! ```

/// The place of the lock.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
/// The wait for a removal event on the lock's folder.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::Watch;
/// Whether a process's command name is Git's.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::git_command_name::names_git_command;
/// The bounded scan of open descriptors.
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
/// Evidence about the holder of a lock:
/// the two records a look reads,
/// and the words they are reported in.
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::{
    Evidence,
    Verdict,
    classify_index_lock,
    gather_with,
    host_pid_process,
};
/// The sentences a look reports the evidence in.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    blocker_words,
    dead_owner_diagnostic,
};
/// What came of a wait,
/// which a look also answers in when it does not wait.
use crate::waiting_your_turn_to_change_git_files::which_commands_write_the_index_and_what_came_of_a_wait::index_wait_outcome::IndexWait;
/// Writing the lines a person reads.
use std::io::Write;
/// `Path` is a borrowed filesystem path,
/// and not the owned `PathBuf`.
use std::path::Path;
/// `Duration` is a span of monotonic time,
/// and not a wall-clock `SystemTime`.
use std::time::Duration;

/// The sentence a merge's dead-owner line ends on:
/// nothing of the merge is in the checkout until that lock is gone,
/// and the lock is not that merge's failure,
/// because it is cleared on the proof the next clause states or the merge is saved on a side ref and exits 0.
const MERGE_CONSEQUENCE: &str = "the merge does not apply until that lock is gone";

/// The sentence a command's dead owner's line ends on when nothing else holds the lock:
/// the command clears it and goes on.
pub const CLEARS_A_DEAD_OWNERS_LOCK: &str = "the merge clears that lock when nothing else holds it and goes on; if anything else holds it, nothing was written by this step and the lock was left in place";

/// What the last look at the lock found.
pub(crate) enum Proof {
    /// A holder is proven alive.
    Alive(Evidence, i64, bool, Option<String>),
    /// The PID file names a process that is gone.
    Dead(i64),
    /// Nothing proves a holder alive or dead.
    Nothing(Option<Evidence>),
}

/// What the evidence for `real_index` proves now.
pub(crate) fn look_at(
    real_index: &Path,
    gather: &dyn Fn(&Path) -> std::io::Result<Option<Evidence>>,
) -> Proof {
    let Ok(Some(evidence)) = gather(real_index) else {
        return Proof::Nothing(None);
    };
    return match classify_index_lock(&evidence) {
        Verdict::ProvenAlive {
            pid,
            by_descriptor,
            command,
        } => Proof::Alive(evidence, pid, by_descriptor, command),
        Verdict::Dead(pid) => Proof::Dead(pid),
        Verdict::EvidenceFree => Proof::Nothing(Some(evidence)),
    };
}

/// The evidence of the host:
/// the Git lock PID file and the bounded scan of open descriptors.
pub(crate) fn gather_here(real_index: &Path) -> std::io::Result<Option<Evidence>> {
    return gather_with(
        real_index,
        host_pid_process,
        the_bounded_holder_scan_where_only_a_writer_counts,
    );
}

/// Write `bytes` to `out`,
/// then flush it only if the write succeeded;
/// the callers ignore the result,
/// because a closed terminal is not a reason to stop the command the person asked for.
pub(crate) fn write_then_flush<W: Write + ?Sized>(
    out: &mut W,
    bytes: &[u8],
) -> std::io::Result<()> {
    out.write_all(bytes)?;
    return out.flush();
}

/// What the one look at the index lock found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexLook = { kind: 'free' } | { kind: 'held-by-a-live-holder-other-than-git' } | { kind: 'held-by-a-live-git-command' } | { kind: 'held-by-an-unproven-holder' } | { kind: 'left-by-a-gone-process'; pid: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndexLook {
    /// Nobody holds it.
    Free,
    /// A live program that is not Git holds it:
    /// waiting gains nothing,
    /// so a merge with nothing of itself in the checkout leaves it to the next command.
    HeldByALiveHolderOtherThanGit,
    /// A live Git command holds it:
    /// a short hold of Git's own reads or writes can go in a moment,
    /// so a merge with nothing installed looks again within a short bound.
    HeldByALiveGitCommand,
    /// The lock still stands and nothing proved who holds it:
    /// the file may have gone and come back while the holder was read,
    /// or a Git may have closed its descriptor before renaming the file,
    /// so it gets the same single bounded look again as a live Git command.
    HeldByAnUnprovenHolder,
    /// The PID file names a process that no longer runs,
    /// so nothing will release it.
    LeftByAGoneProcess(
        /// The number the PID file holds.
        i64,
    ),
}

/// What:
///  The index lock,
/// looked at once and never waited for.
/// Why:
///  A merge that is saved on its record and its side ref has nothing of itself in the checkout,
/// so a lock cannot be in its way:
/// the next command finishes the merge once the lock is free.
/// Waiting cost every command (a `git rev-parse HEAD` included) the whole ceiling again for as long as the lock stood,
/// and a lock a killed Git left never goes by itself (finding 3 of the merge-and-pull audit of 2026-11-09).
/// The holder is classified exactly as the wait classifies it,
/// so a lock a gone process left is treated the same way by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = lookAtTheIndexLockOnce(realIndex); // 'free' | 'held-by-a-live-holder-other-than-git' | 'held-by-a-live-git-command' | 'held-by-an-unproven-holder' | { leftByAGoneProcess: pid }
/// ```
pub fn look_at_the_index_lock_once(real_index: &Path) -> IndexLook {
    return look_at_the_index_lock_once_with(real_index, &gather_here);
}

/// What:
///  `look_at_the_index_lock_once` with the evidence gatherer a control hands in.
/// Why:
///  The control of a lock that goes while its holder is read needs a gatherer that removes the lock and
///  answers as the production gatherer does when it finds none,
///  without racing a real file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = lookAtTheIndexLockOnceWith(realIndex, gather);
/// ```
pub(crate) fn look_at_the_index_lock_once_with(
    real_index: &Path,
    gather: &dyn Fn(&Path) -> std::io::Result<Option<Evidence>>,
) -> IndexLook {
    if std::fs::symlink_metadata(lock_path_of(real_index)).is_err() {
        return IndexLook::Free;
    }
    return match look_at(real_index, gather) {
        Proof::Dead(pid) => IndexLook::LeftByAGoneProcess(pid),
        // A holder whose command is Git's can release the lock in a moment, which the caller may look again for.
        Proof::Alive(_, _, _, Some(command)) if names_git_command(command.as_str()) => {
            IndexLook::HeldByALiveGitCommand
        }
        // A live holder that is not Git's is another program's command, and waiting on it gains nothing.
        Proof::Alive(..) => IndexLook::HeldByALiveHolderOtherThanGit,
        // Nothing proved a holder: the lock may have gone between the first metadata read and the gather, so the file is
        //  looked at once more; gone means free, and still there is the unproven holder the caller gives a bounded second look.
        Proof::Nothing(_) => {
            if std::fs::symlink_metadata(lock_path_of(real_index)).is_err() {
                IndexLook::Free
            } else {
                IndexLook::HeldByAnUnprovenHolder
            }
        }
    };
}

/// What:
///  The index lock after a live Git command or an unproven holder was given up to `bound` to release it,
///  watching the lock's folder so a release wakes the look at once.
/// Why:
///  A live Git command's own short lock holds `index.lock` for a few milliseconds,
///  and a saved merge that met it would otherwise be left for the next command with neither of two commands finishing it.
///  The wait is bounded by `bound`,
///  so a lock that stays leaves the merge for the next command as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = lookAtTheIndexLockAgainWithin(index, bound);
/// ```
pub(crate) fn look_at_the_index_lock_again_within(
    real_index: &Path,
    bound: Duration,
) -> IndexLook {
    return look_at_the_index_lock_again_within_watching(
        real_index,
        bound,
        &nothing_before_the_wait,
    );
}

/// What:
///  Does nothing before the wait blocks.
/// Why:
///  Production has no callback to run there,
///  and a named function keeps the closure rule satisfied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingBeforeTheWait = () => {};
/// ```
fn nothing_before_the_wait() {}

/// What:
///  `look_at_the_index_lock_again_within` with a callback run after the watch is set and the lock is still there,
///  before the wait blocks.
/// Why:
///  The control of a release during the wait removes the lock in that callback,
///  so the wait is woken by the removal event and not by the bound or by the host's timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const look = lookAtTheIndexLockAgainWithinWatching(index, bound, beforeWait);
/// ```
pub(crate) fn look_at_the_index_lock_again_within_watching(
    real_index: &Path,
    bound: Duration,
    before_wait: &dyn Fn(),
) -> IndexLook {
    let lock: std::path::PathBuf = lock_path_of(real_index);
    let lock_name: std::ffi::OsString = lock
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    // The watch comes before the look: a release between the two is then seen as an event.
    let watch: Option<Watch> = lock.parent().and_then(Watch::on);
    if !lock.exists() {
        return IndexLook::Free;
    }
    before_wait();
    match watch.as_ref() {
        Some(active) => {
            let _still_watching: bool = active.wait(bound, lock_name.as_os_str());
        }
        None => {
            std::thread::sleep(bound);
        }
    }
    return look_at_the_index_lock_once(real_index);
}

/// What:
///  The index lock before a merge's own apply,
/// looked at once and never waited for:
///  the dead owner whose lock the merge may clear is named,
///  a lock a holder proven alive holds ends the apply there,
///  and a lock nothing proves the owner of ends it there too.
/// Why:
///   Three owners are met here,
///  and none of them is waited for.
///  A number this process table does not have is what a killed Git leaves,
///  and no process here will release it,
///  so the lock is named and the merge clears it on the commit service's proof of disuse
///  (`remove_if_unowned`).
///  A holder proven alive is another program's command,
///  and the merge has an answer that needs no wait:
///  its commit is already made,
///  so the merge is saved on a side ref for the next command in the worktree to finish
///  (`SPEC.md`,
///  "Merges and commits never fail").
///  Waiting on another agent's command is what the owner forbids
///  (`SPEC.md`,
///  "Dozens of agents at once is normal operation"),
///  and a lock that stayed held for the whole ceiling reached the same save,
///  so the minute bought nothing a person asked for
///  (a cross-vendor audit of alpha.12,
///  "A merge waits for another agent's live index holder").
///  An owner nothing proves is the third case,
///  and it is waited for no more than the other two,
///  because it is exactly as likely to be another program's live command:
///  native Git keeps the whole index in `index.lock` through its hooks and editor with no descriptor open,
///  and writes no PID file unless `core.lockfilePid` is on,
///  so a person's own `git commit` at its editor and a killed Git leave the same evidence.
///  A merge that waited for that case would wait a minute for the commit of the person sitting at the machine.
///  The holder is classified exactly as the wait classifies it,
///  so a lock a gone process left is cleared on the same proof by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // 'not-held' | { ownerGone } | { heldBy: 'PID 42' }
/// lookAtTheIndexBeforeAMerge(gitDir.resolve('index'), stderr)
/// ```
pub fn look_at_the_index_before_a_merge<W: Write + ?Sized>(
    real_index: &Path,
    out: &mut W,
) -> IndexWait {
    let lock: std::path::PathBuf = lock_path_of(real_index);
    if std::fs::symlink_metadata(&lock).is_err() {
        return IndexWait::NotHeld;
    }
    return match look_at(real_index, &gather_here) {
        Proof::Dead(pid) => {
            let _noted = write_then_flush(
                out,
                dead_owner_diagnostic(
                    lock.as_path(),
                    pid,
                    MERGE_CONSEQUENCE,
                    CLEARS_A_DEAD_OWNERS_LOCK,
                )
                .as_bytes(),
            );
            IndexWait::OwnerGone(Duration::ZERO)
        }
        // A holder proven alive and an owner nothing proves are both another program's command until they let go, and the
        //  merge does not wait for either: it is saved on its side ref and the next command settles it.
        Proof::Alive(evidence, ..) | Proof::Nothing(Some(evidence)) => {
            IndexWait::HeldByAnotherCommand(blocker_words(&evidence))
        }
        Proof::Nothing(None) => {
            IndexWait::HeldByAnotherCommand(String::from("a program whose owner could not be read"))
        }
    };
}
