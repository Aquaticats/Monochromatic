//! What:
//! Publishing a new `toolchain.lock.json` safely:
//! record the revisions (content hashes) of the plan and the
//!           lock when they are read,
//! then,
//! holding an exclusive OS lock for the scope,
//! read them again and publish only
//!           if neither changed.
//! Why:
//! `update` can run for minutes on the network while a person edits the plan or another mpm-shadow rewrites
//!           the lock.
//! Writing over either would lose work,
//! so a changed revision refuses the publish and names the
//!           file;
//! the OS lock makes the re-read and the write one step as far as other mpm-shadow runs can tell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // publish.ts
//! export function readRevisions(scope: Scope): Revisions
//! export function publishLock(scope: Scope, expected: Revisions, text: string): void  // throws when a revision moved
//! ```

/// Imports what this module uses from `std::fs`.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Imports what this module uses from `std::path`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `sha256_hex` from `super::hash`.
use super::hash::sha256_hex;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;
/// Imports the shared named helpers.
use super::util::{
    write_atomically as write_bytes_atomically,
    write_atomically_with_mode,
};
/// Imports the record of the machine-wide lock a writing run leaves,
/// which a checkout's later run reads a lock's absence against.
use super::worktrees::record_the_machine_wide_lock_a_writing_run_left;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The content hash of one file,
/// or `None` when the file does not exist.
/// Why:
/// A revision is "what the bytes were when I read them";
/// comparing two revisions says whether anyone wrote
///           the file in between,
/// whatever tool they used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Revision = string | undefined;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Revision(
    /// The SHA-256 of the file's bytes as lowercase hex,
    /// or `None` when the file does not exist.
    pub Option<String>,
);

/// The revisions of the plan and the lock,
/// read together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Revisions {
    /// Revision of `toolchain.plan.jsonc`.
    pub plan: Revision,
    /// Revision of `toolchain.lock.json`.
    pub lock: Revision,
}

/// The bytes of a file,
/// or `None` when it does not exist;
/// any other read failure is an error naming the path.
pub fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, ToolchainError> {
    return match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ToolchainError::config(format!(
            "cannot read {}: {error}",
            shown_in_a_sentence(path)
        ))),
    };
}

/// The revision of the bytes read from a file (`None` stays `None`).
pub fn revision_of(bytes: &Option<Vec<u8>>) -> Revision {
    return match bytes {
        Some(content) => Revision(Some(sha256_hex(content))),
        None => Revision(None),
    };
}

/// Reads both files and returns their revisions.
pub fn read_revisions(scope: &Scope) -> Result<Revisions, ToolchainError> {
    let plan: Option<Vec<u8>> = read_optional(&scope.plan_file)?;
    let lock: Option<Vec<u8>> = read_optional(&scope.lock_file)?;
    return Ok(Revisions {
        plan: revision_of(&plan),
        lock: revision_of(&lock),
    });
}

/// What:
/// The exclusive OS lock for one scope,
/// held for as long as the value lives.
/// Why:
/// Dropping the value closes the file,
/// which releases the lock,
/// so an early return or a panic cannot leave
///           the scope locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Guard { constructor(private file: FileHandle) {} [Symbol.dispose]() { this.file.close(); } }
/// ```
#[derive(Debug)]
pub struct Guard {
    /// The open file that holds the lock;
    /// kept only so it stays open.
    _file: File,
}

/// Opens (creating it and its directory) the scope's guard file.
fn open_guard_file(path: &Path) -> Result<File, ToolchainError> {
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {} for the scope lock: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    return match OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
    {
        Ok(file) => Ok(file),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot open the scope lock file {}: {error}",
            shown_in_a_sentence(path)
        ))),
    };
}

/// Takes the scope's exclusive lock,
/// waiting until another mpm-shadow run releases it.
pub fn acquire_guard(scope: &Scope) -> Result<Guard, ToolchainError> {
    let file: File = open_guard_file(&scope.guard_file)?;
    if let Err(error) = file.lock() {
        return Err(ToolchainError::failure(format!(
            "cannot take the scope lock {}: {error}",
            shown_in_a_sentence(&scope.guard_file)
        )));
    }
    return Ok(Guard {
        _file: file,
    });
}

/// Takes the scope's exclusive lock without waiting;
/// `None` when another run holds it.
pub fn try_acquire_guard(scope: &Scope) -> Result<Option<Guard>, ToolchainError> {
    let file: File = open_guard_file(&scope.guard_file)?;
    return match file.try_lock() {
        Ok(()) => Ok(Some(Guard {
            _file: file,
        })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(error)) => Err(ToolchainError::failure(format!(
            "cannot test the scope lock {}: {error}",
            shown_in_a_sentence(&scope.guard_file)
        ))),
    };
}

/// The name of the file revision `kind` came from,
/// for the refusal message.
fn moved_files(
    expected: &Revisions,
    observed: &Revisions,
    scope: &Scope,
) -> Vec<String> {
    let mut moved: Vec<String> = Vec::new();
    if expected.plan != observed.plan {
        moved.push(scope.plan_file.display().to_string());
    }
    if expected.lock != observed.lock {
        moved.push(scope.lock_file.display().to_string());
    }
    return moved;
}

/// What:
/// Writes `text` to `target` through the toolchain's one atomic write.
/// Why:
/// A reader (a `jq` in CI,
/// another mpm-shadow) sees the old file or the new one,
/// never half of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtomically(target: string, text: string): void
/// ```
pub fn write_atomically(
    target: &Path,
    text: &str,
) -> Result<(), ToolchainError> {
    return write_bytes_atomically(target, text.as_bytes());
}

/// What:
/// Publishes `text` as the new lock if the plan and lock still have the revisions `expected`.
/// Why:
/// This is the one write path of the lock.
/// It takes the scope lock,
/// re-reads both revisions,
/// refuses when
///           either moved,
/// and writes atomically;
/// nothing else in the crate writes `toolchain.lock.json`.
/// A machine-wide lock is recorded in the record of the locks this tool has read or written as it is published,
/// because a checkout reads that lock's absence as "it names nothing" unless the record names a lock there,
/// and this run is the one that learns where the lock is before its folder can stop being reachable
/// (the owner's answer of 2026-11-30).
/// A record that could not be written is a failure of this function and not a notice:
/// the lock is published and the account is left out of the record's evidence,
/// so the verb that ran reports a status a script reads as unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function publishLock(scope: Scope, expected: Revisions, text: string): void
/// ```
pub fn publish_lock(
    scope: &Scope,
    expected: &Revisions,
    text: &str,
    command: &str,
) -> Result<(), ToolchainError> {
    let guard: Guard = acquire_guard(scope)?;
    let observed: Revisions = read_revisions(scope)?;
    let moved: Vec<String> = moved_files(expected, &observed, scope);
    if !moved.is_empty() {
        drop(guard);
        return Err(ToolchainError::drift(format!(
            "{} changed while this command was running, so the new lock was not written; \
             run the command again to start from the current files",
            moved.join(" and ")
        )));
    }
    if let Some(parent) = scope.lock_file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    write_atomically(&scope.lock_file, text)?;
    // What: the record of the machine-wide lock this publish just left, and the failure it would be not to have it.
    // Why: the lock is published either way, and a run that answered success here would leave a later run in a
    //  checkout reading that lock's absence as a lock that names nothing and removing what only it asks for.
    //  The scope lock is still held, so the record and the lock are one step as far as another run of this tool can
    //  tell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trouble = recordTheMachineWideLockAWritingRunLeft(scope);
    // drop(guard);
    // return trouble;
    // ```
    let record_trouble: Result<(), ToolchainError> =
        record_the_machine_wide_lock_a_writing_run_left(scope, command);
    drop(guard);
    return record_trouble;
}

/// What:
/// Writes `text` to `target` the way `write_atomically` does,
/// and gives the file the mode the old one had.
/// Why:
/// The plan is a file people own;
/// a rename replaces its inode,
/// so a plan kept readable by its owner alone would come back readable by everyone.
/// The mode is asked for at the temporary's creation and put on it before its first byte,
/// so neither the file that holds the plan's content nor the file a kill leaves behind is wider than the plan
/// (`util::write_atomically_with_mode`,
/// "what a kill leaves,
/// step by step").
/// A target that does not exist yet keeps the mode a new file gets,
/// and a target whose mode cannot be read is a failure rather than a silent widening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtomicallyKeepingMode(target: string, text: string): void
/// ```
#[cfg(unix)]
fn write_atomically_keeping_mode(
    target: &Path,
    text: &str,
) -> Result<(), ToolchainError> {
    /// Imports the trait that adds `mode` to a file's permissions,
    /// which the mode below is read through.
    use std::os::unix::fs::PermissionsExt;
    let mode: Option<u32> = match fs::metadata(target) {
        Ok(metadata) => Some(metadata.permissions().mode()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the mode of {}: {error}",
                shown_in_a_sentence(target)
            )));
        }
    };
    return write_atomically_with_mode(target, text.as_bytes(), mode);
}

/// What:
/// `write_atomically_keeping_mode` where the platform has no mode to keep.
/// Why:
/// Windows and macOS are out of scope for now,
/// and a plan written there is an ordinary new file.
#[cfg(not(unix))]
fn write_atomically_keeping_mode(
    target: &Path,
    text: &str,
) -> Result<(), ToolchainError> {
    return write_atomically(target, text);
}

/// What:
/// Publishes `text` as the new plan if the plan still has the revision `expected`.
/// Why:
/// Only this command writes the plan,
/// and only to append an entry;
/// another mpm-shadow adding a tool at the same moment read the file before this run did,
/// so writing over it would drop that entry.
/// The scope lock makes the re-read and the write one step as far as other runs can tell,
/// and the file keeps the permissions it had,
/// because the global plan is readable by its owner alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function publishPlan(scope: Scope, expected: Revision, text: string): void
/// ```
pub fn publish_plan(
    scope: &Scope,
    expected: &Revision,
    text: &str,
) -> Result<(), ToolchainError> {
    let guard: Guard = acquire_guard(scope)?;
    let observed: Revisions = read_revisions(scope)?;
    if expected != &observed.plan {
        drop(guard);
        return Err(ToolchainError::drift(format!(
            "{} changed while this command was running, so the new entry was not written; \
             run the command again to start from the current file",
            shown_in_a_sentence(&scope.plan_file)
        )));
    }
    let result: Result<(), ToolchainError> = write_atomically_keeping_mode(&scope.plan_file, text);
    drop(guard);
    return result;
}
