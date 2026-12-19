//! What:
//!     Prints the filesystem identity of each path given,
//!     and says whether it survives a reboot.
//! Why:
//!     It shows on a real computer what `monochromatic-fs-id` answers,
//!     without needing a checkout or Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const path of process.argv.slice(2)) console.log(resolveFsId(path));
//! ```

/// What:
///     The parsed options,
///     as the fields of one struct.
/// Why:
///     `main` reads options only through this module,
///     so clap owns parsing,
///     help and version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
mod cli;

/// What:
///     `Cli`,
///     declared beside this file.
/// Why:
///     `main` parses the conditions itself rather than adding a second parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
use crate::cli::Cli;
/// What:
///     `Cli` is the parsed command line and `Parser` gives `Cli::parse()`.
/// Why:
///     This file turns those options into the paths to ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// // const options = parseArgs({ allowPositionals: true });
/// ```
use clap::Parser;
/// What:
///     The library's entry points and result types.
/// Why:
///     The command prints what they hold and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FsIdError, type FsIdResolution, resolveFsIdWith } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    FsIdError,
    FsIdResolution,
    ResolveOptions,
    resolve_fs_id_with,
};
/// What:
///     A borrowed path.
///     Its sibling `PathBuf` owns the text of the path.
/// Why:
///     The error line names the path without taking ownership from the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;
/// What:
///     `ExitCode` is the status a program returns to the operating system.
/// Why:
///     A failed path makes the command end with a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = 1
/// ```
use std::process::ExitCode;

/// What:
///     Runs the command for the arguments it was given.
/// Why:
///     Returning `ExitCode` keeps the program's status visible to a script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number // process exit code
/// ```
fn main() -> ExitCode {
    // `Cli::parse()` reads the process arguments, or prints help and ends the program.
    return run(Cli::parse());
}

/// What:
///     Prints one line for each path and keeps going after a path fails.
/// Why:
///     One bad path must not hide the answers for the other paths,
///     and a script still sees a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(cli: Cli): number { ... }
/// ```
fn run(cli: Cli) -> ExitCode {
    // `mut` lets the failure flag change while the loop runs.
    let mut failed: bool = false;
    for path in cli.paths {
        // `ResolveOptions` is a struct literal: every field is named here.
        let options: ResolveOptions = ResolveOptions {
            emit_diagnostics: false,
            preserve_target_path: cli.no_follow,
        };
        // `match` looks inside `Result`: an answer on the left, an error on the right.
        match resolve_fs_id_with(&path, options) {
            Ok(resolution) => {
                println!("{}", line_for(resolution));
            }
            Err(error) => {
                // `eprintln!` writes the diagnostic to standard error.
                eprintln!("{}", error_line_for(&path, &error));
                failed = true;
            }
        }
    }
    if failed {
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     One output line:
///     the identity,
///     a tab,
///     `stable` or `runtime`,
///     a tab,
///     and the reason when there is no stable identity.
/// Why:
///     It keeps the format the removed example program printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineFor(resolution: FsIdResolution): string {
///   return `${resolution.value}\t${resolution.isStable ? 'stable' : 'runtime'}\t${resolution.reason ?? ''}`;
/// }
/// ```
fn line_for(resolution: FsIdResolution) -> String {
    // Whether the identity survives a reboot is read before the fields are moved out.
    let stability: &str = if resolution.is_stable() {
        "stable"
    } else {
        "runtime"
    };
    // `unwrap_or_default` gives an empty text when there is no reason.
    let reason: String = resolution.reason.unwrap_or_default();
    return format!("{}\t{stability}\t{reason}", resolution.value);
}

/// What:
///     The line a failed path writes to standard error,
///     naming the path and the library's error.
/// Why:
///     A caller must know which of several paths failed,
///     even when the error itself does not name one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorLineFor(path: string, error: FsIdError): string {
///   return `fs-id: ${path}: ${error}`;
/// }
/// ```
fn error_line_for(
    path: &Path,
    error: &FsIdError,
) -> String {
    return format!("fs-id: {}: {error}", path.display());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
