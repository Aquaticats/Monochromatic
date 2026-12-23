//! What:
//!  The wrapper's release smoke step as one program:
//!  it parses one way in,
//!  unpacks an archive when asked,
//!  runs the three wrapper routes and prints each answer and refusal.
//! Why:
//!  The release workflow runs one command before packaging,
//!  and a refusal or passing run must leave no scratch folder behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await smokeStep(process.argv.slice(2));
//! ```

/// What:
///  Imports the shared option parser and its typed input record.
///  The sibling `clap` derive parser here would lose the captured Node
///  diagnostics the existing module already reproduces.
/// Why:
///  Both binary and archive ways in share one parser and one refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine, type SmokeInput } from './native-release-smoke-arguments.ts';
/// ```
use crate::release_smoke_arguments::{
    SmokeInput,
    SmokeInputKind,
    command_line,
};
/// What:
///  Imports real archive extraction and its error enum.
///  The sibling `tar` call inside this module would duplicate extraction;
///  the existing reader owns the executable check and scratch cleanup.
/// Why:
///  `--archive` unpacks a release archive before the same three routes run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extractReleaseArchive } from './native-release-smoke-archive.ts';
/// ```
use crate::release_smoke_archive::{
    ExtractedArchive,
    ReleaseSmokeArchiveError,
    extract_release_archive,
};
/// What:
///  Imports the three-route runner and its error enum.
///  The sibling `smoke_checks` alone builds routes but does not run them;
///  `run_release_smoke_checks` owns the binary check and symlink.
/// Why:
///  One call runs all three routes and returns their verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runReleaseSmokeChecks } from './native-release-smoke-checks.ts';
/// ```
use crate::release_smoke_checks::{
    ReleaseSmokeChecksError,
    SmokeVerdict,
    run_release_smoke_checks,
};
/// What:
///  Imports the two refusal kinds and the checked build refusal type.
///  The sibling `std::io::Error` carries host failures but not the misuse versus
///  refused-build exit-status distinction.
/// Why:
///  The program maps each refusal kind to exit status one or two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeReleaseSmokeError, NativeReleaseSmokeUsageError } from './native-release-smoke-error.ts';
/// ```
use crate::release_smoke_error::{
    ReleaseSmokeError,
    ReleaseSmokeErrorKind,
};
/// What:
///  Imports the outcome record type the existing route runner callback returns.
///  The sibling `SmokeCommandRunner` type alias is in the checks module;
///  this program names the record its closure builds.
/// Why:
///  The closure starts each route through the new command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCommandOutcome } from './native-gate-run.ts';
/// ```
use crate::release_smoke_running_a_command::CommandOutcome;
/// What:
///  Imports the command runner with environment support and the capture limit.
///  The sibling `run_command` has no environment override or 16 MiB limit;
///  this module hands the production runner to the checks.
/// Why:
///  Every route gets a two-minute deadline and Node-compatible maxBuffer failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runReleaseSmokeCommand } from './native-release-smoke-run.ts';
/// ```
use crate::smoke_execution_command_runner::run_release_smoke_command;
/// What:
///  Imports filesystem operations for the scratch parent and temp folders.
///  `DirBuilderExt` is imported below for the owner-only parent mode;
///  `std::fs` reads and creates folders.
/// Why:
///  A passing or refused run leaves no link folder behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  Imports the Unix folder-builder mode extension.
///  The sibling `fs::set_permissions` would also change an existing parent the caller already made;
///  `DirBuilderExt::mode` only affects folders it creates.
/// Why:
///  The scratch parent is owner-only as the TypeScript mode 0700 asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(parent, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// What:
///  Imports `Path` and `PathBuf` for the binary and scratch paths.
///  The sibling `&str` cannot represent native paths without lossy conversion;
///  `PathBuf` owns the scratch parent and binary path.
/// Why:
///  The route checks and extraction work with native paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports `Duration` for the route deadline.
///  Its sibling `u64` milliseconds would be a bare number without units;
///  the command runner takes a typed span.
/// Why:
///  Every route has a two-minute bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const routeDeadlineMilliseconds = 120_000;
/// ```
use std::time::Duration;

/// What:
///  `ROUTE_DEADLINE_MILLISECONDS` is how long one route may take:
///  two minutes,
///  far past a healthy help or version answer.
///  `u64` matches `Duration::from_millis`;
///  the sibling `i32` would allow a negative deadline.
/// Why:
///  A hung start on a runner must not hold a release forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const routeDeadlineMilliseconds = 120_000;
/// ```
const ROUTE_DEADLINE_MILLISECONDS: u64 = 120_000;

/// What:
///  `REFUSED_EXIT_CODE` is the exit status for a refused build or archive.
///  `i32` is the program status width used by the helper functions;
///  the sibling `u8` would restrict conversions at the boundary.
/// Why:
///  The release step distinguishes a refused build from a misuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusedExitCode = 1;
/// ```
const REFUSED_EXIT_CODE: i32 = 1;

/// What:
///  `MISUSE_EXIT_CODE` is the exit status for a wrongly called command.
///  `i32` matches the other status constants;
///  the sibling `u8` would need a cast in `ExitCode::from`.
/// Why:
///  A command-line misuse is no answer about any build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const misuseExitCode = 2;
/// ```
const MISUSE_EXIT_CODE: i32 = 2;

/// What:
///  `OWNER_ONLY_MODE` is the mode of the scratch parent folder.
///  `u32` is the mode type `DirBuilderExt::mode` takes;
///  the sibling `u16` would need a cast.
/// Why:
///  The parent holds links to a release executable and no other account should read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownerOnlyMode = 0o700;
/// ```
const OWNER_ONLY_MODE: u32 = 0o700;

/// What:
///  `ProgramFailure` separates a release smoke refusal from a host filesystem
///  or link failure.
///  An enum keeps the two outcomes exclusive;
///  the sibling `ReleaseSmokeError` alone would misclassify host failures as refused builds with exit status one.
/// Why:
///  `command_line` and the archive reader report typed refusals while folder creation can return a raw host error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeReleaseSmokeError is caught and printed; other errors are rethrown.
/// ```
enum ProgramFailure {
    /// A misuse or refused build with its TypeScript kind.
    Refusal(
        /// What:
        ///     `ReleaseSmokeError` is this program's own typed refusal.
        ///     Its sibling `std::io::Error` carries an operating-system failure rather than a refusal the program composed.
        /// Why:
        ///     this variant is caught and printed,
        ///     while a host failure is rethrown as a crash.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// kind: 'refusal'; error: ReleaseSmokeError
        /// ```
        ReleaseSmokeError,
    ),
    /// A host filesystem failure while creating or removing scratch.
    Host(
        /// What:
        ///     `std::io::Error` is the operating system's own error for a failed file operation.
        ///     Its sibling `ReleaseSmokeError` is the program's composed refusal.
        /// Why:
        ///     the failure is rethrown rather than printed as the program's own refusal,
        ///     so a missing scratch path looks like a crash and not a wrong option.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// kind: 'host'; error: NodeJS.ErrnoException
        /// ```
        std::io::Error,
    ),
}

/// What:
///  `scratch_parent` returns the folder this command keeps its own work in.
///  It reads `RUNNER_TEMP` when the runner names one,
///  otherwise `${HOME}/temp/agent` because the system temporary directory's backing device is unknowable;
///  `PathBuf` owns the result.
/// Why:
///  A runner and this workstation both get a disposable parent that the step never leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchParent = process.env.RUNNER_TEMP ?? join(homedir(), 'temp', 'agent');
/// ```
fn scratch_parent() -> PathBuf {
    // `var_os` reads an optional environment variable without lossy text.
    let runner_temp: Option<std::ffi::OsString> = std::env::var_os("RUNNER_TEMP");
    if let Some(value) = runner_temp {
        // `PathBuf::from` owns the runner's named folder.
        return PathBuf::from(value);
    }
    // `var_os` reads the home folder this process was given.
    let home: Option<std::ffi::OsString> = std::env::var_os("HOME");
    // `PathBuf::from` owns the home path or the current folder fallback.
    let home_path: PathBuf = match home {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from("."),
    };
    // `join` builds `${HOME}/temp/agent` with project rule ATH's layout.
    return home_path.join("temp").join("agent");
}

/// What:
///  `create_run_folders` creates the owner-only scratch parent and one unique link folder inside it.
///  The returned `TempDir` owns the link folder and removes it with its contents when dropped;
///  the sibling plain `PathBuf` would leave the folder behind on every exit.
/// Why:
///  A passing or refused run must leave no link folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(parent, { recursive: true, mode: 0o700 });
/// const path = await mkdtemp(join(parent, 'native-release-smoke-links-'));
/// ```
fn create_run_folders(parent: &Path) -> std::io::Result<tempfile::TempDir> {
    // `DirBuilder` creates missing parent folders with the owner-only mode.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(OWNER_ONLY_MODE)
        .create(parent)?;
    // `tempdir_in` makes one unique folder under the caller's disposable parent.
    return tempfile::Builder::new()
        .prefix("native-release-smoke-links-")
        .tempdir_in(parent);
}

/// What:
///  `exit_code_of_refusal` maps a release smoke error kind to the command's exit status.
///  `&ReleaseSmokeError` borrows the error because only its kind is read.
/// Why:
///  A misuse exits two and a refused build exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = error instanceof NativeReleaseSmokeUsageError ? 2 : 1;
/// ```
fn exit_code_of_refusal(error: &ReleaseSmokeError) -> i32 {
    // `match` maps the two TypeScript error classes to their statuses.
    return match error.kind() {
        ReleaseSmokeErrorKind::Misuse => MISUSE_EXIT_CODE,
        ReleaseSmokeErrorKind::RefusedBuild => REFUSED_EXIT_CODE,
    };
}

/// What:
///  `report_failure` prints one failure's sentence and answers its exit status.
///  `ProgramFailure` is borrowed because the caller ends immediately after reporting;
///  the sibling owned value would move the error for no gain.
/// Why:
///  The release log gets the failure sentence on standard error,
///  with no stack trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(error.message);
/// process.exitCode = error instanceof NativeReleaseSmokeUsageError ? 2 : 1;
/// ```
fn report_failure(failure: &ProgramFailure) -> i32 {
    // `match` prints the sentence each failure carries.
    match failure {
        ProgramFailure::Refusal(error) => {
            // `eprintln!` writes the exact refusal sentence and newline.
            eprintln!("{}", error.message());
            // `exit_code_of_refusal` chooses status one or two.
            return exit_code_of_refusal(error);
        }
        ProgramFailure::Host(error) => {
            // `eprintln!` writes the host failure sentence and newline.
            eprintln!("{error}");
            // `1` is the failure status for a host failure.
            return REFUSED_EXIT_CODE;
        }
    }
}

/// What:
///  `smoke_executable` creates a link folder,
///  runs the three routes over one executable and prints every answer and refusal.
///  `Option<&str>` carries the expected release because `--version` may be absent;
///  the sibling empty `&str` could not distinguish absent from an empty release name.
/// Why:
///  The binary and archive ways in both run the same three routes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function smokeExecutable({ binaryPath, expectedVersion }) {
///   await using folders = await createRunFolders({ parent: scratchParent });
///   const verdict = await runReleaseSmokeChecks({ binaryPath, linkDirectory: folders.path, runCommand: routeCommand, expectedVersion });
///   for (const check of verdict.answered) console.log(`ok: ${check.name}`);
///   for (const finding of verdict.refused) console.error(`${finding.name}: ${finding.reason}`);
///   return verdict.refused.length === 0 ? 0 : refusedExitCode;
/// }
/// ```
fn smoke_executable(
    binary_path: &Path,
    expected_version: Option<&str>,
) -> Result<i32, ProgramFailure> {
    // `scratch_parent` names the disposable folder the link folder lives in.
    let parent: PathBuf = scratch_parent();
    // `create_run_folders` makes the owner-only parent and one unique link folder.
    let folders: tempfile::TempDir = match create_run_folders(parent.as_path()) {
        Ok(created) => created,
        Err(error) => {
            // `Host` keeps a folder creation failure separate from a build refusal.
            return Err(ProgramFailure::Host(error));
        }
    };
    // `runner` starts one route through the environment-capable bounded runner.
    let runner = |program: &str, args: &[String]| -> CommandOutcome {
        return run_release_smoke_command(
            program,
            args,
            Duration::from_millis(ROUTE_DEADLINE_MILLISECONDS),
            None,
        );
    };
    // `run_release_smoke_checks` resolves the binary,
    // links the ZED name and runs the three routes.
    let checked = run_release_smoke_checks(
        binary_path,
        folders.path(),
        &runner,
        expected_version,
    );
    // `match` turns a route verdict or failure into printed output and status.
    let verdict: SmokeVerdict = match checked {
        Ok(value) => value,
        Err(ReleaseSmokeChecksError::Refused(error)) => {
            // `Refusal` lets the program print the sentence and exit one.
            return Err(ProgramFailure::Refusal(error));
        }
        Err(ReleaseSmokeChecksError::Host(error)) => {
            // `Host` carries a filesystem failure while inspecting or linking.
            return Err(ProgramFailure::Host(error));
        }
    };
    // `all_answered` remembers whether any route refused before the lists move.
    let all_answered: bool = verdict.refused.is_empty();
    for check in verdict.answered {
        // `println!` prints one passing route line on standard output.
        println!("ok: {}", check.name);
    }
    for finding in verdict.refused {
        // `eprintln!` prints one refusal line on standard error.
        eprintln!("{}: {}", finding.name, finding.reason);
    }
    if all_answered {
        // `0` is the green exit status for three answered routes.
        return Ok(0);
    }
    // `REFUSED_EXIT_CODE` is the exit status when any route refused the build.
    return Ok(REFUSED_EXIT_CODE);
}

/// What:
///  `smoke_step` parses the command line and runs either the named executable
///  or the executable inside a named archive.
///  `argv: &[String]` borrows the words after the program name;
///  the sibling owned vector would copy the process arguments.
/// Why:
///  Both ways in share one set of route checks and one exit-status contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function smokeStep(argv) {
///   const input = commandLine(argv);
///   if (input.kind === 'binary') return await smokeExecutable({ binaryPath: input.path, expectedVersion: input.expectedVersion });
///   await using unpacked = await extractReleaseArchive({ archivePath: input.path, parentFolder: scratchParent });
///   return await smokeExecutable({ binaryPath: unpacked.executablePath, expectedVersion: input.expectedVersion });
/// }
/// ```
fn smoke_step(argv: &[String]) -> Result<i32, ProgramFailure> {
    // `command_line` parses one way in or returns a typed misuse.
    let input: SmokeInput = match command_line(argv) {
        Ok(parsed) => parsed,
        Err(error) => {
            // `Refusal` reports the misuse before any folder or child exists.
            return Err(ProgramFailure::Refusal(error));
        }
    };
    // `expected_version` borrows the parsed optional release text.
    let expected_version: Option<&str> = input.expected_version.as_deref();
    // `match` chooses the direct binary or the archive extraction way in.
    match input.kind {
        SmokeInputKind::Binary => {
            // `smoke_executable` checks the build's own executable.
            return smoke_executable(Path::new(input.path.as_str()), expected_version);
        }
        SmokeInputKind::Archive => {
            // `scratch_parent` names where the archive extraction folder is made.
            let parent: PathBuf = scratch_parent();
            // `extract_release_archive` unpacks the archive and owns its cleanup.
            let extracted: Result<ExtractedArchive, ReleaseSmokeArchiveError> =
                extract_release_archive(Path::new(input.path.as_str()), parent.as_path());
            // `match` reports an archive refusal or checks the extracted executable.
            let unpacked: ExtractedArchive = match extracted {
                Ok(value) => value,
                Err(ReleaseSmokeArchiveError::Refused(error)) => {
                    // `Refusal` prints the archive sentence and exits one.
                    return Err(ProgramFailure::Refusal(error));
                }
                Err(ReleaseSmokeArchiveError::Host(error)) => {
                    // `Host` reports an extraction folder failure.
                    return Err(ProgramFailure::Host(error));
                }
            };
            // `unpacked` stays alive while the three routes run over its executable.
            return smoke_executable(unpacked.executable_path.as_path(), expected_version);
        }
    }
}

/// What:
///  `run_program` runs the release smoke command over the words after the program name and answers its exit status.
///  `argv: &[String]` borrows the words the binary entry collected;
///  the sibling owned `Vec` would move them for no gain.
/// Why:
///  The runnable CLI entry calls this one function and returns its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.exitCode = await smokeStep(process.argv.slice(2)); }
/// catch (error) {
///   if (!(error instanceof NativeReleaseSmokeError)) throw error;
///   console.error(error.message);
///   process.exitCode = error instanceof NativeReleaseSmokeUsageError ? 2 : 1;
/// }
/// ```
pub fn run_program(argv: &[String]) -> i32 {
    // `smoke_step` parses and runs the one way in.
    let outcome: Result<i32, ProgramFailure> = smoke_step(argv);
    // `match` either returns the run's status or prints the failure.
    return match outcome {
        Ok(status) => status,
        Err(failure) => report_failure(&failure),
    };
}
