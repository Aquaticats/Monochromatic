//! What:
//!     Holds and releases the local `run-commit` lock of one run name,
//!     and says whether another live caller holds one.
//! Why:
//!     Today's `remove-template` removes a disk a run left only while a live run of that name holds no lock,
//!     so this program holds the same kernel lock as today's TypeScript program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-lock.ts
//! ```

/// Import the filesystem calls that create the lock folder and open its file.
/// What:
///     `fs` creates the lock folder and `OpenOptions` opens the lock file.
///     Its sibling `File::open` cannot create or request write access.
/// Why:
///     The lock is a kernel flock on an open file description;
/// the open handle keeps it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, open } from 'node:fs/promises';
/// ```
use std::fs;
use std::fs::File;
use std::fs::OpenOptions;
/// Import the result of a non-blocking lock attempt.
/// What:
///     `TryLockError::WouldBlock` says another open description holds the lock,
///     and `TryLockError::Error` carries an operating system error.
/// Why:
///     A held lock refuses the caller while an unreadable file is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // flock --nonblock exit status 200 means busy.
/// ```
use std::fs::TryLockError;
/// Import the not-found error kind.
/// What:
///     `ErrorKind::NotFound` says the lock file does not exist.
///     Its sibling `ErrorKind::PermissionDenied` says it cannot be read.
/// Why:
///     An absent lock file means no caller holds the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const ENOENT = 'ENOENT';
/// ```
use std::io::ErrorKind;
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The lock file stands under the account's mvm data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the Unix open flags extension.
/// What:
///     `OpenOptionsExt::custom_flags` passes `O_NOFOLLOW` to the open call.
///     Its sibling `mode` sets permission bits instead.
/// Why:
///     A symbolic link left by an older lock is replaced rather than followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // constants.O_NOFOLLOW
/// ```
use std::os::unix::fs::OpenOptionsExt;

/// Folder name under mvm's data folder holding one lock file per machine,
/// copied from `LOCK_DIRECTORY_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-lock.ts`.
const LOCK_DIRECTORY_NAME: &str = "run-commit-locks";

/// One held lock file whose open description holds the kernel lock.
/// What:
///     `RunCommitLock` owns the open file;
/// dropping it releases the lock.
///     Its sibling is today's object with its `asyncDispose` method.
/// Why:
///     The kernel releases the lock when this process closes the file or dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitLock = { path: string; file: FileHandle };
/// ```
pub(crate) struct RunCommitLock {
    /// Open lock file whose lifetime bounds the kernel lock.
    file: File,
}

/// What trying to acquire one lock answered.
/// What:
///     `Held` carries the lock this process now holds,
///     `Busy` says a live caller holds it,
///     and `Uncertain` says the lock folder or file could not be read plainly.
///     Its sibling is today's `RunCommitMachineLock` with its throw on a busy owner.
/// Why:
///     A busy lock keeps today's refusal while an unreadable folder is handed over before any change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AcquireLock = { kind: 'held'; lock: RunCommitLock } | { kind: 'busy' } | { kind: 'uncertain' };
/// ```
pub(crate) enum AcquireLock {
    /// The lock this process now holds.
    Held {
        /// The held lock record.
        lock: RunCommitLock,
    },
    /// A live caller holds the lock.
    Busy,
    /// The lock folder or file could not be read plainly.
    Uncertain,
}

/// The folder holding the lock files of the account's mvm data folder.
/// What:
///     `fn lock_directory(home: &Path) -> PathBuf` joins `.local/share/mvm/run-commit-locks` onto home.
///     Its sibling is today's `DATA_DIR` plus `LOCK_DIRECTORY_NAME`.
/// Why:
///     The lock file path must be the exact path today's program reads and writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockDirectory = (home: string) => join(home, '.local', 'share', 'mvm', 'run-commit-locks');
/// ```
fn lock_directory(home: &Path) -> PathBuf {
    return home
        .join(".local")
        .join("share")
        .join("mvm")
        .join(LOCK_DIRECTORY_NAME);
}

/// Open one lock file,
/// replacing a symbolic link an older lock left.
/// What:
///     `fn open_lock_file(path: &Path) -> std::io::Result<File>` opens the file read-write and creates it,
///     and on `ELOOP` removes the old link and tries once more.
///     Its sibling is `fs::File::open`,
/// which follows a link and creates nothing.
/// Why:
///     Every caller must lock the same plain file inode for the kernel lock to keep them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function openLockFile(path: string): Promise<FileHandle> { ... }
/// ```
fn open_lock_file(path: &Path) -> std::io::Result<File> {
    for attempt in 0..2 {
        let opened: std::io::Result<File> = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path);
        match opened {
            Ok(file) => {
                // What: the open file holding the lock description.
                // Why:  returning it keeps the lock held by this process.
                return Ok(file);
            }
            Err(error) if (attempt == 0) && (error.raw_os_error() == Some(libc::ELOOP)) => {
                // What: remove the old symbolic link left by the previous lock format.
                // Why:  the next open creates a plain lock file at the same path.
                let _ = fs::remove_file(path);
            }
            Err(error) => {
                // What: any other open failure is handed to the caller.
                // Why:  only an old link is safely replaced here.
                return Err(error);
            }
        }
    }
    // What: reaching here means the second open was not reached.
    // Why:  the loop always returns on its first or second attempt.
    return Err(std::io::Error::other("lock file could not be opened"));
}

/// Say whether a live owner holds the lock of one name.
/// What:
///     `pub(crate) fn lock_is_held(home: &Path, name: &str) -> bool` opens the lock file,
///     tries the exclusive kernel lock without waiting,
///     and answers true when another description holds it or the file cannot be read,
///     and false when the file is absent or the lock was free.
///     Its sibling is today's `isRunCommitLockHeld`.
/// Why:
///     The background expiry sweep leaves alone any template disk whose local lock is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isRunCommitLockHeld({ name }): Promise<boolean> { ... }
/// ```
pub(crate) fn lock_is_held(
    home: &Path,
    name: &str,
) -> bool {
    let path: PathBuf = lock_directory(home).join(format!("{name}.lock"));
    let file: File = match OpenOptions::new().read(true).write(true).open(path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return false,
        Err(_) => return true,
    };
    return match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(_)) => true,
    };
}

/// Acquire the local lock of one run name.
/// What:
///     `pub(crate) fn acquire(home: &Path, name: &str) -> AcquireLock` creates the lock folder,
///     opens the lock file and takes its exclusive kernel lock without waiting.
///     Its sibling is today's `acquireRunCommitLock`.
/// Why:
///     Today's remove-template refuses while a live run of the name holds this lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function acquireRunCommitLock({ name }): Promise<RunCommitMachineLock> { ... }
/// ```
pub(crate) fn acquire(
    home: &Path,
    name: &str,
) -> AcquireLock {
    let directory: PathBuf = lock_directory(home);
    if fs::create_dir_all(directory.as_path()).is_err() {
        return AcquireLock::Uncertain;
    }
    let path: PathBuf = directory.join(format!("{name}.lock"));
    let file: File = match open_lock_file(path.as_path()) {
        Ok(found) => found,
        Err(_) => return AcquireLock::Uncertain,
    };
    return match file.try_lock() {
        Ok(()) => AcquireLock::Held {
            lock: RunCommitLock {
                file,
            },
        },
        Err(TryLockError::WouldBlock) => AcquireLock::Busy,
        Err(TryLockError::Error(_)) => AcquireLock::Uncertain,
    };
}

/// Release one held lock.
/// What:
///     `pub(crate) fn release(lock: &RunCommitLock)` unlocks its open file.
///     Its sibling is today's `asyncDispose` of the lock.
/// Why:
///     A finishing removal lets the next caller take the same name without closing its handle early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function release(lock) { await lock.file.close(); }
/// ```
pub(crate) fn release(lock: &RunCommitLock) {
    let _ = lock.file.unlock();
}
