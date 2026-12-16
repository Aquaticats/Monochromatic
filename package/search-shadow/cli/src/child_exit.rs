//! What:
//! The exit code a shell reports for a child process that ended:
//! the child's own code,
//! or `128 + signal` when a signal ended it.
//! Why:
//! Two features run the real tool as a child instead of replacing this process with it:
//! the version and help announcement (`announce.rs`) and the output cap (`output_cap.rs`).
//! Both must report exactly what a shell reports for the same process,
//! so the conversion lives here once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // child-exit.ts
//! export function shellExitCode(status: { code: number | null; signal: number | null }): number {
//!   if (status.code !== null) return status.code;
//!   if (status.signal !== null) return 128 + status.signal;
//!   return 1;
//! }
//! ```

/// Imports `ExitStatus`,
/// how a child process ended
/// (a code,
/// a signal,
/// or neither).
use std::process::ExitStatus;

/// Imports the Unix-only trait that adds `.signal()` to an exit status,
/// so a tool a signal ended gets the shell's `128 + signal` code.
use std::os::unix::process::ExitStatusExt;

/// What:
/// `pub fn shell_exit_code(status: ExitStatus) -> i32` turns how a process ended into the code a shell would report
/// for it.
/// Why:
/// The shadow must never invent a status:
/// a script that checks `$?` after a shadowed `rg` must see what it would see after the real one.
/// The code is `i32` because `std::process::exit` takes one
/// (the siblings a reader might expect are `u8`,
/// which cannot hold `256`,
/// and `u32`,
/// which `exit` does not take).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shellExitCode(status: ExitStatus): number {
///   if (status.code !== null) return status.code;
///   if (status.signal !== null) return 128 + status.signal;
///   return 1;
/// }
/// ```
pub fn shell_exit_code(status: ExitStatus) -> i32 {
    // What:     `if let Some(code) = status.code()` runs the block when the child ended by exiting itself.
    // Why:      That code is reported as it is, including a failure code a script branches on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.code !== null) return status.code;
    // ```
    if let Some(code) = status.code() {
        return code;
    }
    // What:     `status.signal()` names the signal that ended the child;
    // the shell convention adds it to 128.
    // Why:      An `rg` ended by `SIGTERM` (143) and one killed by `SIGKILL` (137) must read the same through the
    // shadow as they do when run alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status.signal !== null) return 128 + status.signal;
    // ```
    if let Some(signal) = status.signal() {
        return 128 + signal;
    }
    // What:     This tail is the third case `ExitStatus` allows: neither a code nor a signal, which the kernel does not
    // produce for a waited child.
    // Why:      A failure still needs a code, and 1 is the shell's general failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 1;
    // ```
    return 1;
}

/// The unit test of the conversion.
#[cfg(test)]
#[path = "child_exit_tests.rs"]
mod tests;
