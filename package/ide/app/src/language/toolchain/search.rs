//! Looking a server program up in the directories the toolchain provides for a project,
//!  and building the `PATH` the confined server gets.
//!
//! The toolchain's directories come first,
//!  then the application's own `PATH`.
//!  A program must be a regular file with an execute bit.

/// Imports `is_executable` and `resolve_executable` from `crate::language::launch`.
use crate::language::launch::{
    is_executable,
    resolve_executable,
};
/// What:
///  `OsString` is text that may not be valid Unicode (sibling:
///  `String`);
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  `PATH` entries are file names,
///  which are not guaranteed to be Unicode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::{
    ffi::OsString,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  Find a server program for a project the toolchain serves:
///  a command with a path separator is taken relative to the project root,
///  a bare name is searched in `directories`,
///  then in the application's `PATH`.
///  `Option<PathBuf>` is the program,
///  or nothing when it was not found.
/// Why:
///  The project's own tools win over the stale `PATH` of the desktop session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProgram(command: string, root: string, directories: string[]): string | undefined
/// ```
pub fn find_program(
    command: &str,
    root: &Path,
    directories: &[PathBuf],
) -> Option<PathBuf> {
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    return find_program_in(
        command,
        root,
        directories,
        &std::env::split_paths(&inherited).collect::<Vec<PathBuf>>(),
    );
}

/// What:
///  `find_program` with the application's `PATH` given as a list of directories.
/// Why:
///  A test passes its own directories instead of changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProgramIn(command: string, root: string, directories: string[], inherited: string[]): string | undefined
/// ```
pub fn find_program_in(
    command: &str,
    root: &Path,
    directories: &[PathBuf],
    inherited: &[PathBuf],
) -> Option<PathBuf> {
    if command.contains('/') {
        return resolve_executable(command, root);
    }
    // A relative entry would depend on the working directory; only absolute ones are trusted.
    for directory in directories.iter().chain(inherited.iter()) {
        if !directory.is_absolute() {
            continue;
        }
        let candidate = directory.join(command);
        if !is_executable(&candidate) {
            continue;
        }
        return Some(candidate);
    }
    return None;
}

/// What:
///  The `PATH` value a confined server gets:
///  the toolchain's directories first,
///  then `inherited`.
///  A directory whose name contains the separator `:` cannot stand in a `PATH` and is left out,
///  as is one that is not valid Unicode (Helix stores variables as text).
/// Why:
///  A Node server's launcher starts with `#!/usr/bin/env node`,
///  which needs the project's `node` on `PATH` inside the sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchPath(directories: string[], inherited?: string): string
/// ```
pub fn search_path(
    directories: &[PathBuf],
    inherited: Option<OsString>,
) -> Option<String> {
    let mut entries: Vec<PathBuf> = Vec::new();
    for directory in directories {
        let usable = match directory.to_str() {
            Some(text) => !text.contains(':'),
            None => false,
        };
        if usable {
            entries.push(directory.clone());
        } else {
            tracing::warn!(directory = %directory.display(), "a toolchain directory cannot be part of PATH and is left out");
        }
    }
    if let Some(application) = inherited {
        entries.extend(std::env::split_paths(&application));
    }
    // `join_paths` fails only for an entry containing the separator, which inherited entries cannot.
    let joined = std::env::join_paths(entries).ok()?;
    return joined.into_string().ok();
}

/// Lookup order
///  and `PATH` construction on disposable directories.
#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
