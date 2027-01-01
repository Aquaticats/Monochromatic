//! What:
//! Finds the file of a program that was typed by its name.
//! Why:
//! The rules name programs by their full paths.
//! A name alone could be a different file in every folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: which
//! ```

/// What:
/// Files.
/// Why:
/// A name that leads to another file is followed to the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpath } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// Text of the system,
/// which can hold bytes that are no text.
/// Why:
/// The list of folders comes in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsStr;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// It says why a program was not found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// Whether a file may be started.
/// Why:
/// A text with the same name in an earlier folder is not the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access, constants } from 'node:fs/promises';
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
/// The types for paths.
/// Why:
/// The answer is a full one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The full path of a program,
/// with every link followed to its end.
/// `folders` is the variable `PATH`.
/// Why:
/// What is checked is then the very file that will be started.
/// A name with a `/` in it is a path already,
/// as in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function findProgram(typed: string, folders: string): Promise<string>
/// ```
pub fn find_program(
    typed: &OsStr,
    folders: &OsStr,
) -> io::Result<PathBuf> {
    if typed.as_encoded_bytes().contains(&b'/') {
        return fs::canonicalize(typed);
    }
    for folder in std::env::split_paths(folders) {
        let path: PathBuf = folder.join(typed);
        if can_be_started(&path) {
            return fs::canonicalize(path);
        }
    }
    return Err(io::Error::new(
        io::ErrorKind::NotFound,
        "it is in none of the folders in PATH",
    ));
}

/// What:
/// Whether there is a file here that may be started.
/// Why:
/// Shells pass over everything else as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function canBeStarted(path: string): Promise<boolean>
/// ```
fn can_be_started(path: &Path) -> bool {
    return match fs::metadata(path) {
        Ok(details) => details.is_file() && details.permissions().mode() & 0o111 != 0,
        Err(_) => false,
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
/// // finding_a_program.unit.test.ts
/// ```
#[cfg(test)]
#[path = "finding_a_program_tests.rs"]
mod tests;
