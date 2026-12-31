//! What:
//! The known locks read again immediately before each version directory is deleted,
//! and the one line this command says when that read keeps a version.
//! Why:
//! The cleanup reads every known lock once,
//! plans its deletions from that read,
//! and then deletes.
//! A lock written after that read,
//! or one whose row comes to name a version,
//! is not seen by it,
//! and the version it names is deleted;
//! that version is a working tool,
//! and the worktree that pinned it reinstalls at its next install.
//! Nothing in this crate signals that a lock changed,
//! so the read is taken rather than hung on a signal,
//! and it is taken at every deletion site through one function,
//! so no site can come to read a different list of files or ask a different question.
//! It reads the same known locks the plan was made from,
//! one file at a time,
//! and asks of each whether it names the version about to go.
//! A lock this read cannot read keeps the version it may name:
//! the first read refuses the run on that state,
//! and here the run has already deleted what it deleted,
//! so the safe answer is the one the rule is made of rather than a refusal.
//! A version a known lock already named when the plan was made is not this read's to keep:
//! the rule that read that name decided the deletion,
//! and for a tool this repository publishes that rule is the newest finished copy alone,
//! pinned or not
//! (`doc/decision/file-enforcer-rust-rewrite.md`,
//! lines 261 to 267,
//! and `the_names_that_stay`,
//! which keeps a locked version of every other tool).
//! A real run and a dry run ask the same question,
//! because a dry run's list is the promise a real run keeps.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-known-locks-read-again.ts
//! export function aKnownLockNamesThisNow(locks: KnownLocks, namedWhenThePlanWasMade: NamedByTheLocks, about: TheVersionADeletionWouldTake): boolean;
//! function theLineAboutAVersionALockNamesNow(directory: string, lock: string): string;
//! function theLineAboutALockThisRunCannotRead(directory: string, lock: string): string;
//! ```

/// Imports the borrowed paths a line is written about.
use std::path::Path;

/// Imports the locks this run named,
/// which is the list of files both reads walk.
use super::super::worktrees::KnownLocks;
/// Imports the hook a control poses a rewritten lock with,
/// which this read runs before it opens any lock.
/// Why:
/// the hook is a test's,
/// so this import is one too:
/// a real run has no write to make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test only: no import outside a test build
/// ```
#[cfg(test)]
use super::the_lock_a_control_rewrites_while_the_prune_runs::the_rewrite_a_control_armed_now;
/// Imports what the known locks named when the plan was made,
/// the order both reads walk those files in,
/// the question one lock's rows are asked,
/// and what one lock names.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    TheVersionADeletionWouldTake,
    the_locks_in_the_order_this_run_reads_them,
    what_a_locks_text_names,
    what_one_lock_names,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Whether a known lock names the version `about` names now,
/// asked once more immediately before the deletion,
/// with the answer the plan was made from.
/// Why:
/// A version a lock names by then stays,
/// because that version is a working tool the lock's own tree may run at any moment,
/// and the deletion would take it on the silence of a read that happened before the row existed.
/// A version a known lock already named when the plan was made does not stay:
/// that plan was decided by a rule that read the name,
/// and this read must not overrule the one rule of this repository's own tools.
/// The answer is `true` when the version stays,
/// and then this function has said the one line naming the lock that keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aKnownLockNamesThisNow(locks: KnownLocks, namedWhenThePlanWasMade: NamedByTheLocks, about: TheVersionADeletionWouldTake): boolean {
///   theRewriteAControlArmedNow();
///   if (namedWhenThePlanWasMade.names(about)) return false;
///   for (const [file, namedByTheCaller] of theLocksInTheOrderThisRunReadsThem(locks.discovered, locks.explicit)) {
///     let read;
///     try { read = whatOneLockNames(file, namedByTheCaller); } catch { say(theLineAboutALockThisRunCannotRead(about.path, file)); return true; }
///     if (read === undefined) continue;
///     if (read.names(about)) { say(theLineAboutAVersionALockNamesNow(about.path, file)); return true; }
///   }
///   return false;
/// }
/// ```
pub(super) fn a_known_lock_names_this_now(
    locks: &KnownLocks,
    named_when_the_plan_was_made: &NamedByTheLocks,
    about: &TheVersionADeletionWouldTake,
) -> bool {
    // What: the rewrite a control armed for this test thread, made before any lock is opened.
    // Why: a lock that gains a row between the two reads is the state this read exists for, and only a control
    //  can pose it; a real run makes no such write, so this does nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theRewriteAControlArmedNow();  // test only
    // ```
    #[cfg(test)]
    the_rewrite_a_control_armed_now();
    // What: whether a known lock already named this version when the plan was made.
    // Why: that deletion was decided by a rule that read the name, so this read has nothing to add about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namedWhenThePlanWasMade.names(about)) return false;
    // ```
    if named_when_the_plan_was_made.names(about) {
        return false;
    }
    // What: each known lock, in the order the plan's own read walked them.
    // Why: a second read that walked another order could answer about a different set of files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [file, namedByTheCaller] of theLocksInTheOrderThisRunReadsThem(locks.discovered, locks.explicit)) { ... }
    // ```
    for (file, named_by_the_caller) in
        the_locks_in_the_order_this_run_reads_them(&locks.discovered, &locks.explicit)
    {
        // What: what this one lock names now, or nothing for a lock another run moved on, or the refusal it earns.
        // Why: a lock that is gone names nothing, as it does in the plan's own read, and a lock that cannot be read
        //  keeps the version it may name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let read;
        // try { read = whatOneLockNames(file, namedByTheCaller); } catch { ... }
        // ```
        let named_now: NamedByTheLocks = match what_one_lock_names(file, named_by_the_caller) {
            Ok(Some(read)) => read,
            Ok(None) => continue,
            // What: a lock this run cannot read, which keeps the version it may name.
            // Why: the first read refuses the run on this state with the file, what is wrong with it and the remedy;
            //  an intermediate commit has already deleted versions, so a refusal here would be a failure after a
            //  deletion, and the safe answer is the one this rule is made of: keep what the lock may name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } catch {
            //   say(theLineAboutALockThisRunCannotRead(about.path, file));
            //   return true;
            // }
            // ```
            Err(_) => {
                crate::notices::say(&the_line_about_a_lock_this_run_cannot_read(
                    &about.path,
                    file,
                ));
                return true;
            }
        };
        // What: whether this lock names the version the site is about.
        // Why: one row naming it keeps it, and the line says which file that row stands in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (namedNow.names(about)) { say(theLineAboutAVersionALockNamesNow(about.path, file)); return true; }
        // ```
        if named_now.names(about) {
            crate::notices::say(&the_line_about_a_version_a_lock_names_now(
                &about.path,
                file,
            ));
            return true;
        }
    }
    for recorded in &locks.recorded {
        let parsed: NamedByTheLocks =
            match what_a_locks_text_names(&recorded.text, &recorded.file) {
                Ok(read) => read,
                Err(_) => {
                    crate::notices::say(&the_line_about_a_lock_this_run_cannot_read(
                        &about.path,
                        &recorded.file,
                    ));
                    return true;
                }
            };
        if parsed.names(about) {
            crate::notices::say(&the_line_about_a_version_a_lock_names_now(
                &about.path,
                &recorded.file,
            ));
            return true;
        }
    }
    // What: no known lock names this version now, so the deletion goes ahead.
    // Why: this is the answer the plan's own read gave, taken after the work that could have changed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// The line this command says about a version a known lock names now,
/// in the words a person reads before the deletion rather than after it.
/// Why:
/// A version kept without a word is a store that grows with nothing saying why,
/// and a person needs the lock that keeps it to know which tree still wants the version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAboutAVersionALockNamesNow(directory: string, lock: string): string {
///   return `chromapm: kept ${directory}: the known lock ${lock} names this version now, and no lock named it when this run planned the deletions, so a version a lock names by then stays`;
/// }
/// ```
pub(in crate::toolchain) fn the_line_about_a_version_a_lock_names_now(
    directory: &Path,
    lock: &Path,
) -> String {
    // What: the whole line, naming the version's directory and the lock that keeps it.
    // Why: the two paths are the whole answer a person acts on: which version stayed, and which lock asked for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `chromapm: kept ${directory}: ...`;
    // ```
    return format!(
        "chromapm: kept {}: the known lock {} names this version now, and no lock named it when this run planned \
         the deletions, so a version a lock names by then stays",
        shown_in_a_sentence(directory),
        shown_in_a_sentence(lock)
    );
}

/// What:
/// The line this command says about a version it keeps because a known lock cannot be read again.
/// Why:
/// The state that keeps a version has to be named where its reader meets it,
/// and the words about what is wrong with that lock are the first read's to say:
/// the next run reads that lock before it deletes anything and refuses with the file,
/// the state and the remedy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAboutALockThisRunCannotRead(directory: string, lock: string): string {
///   return `chromapm: kept ${directory}: the known lock ${lock} could not be read again before this deletion, and a lock that cannot be read keeps the version it may name; the next run reads that lock first and says what is wrong with it`;
/// }
/// ```
pub(in crate::toolchain) fn the_line_about_a_lock_this_run_cannot_read(
    directory: &Path,
    lock: &Path,
) -> String {
    // What: the whole line, naming the version's directory and the lock that could not be read.
    // Why: a person reads which version stayed and which lock keeps it, and where the words about that lock are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `chromapm: kept ${directory}: ...`;
    // ```
    return format!(
        "chromapm: kept {}: the known lock {} could not be read again before this deletion, and a lock that \
         cannot be read keeps the version it may name; the next run reads that lock first and says what is wrong \
         with it",
        shown_in_a_sentence(directory),
        shown_in_a_sentence(lock)
    );
}
