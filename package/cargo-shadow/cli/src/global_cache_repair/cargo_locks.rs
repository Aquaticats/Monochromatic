//! What:
//! Takes Cargo's two package-cache locks without waiting for a running Cargo.
//! Why:
//! Cargo opens and changes `.global-cache` under these locks,
//! so the damaged-database check takes both in Cargo's own order before reading or deleting anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/cargo-locks.ts
//! export function takeCargoLocks(cargoHome: string): CargoLocks;  // throws LockFailure
//! ```

/// What:
/// `use super::CARGO_LOCK_FILE_NAMES;` imports Cargo's two lock-file names in Cargo's lock order.
/// Why:
/// Taking the locks in the wrong order could deadlock with a Cargo that takes them correctly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CARGO_LOCK_FILE_NAMES } from './constants.ts';
/// ```
use super::CARGO_LOCK_FILE_NAMES;
/// What:
/// `use rustix::fs::{FlockOperation, flock};` imports the non-blocking exclusive lock and its call.
/// Why:
/// Cargo locks these files with `flock`,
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
/// Both lock files stay open until the check and deletion end,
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
/// `use std::os::unix::fs::OpenOptionsExt;` imports the Unix builder trait that adds raw open flags.
/// Why:
/// The lock-file open adds nonblocking and close-on-exec flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's openSync takes flags as a string such as 'r+'.
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The locks are named inside a Cargo home and a held lock names its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What a held pair of Cargo locks owns.
/// Why:
/// Both open files must stay alive until the check and any deletion end,
/// because dropping either file releases its `flock`.
pub(super) struct CargoLocks {
    /// The open descriptors that carry the two exclusive locks.
    pub(super) _files: Vec<File>,
}

/// What refused taking Cargo's two locks.
/// Why:
/// A held lock is a normal state of a running Cargo,
/// while a file-system failure naming a lock file is a refusal to report.
pub(super) enum LockFailure {
    /// Another program holds this lock file.
    Held(
        /// The held lock file.
        PathBuf,
    ),
    /// The lock file could not be opened or locked.
    Failed {
        /// The lock file that refused.
        lock_path: PathBuf,
        /// What operating system or `flock` answered.
        reason: String,
    },
}

/// What:
/// `pub(super) fn take_cargo_locks(cargo_home: &Path) -> Result<CargoLocks, LockFailure>` takes Cargo's two
/// package-cache locks exclusively without waiting.
/// Why:
/// Cargo opens and changes `.global-cache` under these locks,
/// and taking them in Cargo's order without waiting keeps a running Cargo safe and never queues this check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeCargoLocks(cargoHome: string): CargoLocks {
///   const files = CargoLockFileNames.map((name) => openAndFlockExclusiveNonBlocking(join(cargoHome, name)));
///   return { files };
/// }
/// ```
pub(super) fn take_cargo_locks(cargo_home: &Path) -> Result<CargoLocks, LockFailure> {
    // `Vec<File>` is the growable list of open lock files that own the locks.
    let mut files: Vec<File> = Vec::new();
    for name in CARGO_LOCK_FILE_NAMES {
        let lock_path: PathBuf = cargo_home.join(name);
        // `match` turns an open failure into the refusal naming this lock file.
        let file: File = match open_lock_file(&lock_path) {
            Ok(opened) => opened,
            Err(error) => {
                return Err(LockFailure::Failed {
                    lock_path,
                    reason: error.to_string(),
                });
            }
        };
        // `flock` takes one exclusive lock per open file description without waiting.
        match flock(&file, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => {
                files.push(file);
            }
            Err(rustix::io::Errno::WOULDBLOCK) => {
                return Err(LockFailure::Held(lock_path));
            }
            Err(code) => {
                return Err(LockFailure::Failed {
                    lock_path,
                    reason: code.to_string(),
                });
            }
        }
    }
    // `Ok` wraps the two open files so they stay alive together.
    return Ok(CargoLocks {
        _files: files,
    });
}

/// What:
/// `fn open_lock_file(path: &Path) -> std::io::Result<File>` opens or creates one Cargo lock file without waiting.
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
fn open_lock_file(path: &Path) -> std::io::Result<File> {
    // `OpenOptions` builds the flags, with `custom_flags` adding the nonblocking and close-on-exec flags.
    let file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(libc::O_CLOEXEC | libc::O_NONBLOCK)
        .open(path)?;
    // `metadata` reads the open file's own kind, and only a regular file may be locked.
    if !file.metadata()?.is_file() {
        // `std::io::Error::other` wraps the text as an I/O error.
        return Err(std::io::Error::other("not a regular file"));
    }
    // `Ok` hands the open file to the lock step.
    return Ok(file);
}
