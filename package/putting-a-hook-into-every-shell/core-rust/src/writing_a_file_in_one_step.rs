//! What:
//! Replaces a file in one step.
//! Why:
//! The computer can stop at any moment.
//! Afterwards there must be the old secret or the new one,
//! and never half of one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: write-file-atomic
//! ```

/// What:
/// Import the standard library's files.
/// `fs` holds the functions for whole files,
/// `File` is an open file,
/// and `OpenOptions` says how to open one.
/// Why:
/// The new file has to be made in a way that never takes over an existing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, rename, unlink } from 'node:fs/promises';
/// ```
use std::fs::{
    self,
    File,
    OpenOptions,
};

/// What:
/// Import the standard library's part for reading and writing.
/// `Write` makes `write_all` available on an open file.
/// Why:
/// `io::Result` is also what every function here gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fileHandle.writeFile()`.
/// ```
use std::io::{
    self,
    Write,
};

/// What:
/// Import three additions that exist only on Unix-like systems.
/// `OpenOptionsExt` sets who may read a file from the moment it exists,
/// `PermissionsExt` makes such permissions out of a number,
/// and `fchown` gives an open file to another group.
/// Why:
/// A file that is made first and protected afterwards could be read in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await open(path, 'wx', 0o600);
/// ```
#[cfg(unix)]
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
    fchown,
};

/// What:
/// Import the additions that exist only on Windows.
/// `OpenOptionsExt` adds the flag that lets a folder be opened as a handle.
/// Why:
/// Windows refuses to flush a folder without that flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = openSync(path, 'r+', FILE_FLAG_BACKUP_SEMANTICS);
/// ```
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

/// What:
/// Import the flag that lets Windows open a folder as a handle.
/// Why:
/// The folder holding a replaced file has to be flushed as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;
/// ```
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

/// What:
/// Import the type for a borrowed path.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// These functions only look at paths that belong to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// Import the copy of a file's access list on Windows.
/// Why:
/// A new file on Windows gets the access list of its folder,
/// and the file it replaces may have had another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepTheAccessListOf } from './a_files_access_list_on_windows.ts';
/// ```
#[cfg(windows)]
use crate::a_files_access_list_on_windows::keep_the_access_list_of;

/// What:
/// Only the owner may read and write.
/// `0o` marks a number in the notation that permissions use.
/// Why:
/// Nobody else should see the new file before it is complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_THE_OWNER = 0o600;
/// ```
#[cfg(unix)]
const ONLY_THE_OWNER: u32 = 0o600;

/// What:
/// Who may use a file in the end on Unix.
/// Why:
/// The group is set before the mode,
/// because changing the group takes some marks of a mode away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Access = { mode: number; group?: number };
/// ```
#[cfg(unix)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Access {
    /// Who may read,
    /// write and start it.
    pub mode: u32,
    /// The group it belongs to,
    /// or `None` for the one that Linux gives it.
    pub group: Option<u32>,
}

/// What:
/// Who may use a file in the end on Windows.
/// Windows has no mode of a file and no group;
/// its access list is kept by `write_in_one_step` itself.
/// Why:
/// Callers name the same value on both systems,
/// and Windows has no mode or group to put in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Access = Record<string, never>;
/// ```
#[cfg(windows)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Access {}

/// What:
/// Writes `contents` to `temporary`,
/// then gives that file the name `path`.
/// `access` says who may use it in the end.
/// Both have to be in the same folder.
/// Why:
/// Giving a file a new name happens at once,
/// also when another file had that name before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeInOneStep({ path, temporary, contents, access }): Promise<void>
/// ```
pub fn write_in_one_step(
    path: &Path,
    temporary: &Path,
    contents: &[u8],
    access: Access,
) -> io::Result<()> {
    let written: io::Result<()> = write_and_rename(path, temporary, contents, access);
    // What:
    // `if let Err(problem) = written` runs only after a failure.
    // Why:
    // The unfinished file is of no use to anyone.
    // The first problem is the one worth telling,
    // so one while cleaning up is only added to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } catch (problem) { await unlink(temporary); throw problem; }
    // ```
    if let Err(problem) = written {
        return match fs::remove_file(temporary) {
            Ok(()) => Err(problem),
            Err(cleaning) if cleaning.kind() == io::ErrorKind::NotFound => Err(problem),
            Err(cleaning) => Err(io::Error::new(
                problem.kind(),
                format!(
                    "{problem}; and {} is left over: {cleaning}",
                    temporary.display()
                ),
            )),
        };
    }
    return Ok(());
}

/// What:
/// The Unix steps themselves,
/// without the cleaning up.
/// Why:
/// Each step can fail,
/// and the caller cleans up after all of them in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAndRename({ path, temporary, contents, access }): Promise<void>
/// ```
#[cfg(unix)]
fn write_and_rename(
    path: &Path,
    temporary: &Path,
    contents: &[u8],
    access: Access,
) -> io::Result<()> {
    // What:
    // `create_new` fails when the file is already there,
    // and the `?` at the end passes any failure to the caller.
    // Why:
    // A second program writing the same secret must not end up in the same file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(temporary, 'wx', 0o600);
    // ```
    let mut file: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(ONLY_THE_OWNER)
        .open(temporary)?;
    file.write_all(contents)?;
    if access.group.is_some() {
        fchown(&file, None, access.group)?;
    }
    file.set_permissions(fs::Permissions::from_mode(access.mode))?;
    // What:
    // `sync_all` waits until the disk has the contents.
    // Why:
    // The old secret goes away with the next step.
    // After a power cut an empty file could be all that is left,
    // and a secret cannot be made again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.sync();
    // ```
    file.sync_all()?;
    fs::rename(temporary, path)?;
    return remember_the_folder(path);
}

/// What:
/// The Windows steps themselves,
/// without the cleaning up.
/// The access list of the file that is replaced is copied onto the new one.
/// Why:
/// Windows has no mode to carry over,
/// and a new file would otherwise get the access list of its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAndRename({ path, temporary, contents }): Promise<void>
/// ```
#[cfg(windows)]
fn write_and_rename(
    path: &Path,
    temporary: &Path,
    contents: &[u8],
    _access: Access,
) -> io::Result<()> {
    // What:
    // `create_new` fails when the file is already there,
    // and the `?` at the end passes any failure to the caller.
    // Why:
    // A second program writing the same file must not end up in the same one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(temporary, 'wx');
    // ```
    let mut file: File = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temporary)?;
    file.write_all(contents)?;
    // What:
    // `sync_all` waits until the disk has the contents.
    // Why:
    // The old file goes away with the next step,
    // and nothing else reports a write that failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.sync();
    // ```
    file.sync_all()?;
    // What:
    // The temporary file is closed before it takes the name of the old file.
    // Why:
    // Windows refuses to rename a file that another handle still holds open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await fileHandle.close();
    // ```
    drop(file);
    // What:
    // `keep_the_access_list_of` copies the old file's access list to the new one.
    // Why:
    // The file that is replaced must keep who may read and write it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // keepTheAccessListOf(path, temporary);
    // ```
    keep_the_access_list_of(path, temporary)?;
    fs::rename(temporary, path)?;
    return remember_the_folder(path);
}

/// What:
/// Waits until the disk knows which files are in the folder of `path` on Unix.
/// Why:
/// A secret that was removed must not come back after a power cut,
/// and a new one must not vanish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rememberTheFolder(path: string): Promise<void>
/// ```
#[cfg(unix)]
pub fn remember_the_folder(path: &Path) -> io::Result<()> {
    let Some(folder) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is in no folder", path.display()),
        ));
    };
    return File::open(folder)?.sync_all();
}

/// What:
/// Waits until the disk knows which files are in the folder of `path` on Windows.
/// Why:
/// A secret that was removed must not come back after a power cut,
/// and a new one must not vanish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rememberTheFolder(path: string): Promise<void>
/// ```
#[cfg(windows)]
pub fn remember_the_folder(path: &Path) -> io::Result<()> {
    let Some(folder) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is in no folder", path.display()),
        ));
    };
    // What:
    // A folder is opened with the flag that lets Windows hand out a folder handle.
    // Why:
    // Without the flag Windows refuses to open a folder at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(folder, 'r+', FILE_FLAG_BACKUP_SEMANTICS);
    // ```
    let handle: File = OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(folder)?;
    return match handle.sync_all() {
        Ok(()) => Ok(()),
        // What:
        // A filesystem that does not flush folders answers with a permission error.
        // Why:
        // The folder was opened and the entry is already in the file system's journal,
        // so a flush that is not offered is no failure of the write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { handle.sync(); } catch (e) { if (e.code !== 'EACCES') throw e; }
        // ```
        Err(problem) if problem.kind() == io::ErrorKind::PermissionDenied => Ok(()),
        Err(problem) => Err(problem),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writing_a_file_in_one_step.unit.test.ts
/// ```
#[cfg(test)]
#[path = "writing_a_file_in_one_step_tests.rs"]
mod tests;
