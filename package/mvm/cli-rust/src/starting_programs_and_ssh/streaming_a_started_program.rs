//! What:
//!     Pumps both streams of one started child while it runs,
//!     forwards standard output byte for byte or line by line,
//!     collects standard error as parsed text,
//!     and waits for the child with an optional deadline,
//!     abort question and quiet-pipe bound.
//! Why:
//!     Beam's and Podman's exec stream bytes with a deadline,
//!     a host's line call streams lines with an abort,
//!     and a guest ssh streams bytes with collected stderr,
//!     so the process wait and pipe readers stand once here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts and backend/hosts/ssh-stream-client.ts
//! ```

/// Import the process builder,
/// child and stream wiring.
use std::process::{
    Child,
    ChildStderr,
    Command,
    ExitStatus,
    Stdio,
};
/// Import the channel that carries reader results.
use std::sync::mpsc;

/// Import the reference-counted reader that a reader thread owns.
/// What:
///     `Arc` shares the standard-error reader between the start call and its reader thread.
///     Its sibling `Box` owns its value in one place only.
/// Why:
///     A reader that writes to who asked's streams is a closure carried into the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS functions already capture their environment.
/// ```
use std::sync::Arc;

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
/// Import the clock span used for the pipe-close bound.
use std::time::Duration;

/// Import the shared output reader and types.
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    ReaderProgress,
    StdoutStream,
    StreamedStderr,
};

/// Declare the stream pump that reads and waits for one started child.
#[path = "pumping_a_started_programs_streams.rs"]
mod pumping_a_started_programs_streams;
/// Declare the reader threads that drain a started child's pipes.
#[path = "starting_the_readers_of_a_started_program.rs"]
mod starting_the_readers_of_a_started_program;
/// Export the stream pump's entry point.
pub(crate) use pumping_a_started_programs_streams::stream_started_program;

/// Pause between two checks for the child's exit and its streams.
const POLL_MILLISECONDS: u64 = 10;

/// Longest wait for one reader after the child ended.
const PIPE_CLOSE_WAIT_MILLISECONDS: u64 = 2_000;

/// Where one started child's standard output goes.
pub(crate) enum StdoutSink<'a> {
    /// Forward bytes to this program's standard output and keep a bounded tail.
    Forward,
    /// Forward bytes to who asked's standard output and keep a bounded tail.
    ForwardTo(
        /// The caller whose standard output receives the bytes.
        WhoAsked,
    ),
    /// Split bytes into lines and hand each completed line to this callback.
    Lines(
        /// The callback receiving each completed line.
        &'a mut dyn FnMut(&str),
    ),
}

/// How one started child's standard error travels.
pub(crate) enum StderrSink {
    /// Let the named Beam or plain reader forward and parse it.
    Parsed(
        /// The reader that forwards and parses standard error.
        Arc<dyn Fn(ChildStderr, &ReaderProgress) -> StreamedStderr + Send + Sync>,
    ),
    /// Collect all of it as text and optionally forward its bytes.
    Collected {
        /// Whether to forward each chunk to this program's standard error as it arrives.
        forward: bool,
    },
}

/// One started child and how its streams travel.
pub(crate) struct StartedProgram<'a> {
    /// The child whose pipes are read and whose exit is waited for.
    pub(crate) child: Child,
    /// Text written to standard input,
    /// or nothing for an empty input.
    pub(crate) input: Option<&'a str>,
    /// Longest the child may run,
    /// or nothing for no deadline.
    pub(crate) deadline_ms: Option<u64>,
    /// Milliseconds without output after the child exits before pipes are given up,
    /// or nothing.
    pub(crate) quiet_wait_ms: Option<u64>,
    /// Called each poll;
    /// true stops the child at once.
    pub(crate) abort: Option<&'a mut dyn FnMut() -> bool>,
    /// Destination of standard output.
    pub(crate) stdout: StdoutSink<'a>,
    /// Reader of standard error.
    pub(crate) stderr: StderrSink,
}

/// What one started child answered.
pub(crate) struct StreamedProgramAnswer {
    /// Exit status,
    /// or nothing on a deadline,
    /// abort,
    /// broken output or wait failure.
    pub(crate) status: Option<i32>,
    /// Whether the deadline killed the child.
    pub(crate) timed_out: bool,
    /// Whether the abort question killed the child.
    pub(crate) aborted: bool,
    /// The forwarded standard output answer,
    /// empty for line mode.
    pub(crate) stdout: StdoutStream,
    /// Whether any standard output chunk or line arrived.
    pub(crate) received_stdout: bool,
    /// The parsed standard error answer,
    /// empty for collected text.
    pub(crate) stderr: StreamedStderr,
    /// Collected standard error text,
    /// empty for a parsed reader.
    pub(crate) stderr_text: String,
    /// The operating system's reason when the wait itself failed.
    pub(crate) wait_failure: Option<String>,
}

/// Standard output event sent from its reader thread.
enum StdoutEvent {
    /// One chunk of standard output for line splitting.
    Chunk {
        /// Bytes that just arrived.
        bytes: Vec<u8>,
    },
    /// Line mode finished,
    /// saying whether any standard output arrived.
    LinesDone {
        /// Whether any chunk arrived.
        received: bool,
    },
    /// Byte forwarding finished with its answer.
    Forwarded(
        /// The forwarded standard output answer.
        StdoutStream,
    ),
}

/// Standard error event sent from its reader thread.
enum StderrEvent {
    /// Byte forwarding and parsing finished with its answer.
    Streamed(
        /// The parsed standard error answer.
        StreamedStderr,
    ),
    /// Text collection finished with its whole text.
    TextDone(
        /// The collected standard error text.
        String,
    ),
}

/// Start one child with both output pipes and optional standard input.
pub(crate) fn start_streaming_program(
    executable: &str,
    leading: &[String],
    args: &[String],
    input: Option<&str>,
) -> std::io::Result<Child> {
    return start_streaming_program_for(
        &WhoAsked::of_this_process(),
        executable,
        leading,
        args,
        input,
    );
}

/// Start one child for who asked with both output pipes and optional standard input.
/// What:
///     `start_streaming_program_for` runs the child with the caller's environment and working folder.
///     Its sibling `start_streaming_program` keeps the process value for providers not moved yet.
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
    command.env_clear();
    command.envs(who.environment_entries().iter());
    if let Some(folder) = who.working_folder() {
        command.current_dir(folder);
    }
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn();
}

/// Read one exit status's numeric code,
/// or nothing when a signal ended the child.
fn status_code_of(status: ExitStatus) -> Option<i32> {
    return status.code();
}

/// Tell whether a byte is a line feed.
fn is_newline(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// Append one chunk to pending line bytes and emit each completed line.
fn push_completed_lines(
    pending: &mut Vec<u8>,
    chunk: &[u8],
    on_line: &mut dyn FnMut(&str),
) {
    pending.extend_from_slice(chunk);
    loop {
        let Some(at) = pending.iter().position(is_newline) else {
            break;
        };
        let line_bytes: Vec<u8> = pending[..at].to_vec();
        let line: String = line_text(line_bytes);
        on_line(line.as_str());
        pending.drain(..=at);
    }
}

/// Emit the unterminated tail as the last line when one stands.
fn emit_last_line(
    pending: &mut Vec<u8>,
    on_line: &mut dyn FnMut(&str),
) {
    if pending.is_empty() {
        return;
    }
    let line_bytes: Vec<u8> = std::mem::take(pending);
    let line: String = line_text(line_bytes);
    on_line(line.as_str());
}

/// Turn one line's bytes into text without its trailing carriage return.
fn line_text(mut line_bytes: Vec<u8>) -> String {
    if line_bytes.last() == Some(&b'\r') {
        line_bytes.pop();
    }
    return String::from_utf8_lossy(line_bytes.as_slice()).into_owned();
}

/// Receive one reader's result while it is still reading,
/// giving up only when it waits on its pipe past the bound.
fn receive_while_reading<T>(
    receiver: &mpsc::Receiver<T>,
    progress: &ReaderProgress,
    bound: Duration,
) -> Option<T> {
    loop {
        match receiver.try_recv() {
            Ok(value) => return Some(value),
            Err(mpsc::TryRecvError::Disconnected) => return None,
            Err(mpsc::TryRecvError::Empty) => {}
        }
        if progress.stalled_for(bound) {
            return None;
        }
        match receiver.recv_timeout(Duration::from_millis(POLL_MILLISECONDS)) {
            Ok(value) => return Some(value),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}
