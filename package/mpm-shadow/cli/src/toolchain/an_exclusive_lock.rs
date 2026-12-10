//! What:
//! An exclusive operating-system lock on one file of a scope,
//! waited for ten seconds and then refused with a sentence naming the run that holds it:
//! the lock on the launchers and the links that reach them,
//! and the lock a read-merge-write of the record of postinstall links takes.
//! Why:
//! Two `install` runs of one scope write the same launcher names and the same link names,
//! and each one's retirement reads the lock on disk and then decides about a name.
//! Without one lock over that work,
//! a run that placed a launcher and its link can have them taken by a run that read the lock
//! before they were declared,
//! and the first run's link then reaches a launcher that is gone.
//! Without one lock over the record's read and write,
//! two runs that each add a link answer settled after one addition is lost.
//! The owner's answer of 2026-11-15 is "ten seconds,
//! then refuse",
//! one number with the archive answer,
//! nothing written or retired without the lock,
//! and a message that names the holder.
//! So there is no `Option<Guard>` here that goes on without it:
//! a caller that cannot take the lock writes nothing and retires nothing,
//! and its report says which run held it.
//!
//! What the wait is worth:
//! the launcher lock is held over file operations only,
//! so a no-op install holds it for the length of a few directory reads and small writes,
//! and a run that waits ten seconds is waiting for one doing more work than any no-op needs.
//! The record's lock is held over one small read and one small write.
//!
//! The order the two are taken in is the same everywhere,
//! the launcher lock and then the record's,
//! so two runs of this tool cannot wait for each other.
//!
//! The record a holder leaves:
//! one line naming the process number and the command that took the lock,
//! written after the lock is held and emptied when it is released,
//! read with a bound so a file another writer grows can never hold the wait.
//! A waiter that finds it empty has met a run whose record it cannot read,
//! and the refusal says that rather than naming a number that would be nobody.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // an-exclusive-lock.ts
//! export class AnExclusiveLock { [Symbol.dispose](): void }
//! export function take(path: string, purpose: string, running: string): AnExclusiveLock;  // throws
//! export function takeTheLinksAndLaunchers(scope: Scope, running: string): AnExclusiveLock;  // throws
//! export function takeTheRecordOfPostinstallLinks(scope: Scope, file: string, running: string): AnExclusiveLock;  // throws
//! ```

/// Imports `fs` and the open options a lock file is opened with.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Imports `Seek` and `Write`,
/// which place the holder's record and empty it again.
use std::io::{
    Seek,
    Write,
};
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the two types that bound the wait.
use std::time::{
    Duration,
    Instant,
};

/// Imports the bytes of the holder's record,
/// read with a bound.
use super::a_record_read_with_a_bound::the_text;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `Scope` from `super::scope`.
use super::scope::Scope;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// How long a run waits for a lock before it refuses.
/// Why:
/// The owner's answer of 2026-11-15:
/// "Ten seconds,
/// then refuse (Recommended)",
/// one number with the archive answer,
/// so a run that meets a live holder stops instead of waiting without end.
pub(crate) const THE_WAIT_FOR_THE_LOCK: Duration = Duration::from_secs(10);

/// The pause between two attempts to take a lock,
/// which is short enough that a released lock is taken at once.
const THE_PAUSE_BETWEEN_TWO_ATTEMPTS: Duration = Duration::from_millis(25);

/// The most bytes of the holder's record this tool reads,
/// which is far more than one line naming a process number and a command.
const THE_HOLDER_RECORD_BYTES: u64 = 4096;

/// What:
/// The work the lock on the launchers and links stands for,
/// as the record a holder leaves and a refusal name it.
/// Why:
/// A waiter reads which run holds the scope,
/// and a word that names the work tells it whether the holder is writing launchers and links.
pub(crate) const THE_WORK_OF_THE_LINKS_AND_LAUNCHERS: &str = "toolchain install";

/// What:
/// The work the record's own lock stands for,
/// as the record a holder leaves and a refusal name it.
/// Why:
/// A run that waits for the record is waiting for a read-merge-write of it,
/// which is what the refusal has to say.
pub(crate) const THE_WORK_OF_THE_POSTINSTALL_LINKS: &str = "the postinstall links";

/// The file name of the lock inside the scope's launcher folder,
/// which is a dot name so no scan of the folder takes it for a launcher.
pub(crate) const LINKS_AND_LAUNCHERS_LOCK_FILE_NAME: &str = ".links-and-launchers.lock";

/// The ending a record's own lock file carries:
/// `.postinstall-links.json` is guarded by `.postinstall-links.json.lock`.
const LOCK_SUFFIX: &str = ".lock";

/// What:
/// A lock while it is held.
/// Why:
/// Dropping the value closes the file,
/// which releases the lock,
/// so an early return or a panic cannot leave the scope locked,
/// and the record a waiter reads is emptied here rather than by each caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AnExclusiveLock { constructor(private file: FileHandle) {} [Symbol.dispose]() { this.file.setLength(0); this.file.close(); } }
/// ```
#[derive(Debug)]
pub(crate) struct AnExclusiveLock {
    /// The open file that holds the lock and carries the holder's record.
    file: File,
}

/// The release of a lock.
impl Drop for AnExclusiveLock {
    /// What:
    /// Empties the holder's record and closes the file,
    /// which releases the lock.
    /// Why:
    /// A record left behind would name a run that has finished,
    /// and the next waiter would be told a process number that holds nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { this.file.setLength(0); this.file.close(); }
    /// ```
    fn drop(&mut self) {
        let _ = self.file.set_len(0);
    }
}

/// The path of a scope's launcher lock.
pub(crate) fn lock_path(scope: &Scope) -> PathBuf {
    return scope.launcher_dir.join(LINKS_AND_LAUNCHERS_LOCK_FILE_NAME);
}

/// The path of the lock that guards the record at `file`.
pub(crate) fn lock_path_beside(file: &Path) -> PathBuf {
    let mut name: std::ffi::OsString = file.as_os_str().to_os_string();
    name.push(LOCK_SUFFIX);
    return PathBuf::from(name);
}

/// What:
/// Opens (creating it and its folder) the lock file at `path`.
/// Why:
/// The launcher folder is made by the same runs that take this lock,
/// so a lock that refused to make its own folder would refuse on a first install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheLockFile(path: string): FileHandle  // throws
/// ```
fn open_the_lock_file(path: &Path) -> Result<File, ToolchainError> {
    if let Some(parent) = path.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {} for a lock of this tool: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    return match OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
    {
        Ok(file) => Ok(file),
        Err(error) => Err(ToolchainError::failure(format!(
            "cannot open the lock file {}: {error}",
            shown_in_a_sentence(path)
        ))),
    };
}

/// What:
/// Writes the holder's record into the locked file,
/// or says nothing when the record cannot be written.
/// Why:
/// A record is a courtesy to the next waiter:
/// the lock is held either way,
/// and a write failure must not undo a lock that was taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheHolderRecord(file: FileHandle, purpose: string, running: string): void
/// ```
fn write_the_holder_record(
    file: &mut File,
    purpose: &str,
    running: &str,
) {
    // Best effort, for the reason the doc comment gives.
    if file.set_len(0).is_err() || file.rewind().is_err() {
        return;
    }
    let _ = writeln!(file, "pid {} {purpose} {running}", std::process::id());
}

/// What:
/// The record the holder of a lock left,
/// or a sentence saying that no record could be read.
/// Why:
/// The refusal names the holder when the holder named itself,
/// and says what it found when it did not,
/// which is the difference between "run this again in a moment" and "another run of this tool holds this scope".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHoldersRecord(path: string): string
/// ```
fn the_holders_record(path: &Path) -> String {
    let record: Result<Option<String>, String> = the_text(path, THE_HOLDER_RECORD_BYTES);
    let line: String = match record {
        Ok(Some(text)) => text.trim().to_string(),
        Ok(None) => String::new(),
        Err(why) => why,
    };
    if line.is_empty() {
        return "another run of mpm-shadow whose record of itself could not be read".to_string();
    }
    return format!("another run of mpm-shadow: {line}");
}

/// What:
/// Takes the exclusive lock at `path`,
/// waiting up to `THE_WAIT_FOR_THE_LOCK` for the run that holds it,
/// and refusing with a sentence that names the run and the work it was doing.
/// Why:
/// This is the one place the wait,
/// the record and the refusal are written,
/// so the launcher lock and the record's lock cannot drift apart in how long they wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function take(path: string, purpose: string, running: string): AnExclusiveLock
/// ```
pub(crate) fn take(
    path: &Path,
    purpose: &str,
    running: &str,
) -> Result<AnExclusiveLock, ToolchainError> {
    let mut file: File = open_the_lock_file(path)?;
    let started: Instant = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => {
                write_the_holder_record(&mut file, purpose, running);
                return Ok(AnExclusiveLock {
                    file,
                });
            }
            Err(fs::TryLockError::WouldBlock) => {}
            Err(fs::TryLockError::Error(error)) => {
                return Err(ToolchainError::failure(format!(
                    "cannot take the lock on {purpose} {}: {error}",
                    shown_in_a_sentence(path)
                )));
            }
        }
        if started.elapsed() >= THE_WAIT_FOR_THE_LOCK {
            return Err(ToolchainError::failure(format!(
                "cannot take the lock on {purpose} {} within {} seconds, because it is held by {}; \
                 nothing was written and nothing was retired, and running the same command again when that run has \
                 finished does the work",
                shown_in_a_sentence(path),
                THE_WAIT_FOR_THE_LOCK.as_secs(),
                the_holders_record(path)
            )));
        }
        std::thread::sleep(THE_PAUSE_BETWEEN_TWO_ATTEMPTS);
    }
}

/// What:
/// Takes the lock on a scope's launchers and the links that reach them.
/// Why:
/// Every run that places a launcher,
/// records one,
/// links to one or retires one takes this lock,
/// so none of them decides about a name another one is changing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeTheLinksAndLaunchers(scope: Scope, running: string): AnExclusiveLock
/// ```
pub(crate) fn take_the_links_and_launchers(
    scope: &Scope,
    running: &str,
) -> Result<AnExclusiveLock, ToolchainError> {
    return take(
        &lock_path(scope),
        THE_WORK_OF_THE_LINKS_AND_LAUNCHERS,
        running,
    );
}

/// What:
/// Takes the lock that guards the record of postinstall links at `file`.
/// Why:
/// The record's read,
/// merge and write have to be one section,
/// or two runs that each add a link lose one addition:
/// both read the record as it was,
/// each merges its own link,
/// and the second write drops the first's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function takeTheRecordOfPostinstallLinks(file: string, running: string): AnExclusiveLock
/// ```
pub(crate) fn take_the_record_of_postinstall_links(
    file: &Path,
    running: &str,
) -> Result<AnExclusiveLock, ToolchainError> {
    return take(
        &lock_path_beside(file),
        THE_WORK_OF_THE_POSTINSTALL_LINKS,
        running,
    );
}
