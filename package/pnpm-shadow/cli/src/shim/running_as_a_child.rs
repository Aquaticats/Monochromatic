//! What:
//! The child-start half of the shadow:
//! warn about the workspace,
//! start the checked program as a child,
//! wait for it,
//! and map its exit status,
//! along with the shadow's own path and the display list of skipped entries.
//! Why:
//! A version or help request keeps the shadow alive until pnpm finishes,
//! because the notice follows pnpm's text,
//! so that start waits for its child instead of replacing this process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runProgram(program: string, args: string[], guard?: string): number  // throws StartRefusal when the start did not happen
//! export function warnAboutWorkspace(start: string, sink: Writable): void
//! ```

/// Imports the borrowed operating-system text type:
/// arguments may be invalid UTF-8 and pass byte for byte.
use std::ffi::OsStr;

/// Imports the owned operating-system text type.
use std::ffi::OsString;

/// Imports `Write`,
/// the trait that adds `write_all` to standard error.
use std::io::Write;

/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports a trait that adds `.signal()` to a process's exit status.
/// Why:
/// A child killed by a signal has no exit code,
/// and the shadow reports it the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports `result.signal` directly.
/// ```
use std::os::unix::process::ExitStatusExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Command` (build and start a program) and `ExitStatus` (how a finished program ended).
use std::process::{
    Command,
    ExitStatus,
};

/// Imports the fixed values.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
    SIGNAL_EXIT_CODE_OFFSET,
    STORE_DIRECTORY_VARIABLE,
};
/// Imports the loop guard variable.
use crate::guard::GUARD_VARIABLE;
/// Imports the shape a failed start carries.
use crate::refused_start::StartRefusal;
/// Imports the report renderer.
use crate::report::render_report;
/// Imports the workspace scan.
use crate::scan::{
    find_workspace_root,
    scan_workspace,
};
/// Imports the arrival and vetting rules a start goes through.
use crate::shadow_identity::{
    StartMode,
    Vetted,
    mark_start,
    vet,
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
/// `pub fn run_program(program: &Path, arguments: &[OsString], guard_value: Option<&str>, store_directory: Option<&Path>) -> Result<i32, StartRefusal>`
/// returns `Ok(code)` when the program ran to the end,
/// `Err(StartRefusal::RefusedByTheCheck(..))` when the check refused it,
/// and `Err(StartRefusal::RefusedByTheSystem(error))` when the system refused the start.
/// Why:
/// The caller reports a start failure with the right exit code and the sentences its own state needs:
/// the two shapes are a value on the way,
/// so a shadow's refusal is never read as a system answer,
/// and a system error keeps its kind for the sentence that is chosen by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runProgram(program: string, args: string[], guard?: string): number  // throws StartRefusal when the start did not happen
/// ```
pub fn run_program(
    program: &Path,
    arguments: &[OsString],
    guard_value: Option<&str>,
    store_directory: Option<&Path>,
) -> Result<i32, StartRefusal> {
    // `Command::new(program).args(arguments)` builds the command; the guard, when there is one, is added to its environment
    // only (this process's own environment is untouched). `.status()` starts it with the standard streams inherited from
    // this process and waits for it; `?` leaves the function with the `Err` when the start failed.
    // The program is checked while open and started through that file, under the name the caller used,
    // and the child carries the arrival marker (`shadow_identity.rs`).
    // What:     The check answers one of two things (the system could not open the program, or the program is or leads to a
    //           shadow), and both leave this function as the refusal shape a caller prints by.
    // Why:      The caller prints three parts for the check's own state, and a shadow's sentence is no system answer.
    let vetted: Vetted = match vet(program, OsStr::new(SHADOWED_NAME)) {
        // What:     `Ok(checked)` takes the program the check handed back.
        // Why:      Nothing was refused, so the start goes ahead.
        Ok(checked) => checked,
        // What:     `Err(refusal)` leaves this function with that refusal in the shape the caller prints by.
        // Why:      The check's answer names the state it found and what a person does about it.
        Err(refusal) => {
            return Err(StartRefusal::RefusedByTheCheck {
                refusal,
            });
        }
    };
    let mut command: Command = vetted.command();
    command.args(arguments);
    if let Some(value) = guard_value {
        command.env(GUARD_VARIABLE, value);
    }
    if let Some(directory) = store_directory {
        command.env(STORE_DIRECTORY_VARIABLE, directory.as_os_str());
    }
    mark_start(
        &mut command,
        StartMode::Spawn,
        SHADOWED_NAME,
        crate::own_identity(),
    );
    // What:     `command.status()` starts the child and waits for it, and the `match` turns a start the system refused
    //           into the other shape of `StartRefusal`.
    // Why:      A start that never happened has no code, and the system's error keeps its kind for the sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status: ExitStatus;
    // try { status = command.status(); } catch (error) { return Err({ kind: 'the system refused', error }); }
    // ```
    let status: ExitStatus = match command.status() {
        Ok(finished) => finished,
        Err(error) => {
            return Err(StartRefusal::RefusedByTheSystem {
                error,
            });
        }
    };
    return Ok(exit_code_of(status));
}

/// What:
/// `pub fn warn_about_workspace(start: &Path, sink: &mut dyn Write)` scans the workspace that contains `start` and
/// writes the report to `sink` when there is one.
/// Why:
/// The sink is a parameter so tests read the text;
/// the shadow passes standard error.
/// `&mut dyn Write` is a borrowed writer of any type (a TS `Writable`).
/// A write error is ignored on purpose:
/// a closed standard error must not stop pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function warnAboutWorkspace(start: string, sink: Writable): void
/// ```
pub fn warn_about_workspace(
    start: &Path,
    sink: &mut dyn Write,
) {
    // No `pnpm-workspace.yaml` above `start` means there is no workspace to check; pnpm runs without a word.
    let root: PathBuf = match find_workspace_root(start) {
        Some(found) => found,
        None => return,
    };
    let report = scan_workspace(&root);
    if let Some(text) = render_report(&root, &report) {
        // `let _ =` discards the write result on purpose.
        let _ = sink.write_all(text.as_bytes());
    }
}
