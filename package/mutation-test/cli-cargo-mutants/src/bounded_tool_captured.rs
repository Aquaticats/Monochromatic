//! What:
//!  The Rust equivalent of `run-captured.ts`:
//!  run a program without a shell,
//!  wait for it,
//!  and report how it ended with both captured streams.
//! Why:
//!  Podman calls and scope listings need status,
//!  signal and exact output text without judging success,
//!  and a complete replacement environment when a caller supplies one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runCaptured } from './run-captured.ts';
//! ```

/// Import the bounded failure records.
use crate::bounded_tool_error::BoundedToolError;
/// Import the shared command options and supervisors.
use crate::bounded_tool_command::{
    run_bounded_command,
    run_bounded_command_awaiting,
};
/// Import the call options,
/// standard-input source and output destination choices.
use crate::bounded_tool_command_options::{
    BoundedToolOptions,
    OutputTarget,
    StandardInput,
};
/// Import the shared result record.
use crate::bounded_tool_output::BoundedToolOutput;
/// Import ordered environment maps.
use std::collections::BTreeMap;
/// Import owned program,
/// argument and environment text.
use std::ffi::OsString;

/// What:
///  What one finished `runCaptured` call left behind.
///  `signal` is empty text when the call exited with a status,
///  matching the TypeScript result shape.
/// Why:
///  Callers print the signal and both streams,
///  and fixtures compare these four fields byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedResult = { status: number; signal: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedResult {
    /// Exit status,
    /// or one when a signal ended the call.
    pub status: i32,
    /// Node-style signal name,
    /// or empty text when none ended the call.
    pub signal: String,
    /// Captured standard output text,
    /// empty when capture is off.
    pub stdout: String,
    /// Captured standard error text,
    /// empty when capture is off.
    pub stderr: String,
}

/// What:
///  One call to `runCaptured`:
///  executable,
///  arguments,
///  whether to capture and the optional complete environment.
/// Why:
///  A caller states one typed call and gets status,
///  signal and both streams without success checking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedRequest = { program: string; args: string[]; capture: boolean; environment?: Record<string,string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedRequest {
    /// Executable name or path.
    pub program: OsString,
    /// Arguments passed one by one without a shell.
    pub arguments: Vec<OsString>,
    /// True to collect standard output and error;
    /// false to pass streams through.
    pub capture: bool,
    /// Complete replacement environment,
    /// absent to inherit the caller's.
    pub environment: Option<BTreeMap<OsString, OsString>>,
}

/// What:
///  Construction and option mapping for a captured call.
/// Why:
///  The captured and passthrough forms use the same supervisor with different stream targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// capture ? { stdio: ['ignore','pipe','pipe'] } : { stdio: 'inherit' };
/// ```
impl CapturedRequest {
    /// What:
    ///  Creates a capturing request for `program` with no arguments.
    /// Why:
    ///  Most callers capture output and replace nothing in the environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { program, args: [], capture: true };
    /// ```
    pub fn new(program: impl Into<OsString>) -> Self {
        return Self {
            program: program.into(),
            arguments: Vec::new(),
            capture: true,
            environment: None,
        };
    }

    /// What:
    ///  Builds the supervisor options this request asks for.
    /// Why:
    ///  Capture mode discards input and collects both streams;
    ///  passthrough mode inherits all three.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capture ? { stdin: 'ignore', stdout: 'pipe', stderr: 'pipe' } : { stdio: 'inherit' };
    /// ```
    fn options(&self) -> BoundedToolOptions {
        if self.capture {
            return BoundedToolOptions {
                standard_input: StandardInput::Null,
                standard_output: OutputTarget::Capture,
                standard_error: OutputTarget::Capture,
                ..BoundedToolOptions::default()
            };
        }
        return BoundedToolOptions {
            standard_input: StandardInput::Inherit,
            standard_output: OutputTarget::Inherit,
            standard_error: OutputTarget::Inherit,
            ..BoundedToolOptions::default()
        };
    }

    /// What:
    ///  Builds the command with the complete environment when one is given.
    /// Why:
    ///  A supplied environment replaces the caller's own rather than extending it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const command = new Command(program).args(args); if (environment) command.env = environment;
    /// ```
    fn command(&self) -> std::process::Command {
        let mut command: std::process::Command = std::process::Command::new(&self.program);
        command.args(&self.arguments);
        if let Some(environment) = self.environment.as_ref() {
            command.env_clear();
            command.envs(environment);
        }
        return command;
    }
}

/// What:
///  Runs one captured request and awaits it on the current tokio runtime.
/// Why:
///  A task caller keeps its worker free while the tool runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCaptured(request);
/// ```
pub async fn run_captured_awaiting(
    request: &CapturedRequest
) -> Result<CapturedResult, BoundedToolError> {
    let mut command: std::process::Command = request.command();
    let output: BoundedToolOutput =
        run_bounded_command_awaiting(&mut command, request.options()).await?;
    return Ok(captured_result(output));
}

/// What:
///  Runs one captured request synchronously through the same supervisor.
/// Why:
///  Synchronous callers keep identical status,
///  signal and captured text without writing a runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCapturedSync(request);
/// ```
pub fn run_captured(
    request: &CapturedRequest
) -> Result<CapturedResult, BoundedToolError> {
    let mut command: std::process::Command = request.command();
    let output: BoundedToolOutput = run_bounded_command(&mut command, request.options())?;
    return Ok(captured_result(output));
}

/// What:
///  Maps one supervisor result to the captured result shape.
/// Why:
///  `runCaptured` exposes status,
///  signal name and both text streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: output.status, signal: output.signal ?? '', stdout: text(out), stderr: text(err) };
/// ```
fn captured_result(output: BoundedToolOutput) -> CapturedResult {
    let status: i32 = output.status;
    let signal: String = String::from(output.signal_text());
    let stdout: String = output.standard_output_text();
    let stderr: String = output.standard_error_text();
    return CapturedResult {
        status,
        signal,
        stdout,
        stderr,
    };
}
