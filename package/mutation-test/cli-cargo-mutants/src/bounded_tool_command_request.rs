//! What:
//!  A reusable typed description of one tool call:
//!  program,
//!  arguments,
//!  working directory,
//!  optional complete environment,
//!  standard-input bytes and deadline.
//! Why:
//!  A Git caller describes a tool without assembling `Command` by hand,
//!  while `to_command` still produces the standard-library command type.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Request = { program: string; args: string[]; cwd?: string; input?: Buffer; environment?: Record<string,string>; deadlineMs?: number };
//! ```

/// Import bounded failures.
use crate::bounded_tool_error::BoundedToolError;
/// Import the shared options record.
use crate::bounded_tool_command_options::{
    BoundedToolOptions,
    StandardInput,
};
/// Import the supervised runners.
use crate::bounded_tool_command::{
    run_bounded_command,
    run_bounded_command_awaiting,
};
/// Import the shared result record.
use crate::bounded_tool_output::BoundedToolOutput;
/// Import ordered environment entries.
use std::collections::BTreeMap;
/// Import owned program,
/// argument and path text.
use std::ffi::OsString;
/// Import the owned working-directory path type.
use std::path::PathBuf;
/// Import durations for the deadline.
use std::time::Duration;

/// What:
///  A reusable typed description of one tool call.
///  `Vec<OsString>` holds arguments one by one and `Vec<u8>` holds exact input bytes.
/// Why:
///  The Git crate and tests hand one typed call to both the awaitable and blocking runners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { program: string; args: string[]; cwd?: string; input?: Buffer; environment?: Record<string,string>; deadlineMs?: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedToolRequest {
    /// Executable name or path.
    pub program: OsString,
    /// Arguments passed one by one.
    pub arguments: Vec<OsString>,
    /// Working directory,
    /// absent to inherit the caller's.
    pub working_directory: Option<PathBuf>,
    /// Complete replacement environment,
    /// absent to inherit the caller's.
    pub environment: Option<BTreeMap<OsString, OsString>>,
    /// Standard-input bytes,
    /// absent for `/dev/null`.
    pub standard_input: Option<Vec<u8>>,
    /// Deadline for the call,
    /// absent to wait until exit.
    pub deadline: Option<Duration>,
}

/// What:
///  Construction,
///  command building and execution for one typed request.
/// Why:
///  The same request serves synchronous Git queries and tokio tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// request.toCommand(); await run(request); runSync(request);
/// ```
impl BoundedToolRequest {
    /// What:
    ///  Creates a request for `program` with no arguments or optional fields.
    /// Why:
    ///  Callers add only the pieces their tool needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new BoundedToolRequest(program);
    /// ```
    pub fn new(program: impl Into<OsString>) -> Self {
        return Self {
            program: program.into(),
            arguments: Vec::new(),
            working_directory: None,
            environment: None,
            standard_input: None,
            deadline: None,
        };
    }

    /// What:
    ///  Builds the standard-library command this request describes.
    /// Why:
    ///  Callers that need extra command configuration keep the same typed fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const command = new Command(program); command.args(args); command.cwd(cwd);
    /// ```
    pub fn to_command(&self) -> std::process::Command {
        let mut command: std::process::Command = std::process::Command::new(&self.program);
        command.args(&self.arguments);
        if let Some(directory) = self.working_directory.as_ref() {
            command.current_dir(directory);
        }
        if let Some(environment) = self.environment.as_ref() {
            command.env_clear();
            command.envs(environment);
        }
        return command;
    }

    /// What:
    ///  Options matching this request's standard input and deadline.
    /// Why:
    ///  The async and blocking paths configure the same streams.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { deadline: request.deadline, stdin: request.input ?? 'null', stdout: 'capture', stderr: 'capture' };
    /// ```
    fn options(&self) -> BoundedToolOptions {
        let input: StandardInput = match self.standard_input.as_ref() {
            Some(bytes) => StandardInput::Bytes(bytes.clone()),
            None => StandardInput::Null,
        };
        return BoundedToolOptions {
            deadline: self.deadline,
            standard_input: input,
            ..BoundedToolOptions::default()
        };
    }

    /// What:
    ///  Runs the request on the current tokio runtime.
    /// Why:
    ///  A Git task awaiting a tool keeps the worker free.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runBoundedTool(request);
    /// ```
    pub async fn run_awaiting(&self) -> Result<BoundedToolOutput, BoundedToolError> {
        let mut command: std::process::Command = self.to_command();
        return run_bounded_command_awaiting(&mut command, self.options()).await;
    }

    /// What:
    ///  Runs the request without requiring the caller to await.
    /// Why:
    ///  Sync callers and controls keep one entry point around the same supervisor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runBoundedToolSync(request);
    /// ```
    pub fn run(&self) -> Result<BoundedToolOutput, BoundedToolError> {
        let mut command: std::process::Command = self.to_command();
        return run_bounded_command(&mut command, self.options());
    }
}
