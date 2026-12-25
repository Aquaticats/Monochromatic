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
/// Import two additions that exist only on Unix-like systems.
/// `OpenOptionsExt` sets who may read a file from the moment it exists,
/// and `PermissionsExt` makes such permissions out of a number.
/// Why:
/// A file that is made first and protected afterwards could be read in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await open(path, 'wx', 0o600);
/// ```
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};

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
/// Only the owner may read and write.
/// `0o` marks a number in the notation that permissions use.
/// Why:
/// Nobody else should see the new file before it is complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONLY_THE_OWNER = 0o600;
/// ```
const ONLY_THE_OWNER: u32 = 0o600;

/// What:
/// Writes `contents` to `temporary`,
/// then gives that file the name `path`.
/// `mode` says who may read it in the end.
/// Both have to be in the same folder.
/// Why:
/// Giving a file a new name happens at once,
/// also when another file had that name before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeInOneStep({ path, temporary, contents, mode }): Promise<void>
/// ```
pub fn write_in_one_step(
    path: &Path,
    temporary: &Path,
    contents: &[u8],
    mode: u32,
) -> io::Result<()> {
    let written: io::Result<()> = write_and_rename(path, temporary, contents, mode);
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
/// The steps themselves,
/// without the cleaning up.
/// Why:
/// Each step can fail,
/// and the caller cleans up after all of them in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeAndRename({ path, temporary, contents, mode }): Promise<void>
/// ```
fn write_and_rename(
    path: &Path,
    temporary: &Path,
    contents: &[u8],
    mode: u32,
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
    file.set_permissions(fs::Permissions::from_mode(mode))?;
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
/// Waits until the disk knows which files are in the folder of `path`.
/// Why:
/// A secret that was removed must not come back after a power cut,
/// and a new one must not vanish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rememberTheFolder(path: string): Promise<void>
/// ```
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
