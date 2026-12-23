//! What:
//! Finds a program by name on the search path of one environment snapshot,
//! the way Starship's `create_command` resolves it through `which`.
//! Why:
//! A prompt must run the program a shell would find in `PATH`,
//! never a file of that name in the working folder,
//! and a test must supply its own search path without touching the process environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function findProgramOnTheSearchPath(machine: MachineThePromptRunsOn, program: string): string | undefined;
//! ```

/// Import the search-path splitter.
/// What:
/// `std::env::split_paths` splits a `PATH` value into paths with the platform's separator,
/// `:` on Unix and `;` on Windows.
/// Why:
/// The snapshot's `PATH` must be split by the platform's own rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delimiter, join } from 'node:path';
/// ```
use std::env;

/// Import the borrowed text type.
/// What:
/// `OsStr` is a borrowed text in the operating system's encoding,
/// which need not be valid UTF-8.
/// Its siblings are `OsString`,
/// which owns such text,
/// and `str`,
/// which is always valid UTF-8.
/// Why:
/// A `PATH` value may hold bytes that are not UTF-8,
/// and `split_paths` takes it as an `OsStr`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment strings are strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the owned path type.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is the same path lent to a function.
/// Why:
/// The found program path is joined together and returned to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the executable-file test.
/// What:
/// `is_executable_file` says whether a path is an executable regular file.
/// Why:
/// A directory or non-executable file named like a program is not the program a shell would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isExecutableFile } from './reading_a_file_with_starships_bounds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::is_executable_file;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and the file-tree root.
/// Its siblings are the other readers of the same type.
/// Why:
/// The search path is read from the snapshot so a test never reads this process's real `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// Finds the first executable program with this name on the snapshot's `PATH`.
/// `Option<PathBuf>` is either the found path or nothing;
/// its siblings are `Result<PathBuf, Error>` for a failure with a reason,
/// and a plain `PathBuf` that cannot say "not found".
/// Why:
/// Starship resolves every command through `which` before spawning it,
/// so a missing program gives no result without starting anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProgramOnTheSearchPath(machine: MachineThePromptRunsOn, program: string): string | undefined
/// ```
pub fn find_program_on_the_search_path(
    machine: &MachineThePromptRunsOn,
    program: &str,
) -> Option<PathBuf> {
    // What:
    // `machine.variable("PATH")` lends the snapshot's `PATH` value as `Option<&OsStr>`;
    // `?` returns `None` when the variable is absent.
    // Why:
    // Without a search path no program can be looked up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = machine.environment.get('PATH');
    // if (searchPath === undefined) return undefined;
    // ```
    let search_path: &OsStr = machine.variable("PATH")?;
    // What:
    // `for directory in env::split_paths(search_path)` walks each directory of the search path.
    // Why:
    // The first directory holding an executable candidate is the program a shell would run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of searchPath.split(delimiter)) {
    // ```
    for directory in env::split_paths(search_path) {
        // What:
        // `.as_os_str().is_empty()` tests whether this search-path entry is the empty text.
        // Why:
        // An empty entry is skipped here,
        // as the Google Cloud program lookup in this package skips it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory === '') continue;
        // ```
        if directory.as_os_str().is_empty() {
            continue;
        }
        // What:
        // `.join(program)` appends the program's name to the directory path.
        // Why:
        // The candidate path is the file the operating system would start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(directory, program);
        // ```
        let candidate: PathBuf = directory.join(program);
        if is_executable_file(&candidate) {
            // What:
            // `Some(candidate)` wraps the found owned path as present.
            // Why:
            // The caller starts exactly this file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return candidate;
            // ```
            return Some(candidate);
        }
    }
    return None;
}
