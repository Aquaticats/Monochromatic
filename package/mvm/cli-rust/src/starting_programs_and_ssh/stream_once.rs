//! What:
//!     Runs one ssh call whose standard output lines are forwarded as they arrive.
//! Why:
//!     The host line caller reads each progress line of one Windows command while it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-stream-client.ts
//! ```

/// Import the shared unique name helper.
use super::client::unique_token;
/// Import the configured SSH settings.
use super::settings::SshSettings;
/// Import the filesystem call that reads and removes the message file.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each streaming ssh call starts with the environment and folder of who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared pump for one started child's streams.
/// What:
///     `start_streaming_program_for` starts a child with who asked's environment and folder.
///     Its sibling `start_streaming_program` keeps the process value for providers not moved yet.
/// Why:
///     A streaming ssh call must not inherit the server's environment or folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const child = spawn(program, args, { env, cwd });
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_streamed_output::{
    StartedProgram,
    StderrSink,
    StdoutSink,
    start_streaming_program_for,
    stream_started_program,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     One streaming ssh call starts with its caller's environment and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Milliseconds without output after ssh exited that end the wait for its pipes.
const PIPE_QUIET_WAIT_MS: u64 = 300;

/// What one streaming ssh call answered.
/// What:
///     `status` is the exit code when ssh reported one,
///     `messages` is what `-E` wrote,
///     `stderr` is OpenSSH's standard error,
///     `aborted` says the caller stopped it,
///     and `received_stdout` says any standard output arrived.
///     Its sibling is today's `HostSshStreamAnswer`.
/// Why:
///     The host line caller reads these fields to retry a call never sent and report a broken one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostSshStreamAnswer = { status?: number; messages: string; stderr: string; aborted: boolean; receivedStdout: boolean };
/// ```
pub(super) struct HostSshStreamAnswer {
    /// Exit status,
    /// or nothing when a signal or the abort ended ssh.
    pub(super) status: Option<i32>,
    /// Client messages from the `-E` file.
    pub(super) messages: String,
    /// ssh's standard error text.
    pub(super) stderr: String,
    /// Whether the abort flag stopped this call.
    pub(super) aborted: bool,
    /// Whether any standard output chunk arrived.
    pub(super) received_stdout: bool,
}

/// Remove the message file and answer its text.
fn take_message_file(log: &Path) -> String {
    let messages: String = fs::read_to_string(log).unwrap_or_default();
    let _ = fs::remove_file(log);
    return messages;
}

/// Run one ssh call with its words,
/// forwarding completed standard-output lines and keeping only bounded state.
/// What:
///     `fn run_stream_once` starts `program` with its leading words and `-E <log>`,
///     writes optional standard input,
///     calls `on_line` for each line as it arrives,
///     stops the child when `should_abort` answers true,
///     waits for the pipes to close or fall quiet after exit,
///     and answers the status,
/// streams and client messages.
///     Its sibling is today's `runHostSshStream`.
/// Why:
///     One Windows command's progress lines must reach the caller while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runHostSshStream({ program, leading, args, folder, input, onStdoutLine, signal }): Promise<HostSshStreamAnswer> { ... }
/// ```
pub(super) fn run_stream_once(
    who: &WhoAsked,
    settings: &SshSettings,
    args: &[String],
    folder: &Path,
    input: Option<&str>,
    on_line: &mut dyn FnMut(&str),
    should_abort: &mut dyn FnMut() -> bool,
) -> HostSshStreamAnswer {
    let log: PathBuf = folder.join(format!("log-{}", unique_token()));
    let log_text: String = log.to_string_lossy().into_owned();
    let mut complete_args: Vec<String> = Vec::with_capacity(args.len() + 2);
    complete_args.push(String::from("-E"));
    complete_args.push(log_text);
    complete_args.extend_from_slice(args);
    let child = match start_streaming_program_for(
        who,
        settings.executable.as_str(),
        settings.leading.as_slice(),
        complete_args.as_slice(),
        input,
    ) {
        Ok(started) => started,
        Err(_start_error) => {
            let messages: String = take_message_file(log.as_path());
            return HostSshStreamAnswer {
                status: Option::None,
                messages,
                stderr: String::new(),
                aborted: false,
                received_stdout: false,
            };
        }
    };
    let answer = stream_started_program(StartedProgram {
        child,
        input,
        deadline_ms: Option::None,
        quiet_wait_ms: Some(PIPE_QUIET_WAIT_MS),
        abort: Some(should_abort),
        stdout: StdoutSink::Lines(on_line),
        stderr: StderrSink::Collected {
            forward_to: Option::None,
        },
    });
    let messages: String = take_message_file(log.as_path());
    return HostSshStreamAnswer {
        status: answer.status,
        messages,
        stderr: answer.stderr_text,
        aborted: answer.aborted,
        received_stdout: answer.received_stdout,
    };
}
