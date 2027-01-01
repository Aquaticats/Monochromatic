//! What:
//! Starting the real program as a child of this shadow and turning its finished status into an exit code.
//! Why:
//! `shim.rs` decides whether and how the shadow starts cargo;
//! this file holds the child start that waits for cargo and the status mapping callers share.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim-running-the-program.ts
//! export function exitCodeOf(status: ExitStatus): number
//! export function runProgram(program: string, args: string[], guardValue?: string): number
//! ```

/// What:
/// `use crate::constants::{EXEC_FAILED_EXIT_CODE, SHADOWED_NAME, SIGNAL_EXIT_CODE_OFFSET};` imports the fixed exit-status values and shadowed name.
/// Why:
/// `run_program` names the tool `SHADOWED_NAME` and `exit_code_of` uses the signal offset and the failed-start code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE, SHADOWED_NAME, SIGNAL_EXIT_CODE_OFFSET } from 'crate/constants';
/// ```
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
    SIGNAL_EXIT_CODE_OFFSET,
};
/// What:
/// `use crate::guard::GUARD_VARIABLE;` imports the environment variable that carries the loop guard.
/// Why:
/// `run_program` adds the guard to the child's environment when the caller passes a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUARD_VARIABLE } from 'crate/guard';
/// ```
use crate::guard::GUARD_VARIABLE;
/// What:
/// `use std::env;` imports the process-environment module,
/// whose working-directory read the child start lends to the build-folder rule.
/// Why:
/// `run_program` passes the current directory to `apply_keyed_build_dir`,
/// so the child cargo gets this workspace's keyed folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node exposes the working directory through process.cwd().
/// ```
use std::env;
/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type.
/// Why:
/// `run_program` passes the caller's arguments through to cargo byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS arguments are strings; Rust keeps the operating system's bytes.
/// ```
use std::ffi::OsString;
/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports the trait that adds `.signal()` to an exit status.
/// Why:
/// A child killed by a signal has no exit code,
/// and `exit_code_of` reports `128 + signal` the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports result.signal directly.
/// ```
use std::os::unix::process::ExitStatusExt;
/// What:
/// `use std::path::Path;` imports the borrowed path type (its sibling `PathBuf` owns one).
/// Why:
/// `run_program` receives the program path as a borrowed `Path` it does not store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS paths are strings.
/// ```
use std::path::Path;
/// What:
/// `use std::process::{Command, ExitStatus};` imports `Command` (build and start a program) and `ExitStatus` (how a finished program ended).
/// Why:
/// `run_program` builds a command for the vetted program and reads the finished child's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
};

/// What:
/// `pub fn exit_code_of(status: ExitStatus) -> i32` turns a finished child's status into the number the shadow exits with.
/// Why:
/// A normal exit passes its code through;
/// death by signal becomes `128 + signal`,
/// the shell convention.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function exitCodeOf(result: SpawnSyncReturns): number { return result.status ?? 128 + os.constants.signals[result.signal]; }
/// ```
pub fn exit_code_of(status: ExitStatus) -> i32 {
    // `status.code()` is `Some(code)` for a normal exit and `None` after a signal.
    if let Some(code) = status.code() {
        return code;
    }
    if let Some(signal) = status.signal() {
        return SIGNAL_EXIT_CODE_OFFSET + signal;
    }
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `pub(crate) fn prepared_command(vetted, arguments, guard_value, mode, fresh_start_name) -> Result<Command, String>`
/// builds the command that starts a vetted program,
/// with its arguments,
/// its loop guard when there is one,
/// the keyed build folder of the toolchain and workspace,
/// and the arrival marker.
/// Why:
/// The exec and spawn starts and their one retry all need that same command,
/// and a retry needs a fresh start name because the first one's folder may have gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparedCommand(vetted, args, guard, mode, freshStartName): Command { /* build the command */ }
/// ```
pub(crate) fn prepared_command(
    vetted: &mut crate::shadow_identity::Vetted,
    arguments: &[OsString],
    guard_value: Option<&str>,
    mode: crate::shadow_identity::StartMode,
    fresh_start_name: bool,
) -> Result<Command, String> {
    // What:     `if fresh_start_name` asks `vetted.command_again()` for a newly made start folder and link,
    //           and `vetted.command()` for the path made at the check otherwise.
    // Why:      The first start uses the path the check made,
    //           and the retry needs a new one when the first path's folder has gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = freshStartName ? vetted.commandAgain() : vetted.command();
    // ```
    let mut command: Command = if fresh_start_name {
        vetted.command_again()
    } else {
        vetted.command()
    };
    command.args(arguments);
    if let Some(value) = guard_value {
        command.env(GUARD_VARIABLE, value);
    }
    // What:     `apply_keyed_build_dir` sets the child's keyed build folder in the command's environment,
    //           and `?` passes its message to the caller when it refuses.
    // Why:      Both the child start and the exec start use the same build folder rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyKeyedBuildDir(command, arguments, process.cwd(), vetted.spelled());
    // ```
    crate::lean_keyed_folder::apply_keyed_build_dir(
        &mut command,
        arguments,
        &env::current_dir().unwrap_or_default(),
        vetted.spelled(),
    )?;
    crate::shadow_identity::mark_start(&mut command, mode, SHADOWED_NAME);
    return Ok(command);
}

/// What:
/// `pub fn run_program(program: &Path, arguments: &[OsString]) -> std::io::Result<i32>` returns `Ok(code)` when the
/// program ran to the end and `Err(error)` when it could not be started.
/// Why:
/// The caller reports a start failure with the right exit code,
/// and the two shapes a start fails in have to survive that answer:
/// a check's refusal rides inside the `std::io::Error` as its own type
/// (`crate::shadow_identity::VetRefusal`),
/// so the caller prints the check's words and its repair for that state,
/// while the kernel's own answer keeps its family for the sentence chosen by it.
/// A sentence turned into an `std::io::Error` as text was printed as the kernel's refusal,
/// and named the program twice
/// (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md`,
/// L-1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runProgram(program: string, args: string[]): number  // throws when the spawn fails
/// ```
pub fn run_program(
    program: &Path,
    arguments: &[OsString],
    guard_value: Option<&str>,
) -> std::io::Result<i32> {
    // What: `Command::new(program).args(arguments)` builds the command; the guard, when there is one, is added to its
    //       environment only (this process's own environment is untouched). `.status()` starts it with the standard
    //       streams inherited from this process and waits for it; `?` leaves the function with the `Err` when the start
    //       failed.
    // Why: The check's refusal is wrapped with `Error::other`, which keeps the value itself inside the error, so the
    //      caller can ask the error what it carries rather than read its text back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vetted = vet(program, SHADOWED_NAME);  // throws VetRefusal
    // ```
    let mut vetted: crate::shadow_identity::Vetted =
        crate::shadow_identity::vet(program, std::ffi::OsStr::new(SHADOWED_NAME))
            .map_err(std::io::Error::other)?;
    let mut command: Command = match prepared_command(
        &mut vetted,
        arguments,
        guard_value,
        crate::shadow_identity::StartMode::Spawn,
        false,
    ) {
        Ok(prepared) => prepared,
        Err(message) => {
            eprintln!("{message}");
            return Ok(crate::constants::INSTALL_FAILED_EXIT_CODE);
        }
    };
    // What:     `command.status()` starts the child and waits for it;
    //           when it fails with `NotFound` and the program, its loader and the working folder all stand,
    //           one new command with a fresh start name is started once more.
    // Why:      A start folder removed while the build folder was prepared answers `NotFound` although all stand,
    //           and a new start name lets that start happen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = command.status();
    // if (result is ENOENT && everythingTheStartNeedsIsThere(program)) { say(itTriesOnceMore); result = preparedCommand(vetted, ..., true).status(); }
    // ```
    let status: ExitStatus = match command.status() {
        Ok(finished) => finished,
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && crate::refused_start::everything_the_start_needs_is_there(program) =>
        {
            eprintln!(
                "{}",
                crate::refused_start::the_line_that_says_the_start_is_tried_once_more(program)
            );
            let mut again: Command = match prepared_command(
                &mut vetted,
                arguments,
                guard_value,
                crate::shadow_identity::StartMode::Spawn,
                true,
            ) {
                Ok(prepared) => prepared,
                Err(message) => {
                    eprintln!("{message}");
                    return Ok(crate::constants::INSTALL_FAILED_EXIT_CODE);
                }
            };
            again.status()?
        }
        Err(error) => return Err(error),
    };
    return Ok(exit_code_of(status));
}
