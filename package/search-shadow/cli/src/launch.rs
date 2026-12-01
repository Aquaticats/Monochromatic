//! What:
//! The one place that replaces the running process with the real tool.
//! Why:
//! Replacing (instead of starting a child and waiting) keeps the real tool's exit code,
//! signals and terminal behavior exactly as they are
//! and leaves no extra process behind,
//! so the shadow adds almost no latency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // launch.ts
//! export function replaceProcess(program: string, args: string[]): Error { ... }
//! // Node cannot replace its own process; the closest thing is spawnSync with stdio: 'inherit' and process.exit(code).
//! ```

/// What:
/// `use std::ffi::OsString;` imports the owned text type the operating system uses for arguments and file names.
/// The siblings are `String` (always valid UTF-8) and `Vec<u8>` (raw bytes).
/// Why:
/// Search patterns and file names may be invalid UTF-8.
/// `OsString` carries them byte for byte,
/// where `String` would reject or alter them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS strings are UTF-16; Node cannot carry arbitrary bytes in argv, so the problem never shows up.
/// ```
use std::ffi::OsString;

/// What:
/// `use std::io;` imports the standard input/output module for its error type `io::Error`.
/// Why:
/// A failed launch is reported as an `io::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Errors are plain Error objects in TS.
/// ```
use std::io;

/// What:
/// `use std::os::unix::process::CommandExt;` imports a trait (a named bundle of methods that types can opt
/// into) that adds Unix-only methods (here `.exec()`) to `Command`.
/// Why:
/// Without this import `.exec()` does not exist on `Command`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node has no exec().
/// ```
use std::os::unix::process::CommandExt;

/// Imports `Path` (a borrowed read-only file path).
use std::path::Path;

/// Imports the borrowed operating-system text type,
/// which carries the tool's name (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;

/// Imports `Command`,
/// the builder for starting another program.
use std::process::Command;

/// Imports the error a refusal becomes for the caller that prints it.
use crate::refused_start::into_error;
/// Imports the check of the chosen program and the arrival marker of its start.
use crate::shadow_identity::{
    StartMode,
    Vetted,
    mark_start,
    vet,
};

/// What:
/// `pub fn replace_process(program: &Path, arguments: &[OsString], tool: &str) -> io::Error` declares a public
/// function.
/// It returns an `io::Error` and never returns at all when everything works.
/// `tool` is the name this shadow was started under,
/// which the arrival marker of the start names so the program reached can tell this tool from another.
/// Why:
/// On success the operating system swaps this process's code for the real tool,
/// so there is no later line to run.
/// If we ever get a return value,
/// either the start check refused the program
/// (a shadow,
/// or a file the system would not open)
/// or the swap failed,
/// and the error says which:
/// a program that is gone keeps the system's `NotFound`,
/// and a shadow's sentence travels as an error of the kind `Other`.
/// Gotcha:
/// A function whose success path never returns has no TypeScript analogue.
/// Read the return value as "this is only what went wrong".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceProcess(program: string, args: string[]): Error {
///   // Not possible in Node; the nearest idea is: spawn the program, then exit with its code.
/// }
/// ```
pub fn replace_process(
    program: &Path,
    arguments: &[OsString],
    tool: &str,
) -> io::Error {
    // What:     `vet(program, tool)` opens the chosen program and refuses it when it is a shadow or leads to one;
    // `vetted.command()` then builds the command that starts the very file that was checked,
    // under the name the caller used.
    // Why:      A path can be made to name a shadow between the lookup and the start (`shadow_identity.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = vet(program, tool).command();
    // ```
    let vetted: Vetted = match vet(program, OsStr::new(tool)) {
        Ok(checked) => checked,
        // What:     `Err(refusal)` is the start check's refusal, handed on as the error this function returns.
        // Why:      The caller prints one line for both shapes, and a program that is gone keeps the system's `NotFound`.
        Err(refusal) => return into_error(refusal),
    };
    let mut command: Command = vetted.command();

    // `command.args(arguments)` appends every argument; `arguments` is already a borrowed list.
    command.args(arguments);

    // The arrival marker: a shadow that this start reaches finds that a shadow started it, and under which name, so a
    // script that runs another tool of the family passes while this name reached once more stops.
    mark_start(&mut command, StartMode::Exec, tool);

    // What:     `command.exec()` asks the operating system to replace this process with the program. It returns an
    // `io::Error` only when that failed.
    // Why:      This is the launch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = replaceCurrentProcess(command);
    // ```
    let error: io::Error = command.exec();
    return error;
}
