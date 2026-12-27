//! What:
//! Checks the files and the certificates folder that a door hook needs.
//! Why:
//! A hook runs on a path that Podman and this program both know,
//! and it removes exactly the certificates folder of its own container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function checkSettingFile(path: string, purpose: string): string;
//! function checkCertificatesFolder(path: string): string;
//! function removeCertificatesFolder(path: string | undefined): void;
//! ```

/// What:
/// Files and folders.
/// Why:
/// The hook checks what its options name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync, statSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};

/// What:
/// The standard library's part for errors.
/// Why:
/// A folder that is no longer there is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The types for paths.
/// Why:
/// The names,
/// hosts and certificates options name files.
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
/// Writing a line into the journal.
/// Why:
/// A folder that cannot be removed is reported to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journal } from '../telling_the_person/lines_in_the_journal.ts';
/// ```
use crate::telling_the_person::lines_in_the_journal::journal;

/// What:
/// The exclusive lock of the certificate folder of one door.
/// Why:
/// The sweep leaves the folder while its door lives,
/// also after the door is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockCertificateFolderForItsDoor } from '../certificate_folder_of_a_container/locks_and_stale_folders_of_certificates.ts';
/// ```
use crate::certificate_folder_of_a_container::locks_and_stale_folders_of_certificates::lock_certificate_folder_for_its_door;

/// What:
/// Checks a file named by an option and gives back its absolute path.
/// Why:
/// The helper runs in `/` and mounts exactly that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkSettingFile(path: string, purpose: string): string;
/// ```
pub(super) fn check_setting_file(
    path: &Path,
    purpose: &str,
) -> Result<PathBuf, String> {
    // What:
    // The absolute path with every link followed.
    // Why:
    // The helper has no working folder to resolve a relative path against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved = realpathSync(path);
    // ```
    let resolved: PathBuf = fs::canonicalize(path).map_err(|problem| {
        return format!(
            "the {purpose} file {} cannot be read: {problem}",
            path.display()
        );
    })?;
    // What:
    // What kind of thing the path names.
    // Why:
    // Only an ordinary file can be mounted in place of a settings file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = statSync(resolved);
    // ```
    let metadata = fs::metadata(&resolved).map_err(|problem| {
        return format!(
            "the {purpose} file {} cannot be read: {problem}",
            path.display()
        );
    })?;
    if !metadata.is_file() {
        return Err(format!(
            "the {purpose} file {} is not an ordinary file",
            path.display()
        ));
    }
    return Ok(resolved);
}

/// What:
/// The absolute path of the certificates folder of one container.
/// Why:
/// The helper removes exactly the folder that Podman mounted into the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCertificatesFolder(path: string): string;
/// ```
pub(super) fn check_certificates_folder(path: &Path) -> Result<PathBuf, String> {
    let resolved: PathBuf = fs::canonicalize(path).map_err(|problem| {
        return format!(
            "the certificates folder {} cannot be read: {problem}",
            path.display()
        );
    })?;
    let metadata = fs::metadata(&resolved).map_err(|problem| {
        return format!(
            "the certificates folder {} cannot be read: {problem}",
            path.display()
        );
    })?;
    if !metadata.is_dir() {
        return Err(format!(
            "the certificates folder {} is not a folder",
            path.display()
        ));
    }
    return Ok(resolved);
}

/// What:
/// Takes the exclusive lock on the certificates folder of one container.
/// Why:
/// The returned handle keeps the lock until the door ends,
/// and the sweep removes only folders that no door holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockCertificatesFolder(path: string): File;
/// ```
pub(super) fn lock_certificates_folder(path: &Path) -> Result<File, String> {
    return lock_certificate_folder_for_its_door(path);
}

/// What:
/// Removes the certificates folder of one container.
/// Why:
/// Nothing of this container stays behind when it has ended,
/// also when the container was killed.
/// A folder that is no longer there is no failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeCertificatesFolder(folder: string | undefined): void;
/// ```
pub(super) fn remove_certificates_folder(folder: Option<&Path>) {
    let Some(path) = folder else {
        return;
    };
    match fs::remove_dir_all(path) {
        Ok(()) => {}
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {}
        Err(problem) => journal(&format!(
            "secret: the certificates folder {} cannot be removed: {problem}",
            path.display()
        )),
    }
}
