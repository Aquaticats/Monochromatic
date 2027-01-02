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

/// Import the open file type of a call's standard input.
/// What:
///     `File` owns one open file given to a child as its standard input.
///     Its sibling `Stdio` can also name a pipe or the null device.
/// Why:
///     A caller's own standard input reaches its command as one open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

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

/// Declare the stream pump that reads and waits for one started child.
#[path = "pumping_a_started_programs_streams.rs"]
mod pumping_a_started_programs_streams;
/// Declare the shared stream types and helpers.
#[path = "started_program_streams.rs"]
mod started_program_streams;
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
    // What: the standard input the child gets, a pipe for text to write or the null device.
    // Why:  only a call with text needs a pipe written from this process.
    let stdin: Stdio = if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    };
    return spawn_streaming_command_for(who, executable, leading, args, stdin);
}

/// Start one child for who asked with its standard input taken from an open file.
/// What:
///     `start_streaming_program_with_stdin_file_for` runs the child with the caller's
///     environment and working folder and gives it `stdin_file` as standard input.
///     Its sibling `start_streaming_program_for` writes text or gives no input.
/// Why:
///     A command forwarding the caller's input reads the open file as it comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startStreamingProgramWithStdinFileFor(who, executable, leading, args, stdinFile) { ... }
/// ```
pub(crate) fn start_streaming_program_with_stdin_file_for(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[String],
    stdin_file: File,
) -> std::io::Result<Child> {
    return spawn_streaming_command_for(
        who,
        executable,
        leading,
        args,
        Stdio::from(stdin_file),
    );
}

/// Spawn one configured streaming child with the chosen standard input.
/// What:
///     `spawn_streaming_command_for` builds the command with who asked's environment and
///     working folder,
/// wires both output pipes and spawns it.
/// Why:
///     Both start calls share one wiring and differ only in the child's standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnStreamingCommandFor(who, executable, leading, args, stdin) { const command = new Command(executable); ...; return command.spawn(); }
/// ```
fn spawn_streaming_command_for(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    args: &[String],
    stdin: Stdio,
) -> std::io::Result<Child> {
    let mut command = Command::new(executable);
    command.args(leading);
    command.args(args);
    configure_command_for(who, &mut command);
    command.stdin(stdin);
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn();
}
