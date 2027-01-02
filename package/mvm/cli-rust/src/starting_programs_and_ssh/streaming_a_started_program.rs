//! What:
//!     Starts one streaming child with its words and both output pipes.
//! Why:
//!     Beam's and Podman's exec and a host's line call start one child with who asked's environment and folder,
//!     while the shared stream types and pump stand in their own files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts and backend/hosts/ssh-stream-client.ts
//! ```

/// Import the process builder,
/// child and stream wiring.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder and output streams.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     A streamed child starts with the caller's environment and writes to the caller's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the command configuration helper.
/// What:
///     `configure_command_for` gives one command who asked's environment and working folder.
///     Its sibling is the process's own inherited environment.
/// Why:
///     Every streaming child runs with its caller's facts rather than this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // command.env = who.environment; command.cwd = who.workingFolder;
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::configure_command_for;

/// Declare the shared stream types and helpers.
#[path = "started_program_streams.rs"]
mod started_program_streams;
/// Declare the stream pump that reads and waits for one started child.
#[path = "pumping_a_started_programs_streams.rs"]
mod pumping_a_started_programs_streams;
/// Declare the reader threads that drain a started child's pipes.
#[path = "starting_the_readers_of_a_started_program.rs"]
mod starting_the_readers_of_a_started_program;
/// Export the stream pump's entry point.
pub(crate) use pumping_a_started_programs_streams::stream_started_program;
/// Export the shared stream choices and answer types.
pub(crate) use started_program_streams::{
    StartedProgram,
    StderrSink,
    StdoutSink,
    StreamedProgramAnswer,
};

/// Start one child for who asked with both output pipes and optional standard input.
/// What:
///     `start_streaming_program_for` runs the child with the caller's environment and working folder.
///     Its sibling is `run_program_for`,
///which waits for a finished child instead of streaming it.
/// Why:
///     Two commands in one server start their programs with their own environments and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startStreamingProgramFor(who, executable, leading, args, input) { ... }
/// ```
pub(crate) fn start_streaming_program_for(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[String],
    input: Option<&str>,
) -> std::io::Result<Child> {
    let mut command = Command::new(executable);
    command.args(leading);
    command.args(args);
    configure_command_for(who, &mut command);
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn();
}
