//! What:
//! The record of the locks this tool has read or written,
//! as the runs that leave a machine-wide lock write it,
//! and the sentence a run says when that record does not name the lock it left.
//! Why:
//! A checkout reads a machine-wide lock that is not there as a lock that names nothing,
//! and removes what only that lock asks for;
//! the runs that know the lock was there are the run that wrote it and the removal step that read it,
//! so both write one line in the account's record and neither may report success when it could not.
//! Which lock is the machine-wide one depends on the scope:
//! a checkout reads the other scope's lock,
//! and the machine-wide scope reads its own.
//! A caller imports from `worktrees` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const theMachineWideLockOf = (scope: Scope): string | undefined => scope.kind === 'global' ? scope.lockFile : scope.otherScopeLock
//! const recordTheRead = (scope: Scope, writing: boolean, command: string): string | undefined => ...
//! const recordTheWrite = (scope: Scope, command: string): string | undefined => ...
//! const recordTheLockLeft = (scope: Scope, command: string): void => ...  // throws
//! ```

/// Imports what a run reads to know whether a lock is at a path:
/// the file-system module
/// and the type a lock's path is named by.
use std::{
    fs,
    path::PathBuf,
};

/// Imports `ToolchainError` from `super::super::error`,
/// which the sentence about a record this run could not write is carried in.
use super::super::error::ToolchainError;
/// Imports the two scopes a run works in,
/// because which lock is the machine-wide one depends on the scope's kind.
use super::super::scope::{
    Scope,
    ScopeKind,
};
/// Imports the sentence a repair prints after a person has mended the record by hand,
/// which names the command that records the machine-wide lock once more.
use super::super::the_command_a_remedy_prints::the_steps_after_the_record_is_mended;
/// Imports the record of the locks this tool has read or written.
use super::the_locks_this_tool_has_read::record;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The machine-wide lock this scope's runs judge installs by:
/// a checkout's `other_scope_lock`,
/// and the machine-wide scope's own lock file.
/// Why:
/// A removal step in a checkout reads the lock the machine-wide scope writes,
/// and a removal step of the machine-wide scope reads that same file as its own;
/// both are runs that read the machine-wide lock,
/// and the decision covers an account after either has run
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "How `chromapm` closes the state of a mounted config folder that is away").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMachineWideLockOf = (scope: Scope): string | undefined => scope.kind === 'global' ? scope.lockFile : scope.otherScopeLock;
/// ```
fn the_machine_wide_lock_of(scope: &Scope) -> Option<&PathBuf> {
    // What: the machine-wide scope's own lock, which is the file a checkout reads as the other scope's.
    // Why: the two scopes write one file at one path, so a run of either that read it names the same lock in the record.
    if scope.kind == ScopeKind::Global {
        return Some(&scope.lock_file);
    }
    // What: the machine-wide lock a checkout reads, or nothing for a scope that names none.
    // Why: a checkout's `other_scope_lock` is that path, and a scope without one has no machine-wide lock to record.
    return scope.other_scope_lock.as_ref();
}

/// What:
/// Records that this run read the scope's machine-wide lock,
/// and answers the line a person needs when it could not.
/// Why:
/// Only a run that read the lock can say a lock was there,
/// and the run that removes is the run that reads it,
/// so the record is written where the read happens.
/// A dry run and a read-only verb write nothing,
/// and the caller that knows which of those it is passes the answer in,
/// with the command that run was:
/// the sentence it prints names that command after the mend it asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheRead = (scope: Scope, writing: boolean, command: string): string | undefined => { const lock = theMachineWideLockOf(scope); if (!lock || !writing) return undefined; if (!symlinkMetadataOk(lock)) return undefined; try { readFileSync(lock) } catch { return undefined; } return record(scope.stateDir, lock, command); }
/// ```
pub fn record_that_this_run_read_the_machine_wide_lock(
    scope: &Scope,
    writing: bool,
    command: &str,
) -> Option<String> {
    let lock: &PathBuf = the_machine_wide_lock_of(scope)?;
    if !writing {
        return None;
    }
    // What: whether the path is there at all, without following a link.
    // Why: a lock that is not there is the state the rule above judges, and a link is the reader's to name.
    if fs::symlink_metadata(lock).is_err() {
        return None;
    }
    // What: whether this run can read the lock's bytes now, which is what "read" means for a record line.
    // Why: a record that said "a lock was read here" about a path this run could not read would keep every install for
    //  ever on evidence no run ever had.
    if fs::read(lock).is_err() {
        return None;
    }
    return record(&scope.state_dir, lock, command);
}

/// What:
/// Records that this run wrote the scope's own machine-wide lock,
/// and answers the line a person needs when it could not.
/// Why:
/// `chromapm install --global` publishes the machine-wide lock,
/// and it is the one run that learns where the lock is before the folder that holds it stops being reachable.
/// A later run in a checkout reads a lock that is not there as a lock that names nothing,
/// and removes what only that lock asks for,
/// unless the record names a lock at or below the folder the lock's absence left;
/// so without this line an account whose config folder stands on a file system that is away keeps nothing.
/// Only the machine-wide scope's own lock is this lock:
/// a checkout's own lock is its own file,
/// and the machine-wide lock a checkout reads is the `other_scope_lock` that
/// `record_that_this_run_read_the_machine_wide_lock` records when the removal step reads it.
/// A dry run and a read-only verb call none of this,
/// because the caller that knows whether its run wrote the lock asks here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheWrite = (scope: Scope, command: string): string | undefined => { if (scope.kind !== 'global') return undefined; if (!canRead(scope.lockFile)) return undefined; return record(scope.stateDir, scope.lockFile, command); }
/// ```
pub fn record_that_this_run_wrote_the_machine_wide_lock(
    scope: &Scope,
    command: &str,
) -> Option<String> {
    // What: whether this scope's own lock is the machine-wide one, which only the machine-wide scope's is.
    // Why: a checkout's own lock is a file git vouches for, and the machine-wide lock that checkout reads is named by
    //  `other_scope_lock`, so recording this scope's own lock there would name a checkout's lock in the account's
    //  record of machine-wide ones.
    if scope.kind != ScopeKind::Global {
        return None;
    }
    // What: what this run read of the lock it left, which is its bytes when it is there and readable.
    // Why: a run that published the lock left it whole, and a lock that is not there is nothing to record; a path this
    //  run cannot read is a failure the run has to say, because the rule above reads the record as evidence that a lock
    //  existed at a path and a run that answered success here would leave that evidence missing.
    match fs::read(&scope.lock_file) {
        // What: the lock's bytes, which say this run may record that a lock is at that path.
        // Why: the record's own answer follows, and it is the line a person acts on when that write fails.
        Ok(_) => return record(&scope.state_dir, &scope.lock_file, command),
        // What: a scope whose lock was never written, which is nothing to record.
        // Why: `install --lockfile-only` on a plan whose tools are all pinned writes no lock when the policy refuses,
        //  and no record line may claim a lock at a path that holds none.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            return Some(format!(
                "the machine-wide lock {} cannot be read ({error}), so this run could not record it, and a later run \
                 that cannot reach that lock will read it as a lock that is not there; check that this account may \
                 read that file, {}",
                shown_in_a_sentence(&scope.lock_file),
                the_steps_after_the_record_is_mended(command)
            ));
        }
    }
}

/// What:
/// Records the machine-wide lock a writing run has left,
/// and answers the failure a run reports when the record does not name it.
/// Why:
/// A lock a run wrote and a lock a run found current are the same lock to a later run,
/// and a record that names neither leaves a checkout reading that lock's absence as a lock that names nothing;
/// so every place a writing run finishes its lock step asks here,
/// and a record this run could not write is a failure of its own work and not a notice:
/// an ordinary notice left the person free to read the run as one that did everything it said,
/// with the installs of that lock unprotected.
/// A run that does not write,
/// a dry run and a read-only verb call none of this,
/// and a checkout's lock is not recorded at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheLockLeft = (scope: Scope, command: string): void => {
///   const line = recordThatThisRunWroteTheMachineWideLock(scope, command);
///   if (!line) return;
///   throw new ToolchainError('failure', `the record of the locks this tool has read or written does not name the machine-wide lock ${scope.lockFile}: ${line}`);
/// };
/// ```
pub fn record_the_machine_wide_lock_a_writing_run_left(
    scope: &Scope,
    command: &str,
) -> Result<(), ToolchainError> {
    // What: the record's own sentence about the lock it could not name, or nothing when it names the lock.
    // Why: the sentence carries the file, the reason and what a person does about it, and this function adds only the
    //  fact that the lock the run left is the one the record does not name.
    super::earlier_installations::share_lock_if_needed(scope)?;
    let Some(line) = record_that_this_run_wrote_the_machine_wide_lock(scope, command) else {
        return Ok(());
    };
    return Err(ToolchainError::failure(format!(
        "the record of the locks this tool has read or written does not name the machine-wide lock {}: {line}",
        shown_in_a_sentence(&scope.lock_file)
    )));
}
