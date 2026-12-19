//! What:
//! Takes Cargo's `.package-cache` lock without waiting for a running Cargo.
//! Why:
//! Cargo's `GlobalCacheTracker` opens and changes `.global-cache` under
//! `CacheLockMode::DownloadExclusive` (`src/workspace/global_cache_tracker.rs:364` at
//! `9b86efbd066fbc0df009f59a90147484d8bb00af`),
//! which is the exclusive lock on `.package-cache` (`src/util/cache_lock.rs`).
//! The check takes that one lock only after the database changed,
//! treats a held lock as the normal state of a running Cargo,
//! and follows Cargo's `src/util/flock.rs` for NFS,
//! unsupported locking and a read-only Cargo home.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/cargo-locks.ts
//! export function takeCargoLock(cargoHome: string): CargoLocks;  // throws LockRefusal
//! ```

/// What:
/// `use super::PACKAGE_CACHE_LOCK_FILE_NAME;` imports the name of Cargo's download lock.
/// Why:
/// That one file carries the `DownloadExclusive` lock Cargo takes for the database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PACKAGE_CACHE_LOCK_FILE_NAME } from './constants.ts';
/// ```
use super::PACKAGE_CACHE_LOCK_FILE_NAME;
/// What:
/// `use rustix::fs::{FlockOperation, flock};` imports the non-blocking exclusive lock and its call.
/// Why:
/// Cargo locks this file with `flock`,
/// and taking the same lock without waiting leaves a running Cargo alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no bindings for flock(2).
/// ```
use rustix::fs::{
    FlockOperation,
    flock,
};
/// What:
/// `use std::fs::{File, OpenOptions};` imports an open file handle and its builder.
/// Why:
/// The open lock file stays alive until the check and any deletion end,
/// and the open never waits on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::{
    File,
    OpenOptions,
};
/// What:
/// `use std::io;` imports the standard library's input/output module.
/// Why:
/// File-system and `flock` failures are compared with the error numbers Cargo ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node errors carry a string code.
/// ```
use std::io;
/// What:
/// `use std::os::unix::fs::OpenOptionsExt;` imports the Unix builder trait that adds raw open flags.
/// Why:
/// The lock-file open adds the nonblocking flag so a named pipe cannot hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's openSync takes flags as a string such as 'r+'.
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The lock is named inside a Cargo home and a held lock names its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What a held Cargo lock owns.
/// Why:
/// The open file must stay alive until the check and any deletion end,
/// because dropping it releases `flock`.
pub(super) struct CargoLocks {
    /// The open descriptor that carries the lock,
    /// or nothing when the lock was skipped as Cargo skips it.
    pub(super) _file: Option<File>,
}

/// What refused taking Cargo's lock.
/// Why:
/// A held lock is the normal state of a running Cargo and prints nothing,
/// while opening or locking a lock file for another reason is reported without stopping cargo.
pub(super) enum LockRefusal {
    /// Another program holds the lock file.
    Held {
        /// The held lock file.
        lock_path: PathBuf,
    },
    /// The lock file could not be opened or locked for a reason other than contention.
    Failed {
        /// The lock file that refused.
        lock_path: PathBuf,
        /// What the operating system or `flock` answered.
        reason: String,
    },
}

/// What:
/// `pub(super) fn take_cargo_lock(cargo_home: &Path) -> Result<CargoLocks, LockRefusal>` takes Cargo's `.package-cache`
/// lock exclusively without waiting.
/// Why:
/// Cargo's database tracker uses this download lock,
/// and a held lock must leave a running Cargo alone without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeCargoLock(cargoHome: string): CargoLocks {
///   const path = join(cargoHome, '.package-cache');
///   const file = openRwCreateNonBlocking(path);
///   if (isNfsMount(path)) return { file };
///   if (flockExclusiveNonBlocking(file) === WOULD_BLOCK) return { held: path };
///   return { file };
/// }
/// ```
pub(super) fn take_cargo_lock(cargo_home: &Path) -> Result<CargoLocks, LockRefusal> {
    let lock_path: PathBuf = cargo_home.join(PACKAGE_CACHE_LOCK_FILE_NAME);
    // `match` separates a read-only or unsupported open from a failure worth reporting.
    let file: File = match open_lock_file(&lock_path) {
        Ok(opened) => opened,
        Err(error) if is_read_only_error(&error) || error_unsupported(&error) => {
            // `Ok` with no file treats the skipped lock as Cargo's best-effort fallback does.
            return Ok(CargoLocks {
                _file: None,
            });
        }
        Err(error) => {
            return Err(LockRefusal::Failed {
                lock_path,
                reason: error.to_string(),
            });
        }
    };
    // Cargo skips `flock` entirely on NFS because even a non-blocking call there can block forever
    // (`src/util/flock.rs:381`).
    if is_on_nfs_mount(&lock_path) {
        return Ok(CargoLocks {
            _file: Some(file),
        });
    }
    // `flock` takes one exclusive lock per open file description without waiting.
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => {
            return Ok(CargoLocks {
                _file: Some(file),
            });
        }
        Err(rustix::io::Errno::WOULDBLOCK) => {
            return Err(LockRefusal::Held {
                lock_path,
            });
        }
        Err(code) => {
            // `io::Error::from` converts the rustix error to the standard error Cargo checks.
            let error: io::Error = io::Error::from(code);
            if error_unsupported(&error) {
                return Ok(CargoLocks {
                    _file: Some(file),
                });
            }
            if is_read_only_error(&error) {
                return Ok(CargoLocks {
                    _file: None,
                });
            }
            return Err(LockRefusal::Failed {
                lock_path,
                reason: error.to_string(),
            });
        }
    }
}

/// What:
/// `fn open_lock_file(path: &Path) -> std::io::Result<File>` opens or creates the Cargo lock file without waiting.
/// Why:
/// Cargo creates a missing lock file,
/// and the open must refuse a name that is not a regular file instead of waiting on a pipe forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openLockFile(path: string): number {
///   const fd = openSync(path, O_RDWR | O_CREAT | O_NONBLOCK, 0o666);
///   if (!fstatSync(fd).isFile()) throw new Error('not a regular file');
///   return fd;
/// }
/// ```
fn open_lock_file(path: &Path) -> io::Result<File> {
    // `OpenOptions` builds the flags; `OpenOptions` already sets close-on-exec, and `custom_flags` adds nonblocking.
    let file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    // `metadata` reads the open file's own kind, and only a regular file may be locked.
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    return Ok(file);
}

/// What:
/// `fn is_read_only_error(error: &io::Error) -> bool` says whether Cargo treats this lock error as a read-only home.
/// Why:
/// Cargo's `maybe_readonly` (`src/util/cache_lock.rs:549`) treats permission denial and `EROFS` as a read-only home and
/// continues with a best-effort shared lock instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isReadOnlyError = (error: Error): boolean =>
///   error.code === 'EACCES' || error.code === 'EPERM' || error.code === 'EROFS';
/// ```
fn is_read_only_error(error: &io::Error) -> bool {
    if error.kind() == io::ErrorKind::PermissionDenied {
        return true;
    }
    return error.raw_os_error() == Some(libc::EROFS);
}

/// What:
/// `fn error_unsupported(error: &io::Error) -> bool` says whether locking is unsupported on this file system.
/// Why:
/// Cargo ignores `ENOTSUP`,
/// `EOPNOTSUPP`,
/// `ENOSYS` and `ErrorKind::Unsupported` (`src/util/flock.rs:473`) and proceeds without a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const errorUnsupported = (error: Error): boolean =>
///   ['ENOTSUP', 'EOPNOTSUPP', 'ENOSYS'].includes(error.code);
/// ```
fn error_unsupported(error: &io::Error) -> bool {
    if matches!(
        error.raw_os_error(),
        Some(code) if code == libc::ENOTSUP || code == libc::EOPNOTSUPP || code == libc::ENOSYS
    ) {
        return true;
    }
    return error.kind() == io::ErrorKind::Unsupported;
}

/// What:
/// `fn is_on_nfs_mount(path: &Path) -> bool` says whether a path lies on an NFS mount.
/// Why:
/// Cargo skips every file lock on NFS because `flock` there can block forever even with the non-blocking flag
/// (`src/util/flock.rs:381`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOnNfsMount = (path: string): boolean => statfsSync(path).type === NFS_SUPER_MAGIC;
/// ```
fn is_on_nfs_mount(path: &Path) -> bool {
    // `statfs` asks the kernel for the file system type; any failure answers not NFS as Cargo's call does.
    let Ok(found) = rustix::fs::statfs(path) else {
        return false;
    };
    return is_nfs_filesystem_type(u64::try_from(found.f_type).unwrap_or(0));
}

/// What:
/// `fn is_nfs_filesystem_type(fs_type: u64) -> bool` compares a `statfs` file-system type with NFS.
/// Why:
/// The comparison has its own function so a control can check the NFS magic without an NFS mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNfsFilesystemType = (type: number): boolean => type === NFS_SUPER_MAGIC;
/// ```
fn is_nfs_filesystem_type(fs_type: u64) -> bool {
    return fs_type == u64::try_from(rustix::fs::NFS_SUPER_MAGIC).unwrap_or(0);
}

/// What:
/// `mod cargo_locks_tests;` declares the controls of the lock error rules.
/// Why:
/// The rules for unsupported locking,
/// NFS and read-only homes are checked apart from the lock file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cargo-locks.unit.test.ts
/// ```
#[cfg(test)]
#[path = "cargo_locks_tests.rs"]
mod cargo_locks_tests;
