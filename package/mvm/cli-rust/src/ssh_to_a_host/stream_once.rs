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
/// Import the wait bounds shared with the host line caller.
use super::stream_call::{
    PIPE_QUIET_WAIT_MS,
    POLL_WAIT_MS,
};
/// Import the filesystem call that reads and removes the message file.
use std::fs;
/// Import the pipe reader and writer traits.
use std::io::{
    Read,
    Write,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and stream wiring.
use std::process::{
    Command,
    Stdio,
};
/// Import the channel that carries reader events.
use std::sync::mpsc;
/// Import the thread spawner for the pipe readers and input writer.
use std::thread;
/// Import the clock spans for the quiet wait and abort poll.
use std::time::{
    Duration,
    Instant,
};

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

/// One chunk or end event from a reader thread.
enum StreamEvent {
    /// A chunk of standard output.
    Stdout {
        /// Bytes of standard output.
        bytes: Vec<u8>,
    },
    /// A chunk of standard error.
    Stderr {
        /// Bytes of standard error.
        bytes: Vec<u8>,
    },
    /// The standard-output pipe closed.
    StdoutDone,
    /// The standard-error pipe closed.
    StderrDone,
}

/// Read one pipe to its end and send chunks on a channel.
fn read_pipe_into_channel<R: Read + Send + 'static>(
    mut pipe: R,
    sender: mpsc::Sender<StreamEvent>,
    is_stdout: bool,
) {
    let mut buffer = [0u8; 8_192];
    loop {
        let result = pipe.read(buffer.as_mut_slice());
        let count: usize = match result {
            Ok(0) => break,
            Ok(found) => found,
            Err(_read_error) => break,
        };
        let piece: Vec<u8> = buffer[..count].to_vec();
        let event = if is_stdout {
            StreamEvent::Stdout {
                bytes: piece,
            }
        } else {
            StreamEvent::Stderr {
                bytes: piece,
            }
        };
        if sender.send(event).is_err() {
            break;
        }
    }
    let done = if is_stdout {
        StreamEvent::StdoutDone
    } else {
        StreamEvent::StderrDone
    };
    let _ = sender.send(done);
}

/// Write all input bytes to the child's standard input and close it.
fn write_input(
    input_bytes: Vec<u8>,
    mut handle: std::process::ChildStdin,
) {
    let _ = handle.write_all(input_bytes.as_slice());
    let _ = handle.flush();
}

/// Emit every complete line in a byte buffer,
/// keeping the unterminated tail.
fn emit_complete_lines(
    pending: &mut Vec<u8>,
    chunk: &[u8],
    on_line: &mut dyn FnMut(&str),
) {
    pending.extend_from_slice(chunk);
    loop {
        let Some(at) = pending.iter().position(|byte| return *byte == b'\n') else {
            break;
        };
        let mut line_bytes: Vec<u8> = pending[..at].to_vec();
        if line_bytes.last() == Some(&b'\r') {
            line_bytes.pop();
        }
        let line: String = String::from_utf8_lossy(line_bytes.as_slice()).into_owned();
        on_line(line.as_str());
        pending.drain(..=at);
    }
}

/// Run one ssh call with its words,
/// forwarding completed standard-output lines and keeping only bounded state.
/// What:
///     `fn run_stream_once` starts `program` with its leading words and `-E <log>`,
///     writes optional standard input,
///     reads both pipes on threads,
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
    let mut command = Command::new(settings.executable.as_str());
    command.args(settings.leading.as_slice());
    command.args(complete_args.as_slice());
    if input.is_some() {
        command.stdin(Stdio::piped());
    } else {
        command.stdin(Stdio::null());
    }
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let started = command.spawn();
    let Ok(mut child) = started else {
        let messages: String = fs::read_to_string(log.as_path()).unwrap_or_default();
        let _ = fs::remove_file(log.as_path());
        return HostSshStreamAnswer {
            status: Option::None,
            messages,
            stderr: String::new(),
            aborted: false,
            received_stdout: false,
        };
    };
    if let Some(bytes) = input
        && let Some(handle) = child.stdin.take()
    {
        let owned: Vec<u8> = bytes.as_bytes().to_vec();
        let _ = thread::spawn(move || return write_input(owned, handle));
    }
    let (sender, receiver) = mpsc::channel::<StreamEvent>();
    let stdout_sender = sender.clone();
    let stderr_sender = sender.clone();
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    if let Some(pipe) = stdout_pipe {
        let _ = thread::spawn(move || return read_pipe_into_channel(pipe, stdout_sender, true));
    }
    if let Some(pipe) = stderr_pipe {
        let _ = thread::spawn(move || return read_pipe_into_channel(pipe, stderr_sender, false));
    }
    drop(sender);
    let mut pending_stdout: Vec<u8> = Vec::new();
    let mut stderr_bytes: Vec<u8> = Vec::new();
    let mut received_stdout: bool = false;
    let mut stdout_done: bool = false;
    let mut stderr_done: bool = false;
    let mut aborted: bool = false;
    let mut exit_status: Option<i32> = Option::None;
    let mut exited: bool = false;
    let mut exited_at: Option<Instant> = Option::None;
    let mut last_activity: Instant = Instant::now();
    loop {
        if !exited {
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_status = status.code();
                    exited = true;
                    exited_at = Some(Instant::now());
                    last_activity = Instant::now();
                }
                Ok(None) => {}
                Err(_wait_error) => {
                    exited = true;
                    exit_status = Option::None;
                    exited_at = Some(Instant::now());
                    last_activity = Instant::now();
                }
            }
        }
        if should_abort() {
            aborted = true;
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        match receiver.recv_timeout(Duration::from_millis(POLL_WAIT_MS)) {
            Ok(StreamEvent::Stdout {
                bytes: chunk,
            }) => {
                received_stdout = true;
                last_activity = Instant::now();
                emit_complete_lines(&mut pending_stdout, chunk.as_slice(), on_line);
            }
            Ok(StreamEvent::Stderr {
                bytes: chunk,
            }) => {
                last_activity = Instant::now();
                stderr_bytes.extend_from_slice(chunk.as_slice());
            }
            Ok(StreamEvent::StdoutDone) => {
                stdout_done = true;
            }
            Ok(StreamEvent::StderrDone) => {
                stderr_done = true;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                stdout_done = true;
                stderr_done = true;
            }
        }
        if exited && stdout_done && stderr_done {
            break;
        }
        if let Some(moment) = exited_at
            && moment.elapsed() >= Duration::from_millis(PIPE_QUIET_WAIT_MS)
            && last_activity.elapsed() >= Duration::from_millis(PIPE_QUIET_WAIT_MS)
        {
            break;
        }
    }
    if !pending_stdout.is_empty() {
        let line: String = String::from_utf8_lossy(pending_stdout.as_slice()).into_owned();
        on_line(line.as_str());
    }
    let messages: String = fs::read_to_string(log.as_path()).unwrap_or_default();
    let _ = fs::remove_file(log.as_path());
    let stderr: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
    return HostSshStreamAnswer {
        status: exit_status,
        messages,
        stderr,
        aborted,
        received_stdout,
    };
}
