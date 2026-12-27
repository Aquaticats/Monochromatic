//! What:
//! Locks the certificate folder of one container for its door,
//! and removes old certificate folders that nobody holds.
//! Why:
//! The lock ends with the door's process,
//! also when the kernel kills that process,
//! so an old folder without a lock belongs to no running container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Node has no bindings for flock(2).
//! function lockCertificateFolder(folder: string): File;
//! function removeOldFoldersNobodyHolds(base: string): void;
//! ```

/// What:
/// Files and folders.
/// Why:
/// A folder is opened,
/// locked and removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readdirSync, rmSync, statSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
    OpenOptions,
};

/// What:
/// The standard library's part for errors.
/// Why:
/// A folder that is gone is no failure,
/// and a held lock has the `WouldBlock` kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code`.
/// ```
use std::io;

/// What:
/// Opening a folder with flags that keep links out.
/// Why:
/// Only a real folder of this kind is locked or removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's openSync takes flags as strings.
/// ```
use std::os::unix::fs::OpenOptionsExt;

/// What:
/// The types for paths.
/// Why:
/// The folder base and each certificate folder have paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A length of time and a moment of the clock.
/// Why:
/// A folder older than an hour and without a lock is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and milliseconds.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// What:
/// Taking an exclusive lock without waiting.
/// `rustix` calls Linux directly and names the two `flock` kinds.
/// Why:
/// The door holds the lock for its life,
/// and the sweep tries it without waiting for a live door.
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
/// How every certificate folder of a container begins.
/// Why:
/// The sweep removes only folders whose name begins this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CERTIFICATE_FOLDER_NAME_BEGINNING = 'secret-store-certificates-';
/// ```
pub const CERTIFICATE_FOLDER_NAME_BEGINNING: &str = "secret-store-certificates-";

/// What:
/// How old a folder must be before the sweep may remove it.
/// Why:
/// A prepared container that waits and a build step have a folder before a door holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES = 60 * 60 * 1000;
/// ```
pub const AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES: Duration = Duration::from_secs(60 * 60);

/// What:
/// Opens a real folder without following a link.
/// Why:
/// A link in the runtime folder must not lead the lock or the removal somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openFolder = (path: string) => openSync(path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW);
/// ```
fn open_folder(path: &Path) -> io::Result<File> {
    // What:
    // The options for one folder.
    // Why:
    // They set the read access and the two Linux flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { read: true, flags: O_DIRECTORY | O_NOFOLLOW };
    // ```
    let mut options: OpenOptions = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW);
    return options.open(path);
}

/// What:
/// Holds the exclusive lock of one certificate folder for its door.
/// Why:
/// The sweep leaves a folder while its door lives,
/// and the kernel drops the lock when that process ends in any way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockCertificateFolderForItsDoor(folder: string): File
/// ```
pub fn lock_certificate_folder_for_its_door(folder: &Path) -> Result<File, String> {
    // What:
    // The open folder whose lock the returned handle keeps.
    // Why:
    // Closing the handle ends the lock,
    // so the caller holds it as long as its door lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openFolder(folder);
    // ```
    let opened: File = open_folder(folder).map_err(|problem| {
        return format!(
            "the certificates folder {} cannot be opened: {problem}",
            folder.display()
        );
    })?;
    return match flock(&opened, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(opened),
        Err(error) => {
            // What:
            // The lock error as the standard library's error.
            // Why:
            // Its kind tells a held lock from another failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const problem = new Error(String(error));
            // ```
            let problem: io::Error = io::Error::from(error);
            if problem.kind() == io::ErrorKind::WouldBlock {
                Err(format!(
                    "the certificates folder {} is being removed",
                    folder.display()
                ))
            } else {
                Err(format!(
                    "the certificates folder {} cannot be locked: {problem}",
                    folder.display()
                ))
            }
        }
    };
}

/// What:
/// Tries to lock one old folder for its removal.
/// `None` means that another process holds its lock.
/// Why:
/// A folder with a live door must never go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockForRemoval(folder: string): File | undefined
/// ```
fn lock_folder_for_removal(folder: &Path) -> io::Result<Option<File>> {
    // What:
    // The open folder that the removal keeps locked.
    // Why:
    // No door can take the lock while the folder is being removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = openFolder(folder);
    // ```
    let opened: File = open_folder(folder)?;
    return match flock(&opened, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Some(opened)),
        Err(error) => {
            // What:
            // The lock error as the standard library's error.
            // Why:
            // `WouldBlock` says that a door holds the lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const problem = new Error(String(error));
            // ```
            let problem: io::Error = io::Error::from(error);
            if problem.kind() == io::ErrorKind::WouldBlock {
                Ok(None)
            } else {
                Err(problem)
            }
        }
    };
}

/// What:
/// Removes certificate folders older than an hour that nobody holds.
/// Why:
/// A container that never started leaves its folder until the next preparation removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeOldFoldersNobodyHolds(base: string): void
/// ```
pub fn remove_old_folders_nobody_holds(base: &Path) -> Result<(), String> {
    // What:
    // Every entry in the runtime folder of the person.
    // Why:
    // The certificate folders lie among other entries there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(base, { withFileTypes: true });
    // ```
    let entries = fs::read_dir(base).map_err(|problem| {
        return format!("{} cannot be looked at: {problem}", base.display());
    })?;
    // What:
    // The moment that decides whether a folder is old.
    // Why:
    // It is read once for the whole sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = Date.now();
    // ```
    let now: SystemTime = SystemTime::now();
    for entry in entries {
        // What:
        // One entry of the runtime folder.
        // Why:
        // Its name and path tell whether it is a certificate folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entries.next();
        // ```
        let read_entry = entry.map_err(|problem| {
            return format!("{} cannot be read: {problem}", base.display());
        })?;
        // What:
        // The name of the entry.
        // Why:
        // Only folders whose name begins like ours are looked at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: String = read_entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(CERTIFICATE_FOLDER_NAME_BEGINNING) {
            continue;
        }
        // What:
        // The path of the certificate folder.
        // Why:
        // Its age, kind and contents are checked and it is removed here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(base, name);
        // ```
        let path: PathBuf = read_entry.path();
        // What:
        // What the path names without following a link.
        // Why:
        // Only a real folder is removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const details = lstatSync(path);
        // ```
        let details = match fs::symlink_metadata(&path) {
            Ok(details) => details,
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => continue,
            Err(problem) => {
                return Err(format!("{} cannot be looked at: {problem}", path.display()));
            }
        };
        if !details.file_type().is_dir() {
            continue;
        }
        // What:
        // When the folder was last changed.
        // Why:
        // A young folder may be waiting for its door.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modified = details.mtime;
        // ```
        let modified: SystemTime = details.modified().map_err(|problem| {
            return format!("{} cannot be looked at: {problem}", path.display());
        })?;
        // What:
        // How long ago the folder was last changed.
        // Why:
        // A time in the future is no old folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const age = now - modified;
        // ```
        let age: Duration = match now.duration_since(modified) {
            Ok(age) => age,
            Err(_) => continue,
        };
        if age < AGE_BEFORE_A_FOLDER_NOBODY_HOLDS_GOES {
            continue;
        }
        // What:
        // The lock on the old folder,
        // or `None` when a door holds it.
        // Why:
        // The lock stays held until the folder is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lock = tryLock(path);
        // ```
        let lock: File = match lock_folder_for_removal(&path) {
            Ok(Some(lock)) => lock,
            Ok(None) => continue,
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => continue,
            Err(problem) => {
                return Err(format!("{} cannot be locked: {problem}", path.display()));
            }
        };
        match fs::remove_dir_all(&path) {
            Ok(()) => {}
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => {}
            Err(problem) => {
                return Err(format!("{} cannot be removed: {problem}", path.display()));
            }
        }
        drop(lock);
    }
    return Ok(());
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // locks_and_stale_folders_of_certificates.unit.test.ts
/// ```
#[cfg(test)]
#[path = "locks_and_stale_folders_of_certificates_tests.rs"]
mod tests;
