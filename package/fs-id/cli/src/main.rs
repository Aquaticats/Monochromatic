//! What:
//!     Prints the filesystem identity of each path given,
//!     and says whether it survives a reboot.
//! Why:
//!     It shows on a real computer what `monochromatic-fs-id` answers,
//!     without needing a checkout or Node.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `cli.rs`:
//!   the command-line options and clap's derive declaration.
//! - `text_escaping.rs`:
//!   escapes paths and text for single-line records.
//! - `output_lines.rs`:
//!   formats each stdout record and each stderr failure line.
//! - `main.rs`:
//!   asks the library for each path and writes the records.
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
///     The text of each line the command prints.
/// Why:
///     Formatting and escaping are tested apart from process startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { errorLineFor, lineFor, writeErrorLineFor } from './output_lines.ts';
/// ```
mod output_lines;
/// What:
///     The escaping of paths and text.
/// Why:
///     Every stdout and stderr line stays one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapedPath, escapedText } from './text_escaping.ts';
/// ```
mod text_escaping;

/// What:
///     `Cli` is the parsed command line,
///     and `Parser` gives `Cli::parse()`.
/// Why:
///     This file turns those options into the paths to ask about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
use crate::cli::Cli;
/// What:
///     The line formatters beside this file.
/// Why:
///     `run` writes their strings without formatting records itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { errorLineFor, lineFor, writeErrorLineFor } from './output_lines.ts';
/// ```
use crate::output_lines::{
    error_line_for,
    line_for,
    write_error_line_for,
};
/// What:
///     `Parser` gives the `Cli::parse()` method that reads process arguments.
/// Why:
///     Parsing,
///     help and version come from clap's declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///     The library's entry point and options type.
/// Why:
///     The command asks the library for each path's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveFsIdWith, type ResolveOptions } from '@monochromatic-dev/fs-id-core';
/// ```
use monochromatic_fs_id::{
    ResolveOptions,
    resolve_fs_id_with,
};
/// What:
///     The standard output and error streams,
///     and the `Write` trait behind their write calls.
/// Why:
///     A closed pipe and a full disk must not panic the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stderr, stdout } from 'node:process';
/// ```
use std::io::{
    self,
    Write,
};
/// What:
///     `ExitCode` is the status a program returns to the operating system.
/// Why:
///     A failed path or a failed write makes the command end with a failing status.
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
///     Locks both output streams and runs the command through them.
/// Why:
///     Writing through locked handles reports a closed pipe or full disk as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(cli: Cli): number {
///   return runWith(cli, process.stdout, process.stderr);
/// }
/// ```
fn run(cli: Cli) -> ExitCode {
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut output = stdout.lock();
    let mut errors = stderr.lock();
    return run_with(cli, &mut output, &mut errors);
}

/// What:
///     Prints one record for each path and keeps going after a path fails.
/// Why:
///     One bad path must not hide the answers for the other paths,
///     and a script still sees a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWith(cli: Cli, output: Writer, errors: Writer): number { ... }
/// ```
fn run_with<W: Write, E: Write>(
    cli: Cli,
    output: &mut W,
    errors: &mut E,
) -> ExitCode {
    let preserve_target_path: bool = cli.no_canonicalize;
    // A planted extra started program to show the disk work test turns red; removed in the next commit.
    let _planted_program: io::Result<std::process::Output> =
        std::process::Command::new("findmnt").output();
    // `mut` lets the failure flag change while the loop runs.
    let mut failed: bool = false;
    for path in cli.paths {
        // `ResolveOptions` is a struct literal: every field is named here.
        let options: ResolveOptions = ResolveOptions {
            emit_diagnostics: false,
            preserve_target_path,
        };
        // `match` looks inside `Result`: an answer on the left, an error on the right.
        match resolve_fs_id_with(&path, options) {
            Ok(resolution) => {
                let line: String = line_for(&path, resolution);
                // `match` handles the write result, whose `Err` arm names the error's kind.
                match write_record(output, &line) {
                    Ok(()) => {}
                    Err(write_error) if write_error.kind() == io::ErrorKind::BrokenPipe => {
                        if failed {
                            return ExitCode::FAILURE;
                        }
                        return ExitCode::SUCCESS;
                    }
                    Err(write_error) => {
                        let report: String = write_error_line_for("standard output", &write_error);
                        // Standard error may be closed too; the failing status is all that is left.
                        let _report_result: io::Result<()> = write_record(errors, &report);
                        return ExitCode::FAILURE;
                    }
                }
            }
            Err(error) => {
                let line: String = error_line_for(&path, &error);
                match write_record(errors, &line) {
                    Ok(()) => {
                        failed = true;
                    }
                    Err(write_error) if write_error.kind() == io::ErrorKind::BrokenPipe => {
                        return ExitCode::FAILURE;
                    }
                    Err(_) => {
                        failed = true;
                    }
                }
            }
        }
    }
    if failed {
        return ExitCode::FAILURE;
    }
    return ExitCode::SUCCESS;
}

/// What:
///     Writes one record and its newline,
///     then flushes so a closed pipe or full disk reports its error here.
/// Why:
///     `println!` panics on a write failure instead of returning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecord(writer: Writer, line: string): void // throws
/// ```
fn write_record<W: Write>(
    writer: &mut W,
    line: &str,
) -> io::Result<()> {
    // `?` returns the write error without panicking.
    writer.write_all(line.as_bytes())?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
