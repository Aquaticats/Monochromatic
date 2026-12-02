//! What:
//! The start of the program the PATH lookup chose,
//! and the wait for it:
//! the check made on the open program,
//! the retry of a start the system refused,
//! and the exit code a finished child gives the shadow.
//! Why:
//! A start is what the shadow does around the real tool,
//! and the wait is what lets the prune run after it,
//! so the two stand apart from the lookup and the prune,
//! which a reader asks about separately from why a start was refused.
//! A caller imports from `shim` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function exitCodeOf(result: SpawnSyncReturns<Buffer>): number;
//! export function runProgram(program: string, args: Buffer[]): number;
//! export function startAndWait(program: string, args: Buffer[], childDepth: number): ProgramRun;
//! ```

/// Imports `EXEC_FAILED_EXIT_CODE`,
/// `SHADOWED_NAME`
/// and `SIGNAL_EXIT_CODE_OFFSET` from `crate::constants`.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    SHADOWED_NAME,
    SIGNAL_EXIT_CODE_OFFSET,
};
/// Imports the variable the nesting depth rides in,
/// which a start hands its child one deeper than itself.
use crate::nesting::NESTING_ENV;
/// Imports the arrival marker rules and the check made on the open program just before its start.
use crate::shadow_identity::{
    StartMode,
    VetRefusal,
    Vetted,
    mark_start,
    vet,
};
/// Imports the reason a start does not happen that the retry repeats,
/// which a start that never happened reports as its own error.
use crate::start_failure::StartRefusal;
/// Imports the retrying start,
/// the two causes it tells apart,
/// and the line it reports a start that a later try started.
use crate::start_retry::{
    RefusalCause,
    RetryReport,
    StartAttempt,
    retry_line,
    retry_refused_start,
};
/// Imports the owned operating-system text type:
/// arguments may be invalid UTF-8,
/// and the shim passes them byte for byte;
/// its borrowed sibling is `OsStr` and its text-only cousin is `String`.
use std::ffi::OsString;
/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports a trait that adds `.signal()` to a process's exit
///           status.
/// Why:
/// A child killed by a signal has no exit code,
/// and the shim reports it the way a shell does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports `result.signal` directly.
/// ```
use std::os::unix::process::ExitStatusExt;
/// Imports the borrowed path type.
use std::path::Path;
/// Imports `Child` (a started program that can be waited for),
/// `Command` (build and start a program) and `ExitStatus` (how a finished program ended).
use std::process::{
    Child,
    Command,
    ExitStatus,
};

/// What:
/// `pub fn exit_code_of(status: ExitStatus) -> i32` declares a public function turning a finished child's
///           status into the number the shim exits with.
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
    // `status.code()` returns `Some(code)` for a normal exit and `None` after a signal; `if let Some(code)` unwraps it.
    if let Some(code) = status.code() {
        return code;
    }
    if let Some(signal) = status.signal() {
        return SIGNAL_EXIT_CODE_OFFSET + signal;
    }
    return EXEC_FAILED_EXIT_CODE;
}

/// What:
/// `pub fn run_program(program: &Path, arguments: &[OsString]) -> std::io::Result<i32>` declares a public
///           function returning a `Result`:
/// `Ok(code)` when the program ran to the end,
/// `Err(error)` when it could not
///           be started.
/// Why:
/// The caller prunes only when the program really ran,
/// and reports a start failure with the right exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runProgram(program: string, args: string[]): number  // throws when the spawn fails
/// ```
pub fn run_program(
    program: &Path,
    arguments: &[OsString],
) -> std::io::Result<i32> {
    return match start_and_wait(program, arguments, 0) {
        ProgramRun::Finished {
            code,
            ..
        } => Ok(code),
        ProgramRun::NotStarted {
            refusal,
            ..
        } => Err(refusal.into_error()),
        ProgramRun::WaitFailed {
            error,
        } => Err(error),
    };
}

/// What:
/// How a start-and-wait ended:
/// the program ran to the end (with its exit code,
/// and how often the system refused the start first),
/// it could not be started (with why,
/// and the retries made),
/// or it started but waiting for it failed.
/// Why:
/// The three need different messages,
/// and only the second means nothing of the command ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramRun = { kind: 'finished'; code: number; retry: RetryReport } | { kind: 'not-started'; refusal: StartRefusal; retry: RetryReport } | { kind: 'wait-failed'; error: Error };
/// ```
#[derive(Debug)]
pub enum ProgramRun {
    /// The program ran and ended.
    Finished {
        /// Its exit code (`128 + signal` after a signal).
        code: i32,
        /// What the retrying of the start did.
        retry: RetryReport,
    },
    /// The program could not be started.
    NotStarted {
        /// Why.
        refusal: StartRefusal,
        /// What the retrying of the start did before giving up.
        retry: RetryReport,
    },
    /// The program started but waiting for it failed.
    WaitFailed {
        /// Why.
        error: std::io::Error,
    },
}

/// One spawn of the vetted program with its arguments and nesting depth,
/// which the start retry repeats while the system refuses to create a process.
struct VettedSpawn<'start> {
    /// The program that was checked while open.
    vetted: &'start Vetted,
    /// The arguments the program is started with.
    arguments: &'start [OsString],
    /// How many shadows deep the child starts.
    child_depth: u32,
}

/// Lets the start retry try the spawn again after a refusal.
impl StartAttempt<Child> for VettedSpawn<'_> {
    /// Spawns the vetted program once.
    fn attempt(&mut self) -> std::io::Result<Child> {
        let mut command: Command = self.vetted.command();
        command
            .args(self.arguments)
            .env(NESTING_ENV, self.child_depth.to_string());
        mark_start(&mut command, StartMode::Spawn, SHADOWED_NAME);
        return command.spawn();
    }
}

/// What:
/// Starts `program` with the standard streams inherited and `NESTING_ENV` set to `child_depth`,
/// starting again with growing pauses (within a bound) when the system refuses for lack of processes,
/// then waits for it.
/// Why:
/// A host at its process limit usually recovers within moments;
/// the child needs its depth so a chain of shadows can be stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function startAndWait(program: string, args: Buffer[], childDepth: number): ProgramRun
/// ```
pub fn start_and_wait(
    program: &Path,
    arguments: &[OsString],
    child_depth: u32,
) -> ProgramRun {
    // The program is checked while open and started through that file, under the name the caller used,
    // and the child carries the arrival marker (`shadow_identity.rs`).
    let vetted: Vetted = match vet(program, std::ffi::OsStr::new(SHADOWED_NAME)) {
        Ok(checked) => checked,
        // What:     The system's own error is handed on with its kind, so the message is chosen by what happened.
        // Why:      A program that is no longer there has to reach the missing-program arm: wrapped in a
        //           text it reached the catch-all, which told the reader to run the missing program by hand.
        Err(VetRefusal::NotOpened {
            error,
        }) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::System {
                    error,
                },
                retry: RetryReport::default(),
            };
        }
        // What:     A shadow (or a launcher that leads to one) found at the moment of the start.
        // Why:      Starting it would start a shadow, so the start is reported as refused, and the
        //           refusal keeps its own reason: the message for it is not the one for a program fault.
        Err(VetRefusal::LeadsToShadow {
            sentence,
        }) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::Shadow {
                    sentence,
                },
                retry: RetryReport::default(),
            };
        }
    };
    let mut attempt: VettedSpawn<'_> = VettedSpawn {
        vetted: &vetted,
        arguments,
        child_depth,
    };
    let (started, retry) = retry_refused_start(&mut attempt);
    let mut child = match started {
        Ok(child) => child,
        Err(error) => {
            return ProgramRun::NotStarted {
                refusal: StartRefusal::System {
                    error,
                },
                retry,
            };
        }
    };
    if let Some(line) = retry_line(program, RefusalCause::NoProcess, &retry.process_limit) {
        // What: the crate's notice writer says the line about the retries and drops a write the stream refuses.
        // Why: the child is then waited for and its exit code is the shadow's,
        //  so this line is a notice on the way and must not end the run before mpm's own status is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // say(retryLine(program, RefusalCause.NoProcess, retry.processLimit)!);
        // ```
        crate::notices::say(&line);
    }
    if let Some(line) = retry_line(program, RefusalCause::FileBusy, &retry.file_busy) {
        // What: the same writer says that a start refused for a busy file started on a later try.
        // Why: the wait is longer than usual and a person is owed the reason, which is not the process limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // say(retryLine(program, RefusalCause.FileBusy, retry.fileBusy)!);
        // ```
        crate::notices::say(&line);
    }
    return match child.wait() {
        Ok(status) => ProgramRun::Finished {
            code: exit_code_of(status),
            retry,
        },
        Err(error) => ProgramRun::WaitFailed {
            error,
        },
    };
}
