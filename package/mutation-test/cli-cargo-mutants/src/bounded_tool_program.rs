//! What:
//!  The Rust equivalent of `run-program.ts`:
//!  run a program without a shell,
//!  optionally inherit the caller's streams,
//!  optionally bound the wait and report status plus captured standard error.
//! Why:
//!  Launchers and claim syncing ask a tool how it ended,
//!  and a hung tool is stopped at a deadline with the exact tooling diagnostic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runProgram } from './run-program.ts';
//! ```

/// Import the bounded failure records.
use crate::bounded_tool_error::BoundedToolError;
/// Import the reusable command options and supervisors.
use crate::bounded_tool_command::{
    run_bounded_command,
    run_bounded_command_awaiting,
};
/// Import the option choices that decide streams and output capture.
use crate::bounded_tool_command_options::{
    BoundedToolOptions,
    OutputTarget,
    StandardInput,
};
/// Import the shared result record.
use crate::bounded_tool_output::BoundedToolOutput;
/// Import owned program and argument text.
use std::ffi::OsString;
/// Import durations for optional deadlines.
use std::time::Duration;

/// What:
///  Exit status reported when a signal ended the program.
/// Why:
///  The TypeScript runner exports this constant and reports it when no exit code exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const signalExitStatus = 1;
/// ```
pub const SIGNAL_EXIT_STATUS: i32 = crate::bounded_tool_output::SIGNAL_EXIT_STATUS;

/// What:
///  What one finished `runProgram` call left behind.
///  `stderr` is owned text because the result outlives the response bytes.
/// Why:
///  Callers compare status and exact standard-error text,
///  and an inherited call always reports empty captured standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramResult = { status: number; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramResult {
    /// Exit status,
    /// or `SIGNAL_EXIT_STATUS` when a signal ended the program.
    pub status: i32,
    /// Captured standard error text,
    /// empty when streams were inherited.
    pub stderr: String,
}

/// What:
///  One call to `runProgram`:
///  executable,
///  argument list,
///  whether to inherit the caller's streams and optional stall deadline.
/// Why:
///  The request keeps the call typed while arguments stay one item each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramRequest = { program: string; args: string[]; inheritStdio: boolean; deadlineMs?: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramRequest {
    /// Executable name or path.
    pub program: OsString,
    /// Arguments passed one by one without a shell.
    pub arguments: Vec<OsString>,
    /// True to pass the caller's standard streams through.
    pub inherit_stdio: bool,
    /// Optional deadline for the wait.
    pub deadline: Option<Duration>,
}

/// What:
///  Constructs a default request with no arguments or deadline.
/// Why:
///  Replay rows and callers fill only the fields their case names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new ProgramRequest(program);
/// ```
impl ProgramRequest {
    /// What:
    ///  Creates a request for `program` with captured streams by default.
    /// Why:
    ///  Most callers capture standard error and need no inherited streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { program, args: [], inheritStdio: false };
    /// ```
    pub fn new(program: impl Into<OsString>) -> Self {
        return Self {
            program: program.into(),
            arguments: Vec::new(),
            inherit_stdio: false,
            deadline: None,
        };
    }

    /// What:
    ///  Builds the supervisor options this request asks for.
    /// Why:
    ///  Inherited streams are passed through,
    ///  while the captured form discards standard output and captures standard error only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inheritStdio ? { stdio: 'inherit' } : { stdio: ['ignore', 'ignore', 'pipe'] };
    /// ```
    fn options(&self) -> BoundedToolOptions {
        if self.inherit_stdio {
            return BoundedToolOptions {
                deadline: self.deadline,
                standard_input: StandardInput::Inherit,
                standard_output: OutputTarget::Inherit,
                standard_error: OutputTarget::Inherit,
                ..BoundedToolOptions::default()
            };
        }
        return BoundedToolOptions {
            deadline: self.deadline,
            standard_input: StandardInput::Null,
            standard_output: OutputTarget::Discard,
            standard_error: OutputTarget::Capture,
            ..BoundedToolOptions::default()
        };
    }
}

/// What:
///  Runs one request and returns its status and captured standard error,
///  awaiting on the current tokio runtime.
/// Why:
///  A task caller keeps its worker free while the tool runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProgram(request);
/// ```
pub async fn run_program_awaiting(
    request: &ProgramRequest
) -> Result<ProgramResult, BoundedToolError> {
    let mut command: std::process::Command = command_of(request);
    let output: BoundedToolOutput =
        run_bounded_command_awaiting(&mut command, request.options()).await?;
    return Ok(program_result(output));
}

/// What:
///  Runs one request synchronously through the same supervisor.
/// Why:
///  Existing synchronous callers and controls use the same behavior without writing a runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runProgramSync(request);
/// ```
pub fn run_program(
    request: &ProgramRequest
) -> Result<ProgramResult, BoundedToolError> {
    let mut command: std::process::Command = command_of(request);
    let output: BoundedToolOutput = run_bounded_command(&mut command, request.options())?;
    return Ok(program_result(output));
}

/// What:
///  Builds the standard-library command for one program request.
/// Why:
///  The request stores each argument separately and starts no shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Command(program).args(args);
/// ```
fn command_of(request: &ProgramRequest) -> std::process::Command {
    let mut command: std::process::Command = std::process::Command::new(&request.program);
    command.args(&request.arguments);
    return command;
}

/// What:
///  Maps one supervisor result to the program result shape.
/// Why:
///  `runProgram` exposes only status and standard-error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: output.status, stderr: output.stderr.toString('utf8') };
/// ```
fn program_result(output: BoundedToolOutput) -> ProgramResult {
    let status: i32 = output.status;
    let stderr: String = output.standard_error_text();
    return ProgramResult {
        status,
        stderr,
    };
}
