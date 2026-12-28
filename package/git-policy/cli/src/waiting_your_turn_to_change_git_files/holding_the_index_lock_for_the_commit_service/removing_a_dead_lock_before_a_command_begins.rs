//! What:
//!  The one look a forwarded command takes at an `index.lock` that stands before it begins:
//!  a lock that holds no whole index and passes the commit service's proof of disuse is removed and the person is told,
//!  and every other lock is left for the command to wait on or for Git to refuse.
//! Why:
//!  On 2026-12-24 one empty `index.lock` with no Git lock PID file stood in a checkout for four minutes:
//!  every `git merge` saved itself and waited for it,
//!  a `git add` ended with Git's "Unable to create",
//!  and the first `git commit` removed it at its first look (issue 7289).
//!  The proof is `service_index_unheld_removal.rs`,
//!  so a command and a commit judge one lock the same way.
//!  It is asked once,
//!  where the command begins,
//!  and never in a wait's loop,
//!  because it reads every process's open files (issue 6424).
//!  A command removes only when it stands in the computer's first process namespace and first user namespace,
//!  where its scan can read every process this account may read.
//!  In a process namespace of its own it lists only its own processes,
//!  and from a user namespace of its own the kernel refuses it the open files of a process outside
//!  (`cap_ptrace_access_check` in `security/commoncap.c` asks for the same user namespace,
//!  or the capability in the other one),
//!  so a Git outside that holds the lock would be read as absent.
//!  An empty `index.lock` is what a live Git holds from its first moment until it writes,
//!  so there the lock stays
//!  (the decision of 2026-12-24 on issue 7289).
//!  The commit service's own removal does not ask this.
//!  A merge that meets such a lock later,
//!  at its own look or while it finishes,
//!  removes it through the same function,
//!  so every removal is told and none is silent.
//!  That later look is asked in every namespace,
//!  as the commit service's is.
//!  No reclaimer is chosen with the claim chain (`choosing_one_reclaimer_of_a_stale_lock.rs`):
//!  that chain is named from a service's marker,
//!  and a lock that carries one is not judged here.
//!  Two that judge one lock together may both pass the last look;
//!  one rename takes the judged file and the other finds the name gone or holds another file,
//!  which it puts back when the name is free and never writes over a third lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removeADeadLockInTheWay(index, stderr) // first process and user namespace? removeIfUnowned, and tell the person when it removed
//! ```

/// Import the real filesystem steps of the index lock.
/// What:
///     `SYSTEM` is the constant record of the functions that touch the lock in a released program
///     (link,
///     unlink,
///     scan and so on);
///     a test hands in a record of its own.
/// Why:
///     The proof takes the record as an argument,
///     and a command wants the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SYSTEM } from './putting_the_marked_file_in_place_as_the_lock';
/// ```
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
/// Import the commit service's removal of a lock nothing holds.
/// What:
///     `Unheld` says what came of the look (removed,
///     changed or kept).
/// Why:
///     Only a removal is told to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Unheld } from './service_index_unheld_removal';
/// ```
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::Unheld;
/// Import the name of an index's lock.
/// What:
///     `lock_path_of` answers the lock file Git makes beside one index.
/// Why:
///     An index may have a name of its own,
///     so the lock's name is asked and not written here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockPathOf } from './the_names_of_the_index_lock';
/// ```
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
/// Import the proof and the removal.
/// What:
///     `remove_if_unowned` removes a lock empty or not a whole index only when no living record or live Git using this index stands behind it.
/// Why:
///     This is the proof a landing commit asks,
///     so there is no second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeIfUnowned } from './service_index_unheld_removal';
/// ```
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::remove_if_unowned;
/// Import the words that tell the person about a removal.
/// What:
///     `told_words` turns the proof into one line.
/// Why:
///     A command and a commit say the same words about the same removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { toldWords } from './service_index_unheld_removal';
/// ```
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::told_words;
/// Import the scan for processes that hold a file open.
/// What:
///     `the_bounded_holder_scan_where_only_a_writer_counts` reads the open files of every readable process,
///     and gives up at a time limit.
/// Why:
///     The proof needs to know that nothing holds the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theBoundedHolderScan } from './index_lock_evidence';
/// ```
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
/// Import the readings of where this process's process namespace and user namespace stand.
/// What:
///     `process_namespace_standing` and `user_namespace_standing` each answer `First`,
///     `Another` or `Unreadable`,
///     the three values of the type `NamespaceStanding`.
/// Why:
///     The commit service already asks both before it removes a folder,
///     so a command asks the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processNamespaceStanding, userNamespaceStanding, type NamespaceStanding } from './which_namespaces_this_process_stands_in';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::which_namespaces_this_process_stands_in::{
    NamespaceStanding,
    process_namespace_standing,
    user_namespace_standing,
};
/// Import the one read of a test-only switch.
/// What:
///     `test_only_switches` answers an environment variable in a build made for tests,
///     and nothing in a released build.
/// Why:
///     The tests of the built program run inside containers,
///     which are not the first process namespace,
///     so they name a process table of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './test_only_switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
/// Import the trait that gives a value its writing methods.
/// What:
///     `Write` is what lets `write_all` be called on the output handed in.
/// Why:
///     The removal is told on the command's standard error,
///     or on a buffer a test reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// Import the owned form of a file path.
/// What:
///     `PathBuf` owns its text,
///     and `Path` is its borrowed sibling.
/// Why:
///     The process table's path comes from a switch or a constant and is kept while it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a `string`, so there is nothing to import
/// ```
use std::path::PathBuf;
/// Import the borrowed form of a file path.
/// What:
///     `Path` is a path somebody else owns;
///     `PathBuf` is its owning sibling.
/// Why:
///     The index path is only read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a `string`, so there is nothing to import
/// ```
use std::path::Path;

/// What:
///     The name of the switch with which a test names the process table whose `self/ns/pid` and `self/ns/user` links
///     say where a command stands.
///     `&str` is a borrowed text,
///     where `String` would own one.
/// Why:
///     A test reaches every answer with a folder it wrote,
///     while the scan of open files stays the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROCESS_TABLE_SWITCH = 'CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE';
/// ```
const PROCESS_TABLE_SWITCH: &str = "CLI_GIT_TEST_ONLY_COMMAND_PROCESS_TABLE";

/// What:
///     Removes the `index.lock` of `real_index` when the commit service's proof says nothing uses it,
///     writes the line that says what became of it to `out`,
///     and answers whether the lock is gone.
///     `<W: Write + ?Sized>` takes any writer,
///     also one known only by its trait (`dyn Write`).
/// Why:
///     The merge's own look and the recovery of an interrupted merge removed such a lock without a word,
///     after a line that said the merge does not apply until the lock is gone.
///     With one function no caller can remove and stay silent.
///     A lock another step took meanwhile is gone too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeADeadLockAndSaySo(realIndex: string, out: Writable): boolean
/// ```
pub(crate) fn remove_a_dead_lock_and_say_so<W: Write + ?Sized>(
    real_index: &Path,
    out: &mut W,
) -> bool {
    let lock: PathBuf = lock_path_of(real_index);
    // What:     `&SYSTEM` and `&the_bounded_holder_scan_where_only_a_writer_counts` lend the real steps and the real scan (`&` borrows).
    //           `match` runs the one arm whose variant came back, and names the proof a removal carries.
    // Why:      A removed lock is worth a line; a kept one is the waiting code's to talk about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = removeIfUnowned(SYSTEM, realIndex, theBoundedHolderScan);
    // if (outcome.kind === 'removed') { out.write(toldWords(outcome.proof)); return true; }
    // ```
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        real_index,
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    return match outcome {
        // What:     `let _noted =` keeps and drops the `Result` of the write; `.as_bytes()` views the text as bytes.
        // Why:      A closed standard error must not fail a command whose lock is already gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { out.write(toldWords(proof)); } catch {}
        // ```
        Unheld::Removed(proof) => {
            let _noted = out.write_all(told_words(&proof).as_bytes());
            true
        }
        Unheld::Changed => {
            // Another step may have removed the very lock this command judged, and then the command goes on.
            let gone: bool = std::fs::symlink_metadata(lock.as_path()).is_err();
            if gone {
                let line: String = format!(
                    "monochromatic-git-policy-cli: another step removed the index lock {}; the command goes on.\n",
                    lock.display()
                );
                let _noted = out.write_all(line.as_bytes());
            }
            gone
        }
        Unheld::Kept => false,
    };
}

/// What:
///     Removes the `index.lock` of `real_index` when the commit service's proof says nothing uses it,
///     and writes the line that says so to `out`.
/// Why:
///     A command about to wait for the lock,
///     or to hand it to a Git that would refuse,
///     goes on instead.
///     No lock,
///     a lock with a whole index in it,
///     a PID file beside it,
///     a lock a process holds open and a command outside the first process namespace or the first user namespace all change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeADeadLockInTheWay(realIndex: string, out: Writable): void
/// ```
pub(crate) fn remove_a_dead_lock_in_the_way(
    real_index: &Path,
    out: &mut dyn Write,
) {
    // What:     `lock_path_of` names the lock of this very index, and `symlink_metadata` asks for the entry itself.
    // Why:      Without a lock there is nothing to judge and nothing to say:
    //           a lock another step removed is told only when it stood here first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = lockPathOf(realIndex); if (!existsSync(lock)) return;
    // ```
    let lock: PathBuf = lock_path_of(real_index);
    if std::fs::symlink_metadata(lock.as_path()).is_err() {
        return;
    }
    // What:     The process table is the switch's folder in a test build, and `/proc` otherwise.
    //           `match` on `Some` (a value) or `None` (nothing); `PathBuf::from` makes an owned path.
    // Why:      Only the questions about the namespaces are read there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = testOnlySwitches.value(PROCESS_TABLE_SWITCH) ?? '/proc';
    // ```
    let table: PathBuf = match test_only_switches::value(PROCESS_TABLE_SWITCH) {
        Some(named) => PathBuf::from(named),
        None => PathBuf::from("/proc"),
    };
    // What:     `table.as_path()` lends the owned path; `!=` compares two values of `NamespaceStanding`,
    //           and `||` refuses when either differs.
    // Why:      Before the scan: another namespace of either kind, or an unreadable answer, proves nothing about who
    //           holds the lock. In a process namespace of its own the Gits outside are not listed; from a user namespace
    //           of its own they are listed and their open files are refused, so the scan would count no holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (processNamespaceStanding(table) !== 'first' || userNamespaceStanding(table) !== 'first') return;
    // ```
    if process_namespace_standing(table.as_path()) != NamespaceStanding::First
        || user_namespace_standing(table.as_path()) != NamespaceStanding::First
    {
        return;
    }
    // Why:      The answer is dropped, because a lock that stays is the waiting code's to talk about.
    let _gone: bool = remove_a_dead_lock_and_say_so(real_index, out);
}
