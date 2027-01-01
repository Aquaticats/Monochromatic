//! What:
//!     Runs one long-lived command on a host over the kept SSH connection,
//!     handing each completed standard-output line to a sink as it arrives.
//! Why:
//!     A Windows machine's exec prints progress lines while the command runs,
//!     and the client's own messages stay apart from the command's streams.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-stream-client.ts and ssh-command-run-lines.ts
//! ```

/// Import the filesystem call that reads and removes the message file.
/// What:
///     `fs::read_to_string` reads the `-E` messages and `fs::remove_file` removes the file.
///     Their sibling `fs::read` returns raw bytes.
/// Why:
///     Every streaming call writes OpenSSH's own messages to one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, rm } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot join path segments.
/// Why:
///     The message file stands in the socket folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the pipe reader and writer traits.
/// What:
///     `Read::read` fills a byte buffer and `Write::write_all` writes a whole input.
///     Their sibling `BufRead` reads lines as text.
/// Why:
///     Both reader threads drain the child's pipes so the child never blocks on a full pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams deliver chunks through events.
/// ```
use std::io::{
    Read,
    Write,
};

/// Import the child process builder,
/// stream handles and exit status.
/// What:
///     `Command` starts ssh,
///     `ChildStdin` is its input pipe,
///     `Stdio` names how its streams are wired,
///     and `ExitStatus` is its finished status.
///     Their siblings `ChildStdout` and `ChildStderr` are its output pipes.
/// Why:
///     Streaming writes the input,
/// reads both output pipes and waits for the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the channel and the thread spawner that drain both output pipes.
/// What:
///     `mpsc::channel` carries chunks from reader threads to this thread,
///     and `thread::spawn` starts each reader.
///     Their sibling `Arc<Mutex<...>>` shares state without a channel.
/// Why:
///     One thread must watch the child's exit and abort flag while both pipes drain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads both streams on its own loop.
/// ```
use std::sync::mpsc;
/// Import the thread spawner for the pipe readers and the input writer.
use std::thread;

/// Import the clock spans for the quiet pipe wait and the abort poll.
/// What:
///     `Duration` is a length of time and `Instant` a moment on the clock.
///     Their sibling `SystemTime` reads the wall clock and can step.
/// Why:
///     The wait after ssh exits is 300 ms quiet,
/// and the abort flag is polled every few milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the shared unique name helper and the configured SSH settings.
/// What:
///     `unique_token` names the message file and `SshSettings` holds the ssh program and deadlines.
///     Their sibling is today's `randomUUID` and host settings reader.
/// Why:
///     The streaming call starts the same configured ssh program with its own message file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use super::client::unique_token;
/// Import the SSH settings type for the configured program and bounds.
use super::settings::SshSettings;
/// Import the host caller and its kept-connection helpers.
/// What:
///     `HostSsh` holds settings and cached plans,
///     `HostError`,
/// `HostSshAnswer` and `host_call` helpers word failures and carry host calls.
///     Their sibling is today's host session modules.
/// Why:
///     The streaming call uses the same kept connection flow as a captured call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHostLines } from './ssh-command-run-lines.ts';
/// ```
use super::connection_failures::{
    broke_message,
    drop_kept_connection,
    host_connection_broke,
    host_was_never_sent,
    no_answer_message,
};
/// Import the kept-connection and direct options builders.
use super::settings::{
    direct_options,
    kept_only_options,
    socket_path,
};
/// Import the host caller type and cached host answer type.
use super::client::HostSshAnswer;
/// Import the host call answer and failure type.
use super::host_call::HostError;
/// Import the shared socket folder and opener helpers.
use super::{
    HostSsh,
    host_connection_stands,
    open_host_connection,
};

/// The wait after ssh exited before its output pipes are given up.
const PIPE_QUIET_WAIT_MS: u64 = 300;

/// How long one poll of the child and its streams waits.
const POLL_WAIT_MS: u64 = 10;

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

/// What one streaming host command answered.
/// What:
///     `status` is the remote command's exit status,
///     `messages` and `stderr` are the ssh client's and remote error streams,
///     `aborted` says the caller stopped the call,
///     and `retried` says a fresh connection made this answer.
///     Its sibling is today's `runOnHostLines` answer.
/// Why:
///     The Windows exec runner reads status,
/// messages,
/// stderr and aborted from this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostLinesAnswer = { status?: number; messages: string; stderr: string; aborted: boolean; retried: boolean };
/// ```
pub(crate) struct HostLinesAnswer {
    /// Remote command exit status,
    /// or nothing when a signal or the abort ended it.
    pub(crate) status: Option<i32>,
    /// ssh client messages.
    pub(crate) messages: String,
    /// Remote standard error.
    pub(crate) stderr: String,
    /// Whether the abort ended the call.
    pub(crate) aborted: bool,
    /// Whether a fresh connection made this answer.
    pub(crate) retried: bool,
}

/// One chunk or end event from a reader thread.
enum StreamEvent {
    /// A chunk of standard output bytes.
    Stdout(Vec<u8>),
    /// A chunk of standard error bytes.
    Stderr(Vec<u8>),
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
            StreamEvent::Stdout(piece)
        } else {
            StreamEvent::Stderr(piece)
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
fn write_input(input_bytes: Vec<u8>, mut handle: std::process::ChildStdin) {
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
fn run_stream_once(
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
    if let Some(bytes) = input {
        if let Some(handle) = child.stdin.take() {
            let owned: Vec<u8> = bytes.as_bytes().to_vec();
            let _ = thread::spawn(move || return write_input(owned, handle));
        }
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
            Ok(StreamEvent::Stdout(chunk)) => {
                received_stdout = true;
                last_activity = Instant::now();
                emit_complete_lines(&mut pending_stdout, chunk.as_slice(), on_line);
            }
            Ok(StreamEvent::Stderr(chunk)) => {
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

/// What opening the connection answered for the streaming caller.
enum OpenedAnswer {
    /// The call may travel the connection.
    GoOn,
    /// The opener ended the call with this answer.
    Answered(HostLinesAnswer),
}

/// Run one line-streaming command on a host.
/// What:
///     `pub(crate) fn run_on_host_lines` checks the socket folder,
///     opens the kept connection when absent,
///     runs the command over it,
///     retries once on a fresh connection when it was never sent,
///     and answers the status and streams or today's failure sentence.
///     Its sibling is today's `runOnHostLines`.
/// Why:
///     The Windows exec runner reads the command's progress lines while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runOnHostLines({ alias, words, input, onStdoutLine, signal }): Promise<HostLinesAnswer> { ... }
/// ```
pub(crate) fn run_on_host_lines(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    on_line: &mut dyn FnMut(&str),
    should_abort: &mut dyn FnMut() -> bool,
) -> Result<HostLinesAnswer, HostError> {
    let folder = match super::settings::socket_folder() {
        super::settings::SocketFolder::Ready {
            folder,
        } => folder,
        super::settings::SocketFolder::Refusal {
            message,
        } => {
            return Err(HostError {
                message,
            });
        }
        super::settings::SocketFolder::HandOver => {
            return Err(HostError {
                message: String::from(
                    "no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path",
                ),
            });
        }
    };
    let socket_file = socket_path(alias, folder.as_path());
    let socket: String = socket_file.to_string_lossy().into_owned();
    let options: Vec<String> = kept_only_options(socket.as_str());
    let mut answered_address: Option<String> = Option::None;
    if host.no_kept.contains(socket.as_str()) {
        return send_directly_lines(
            host,
            alias,
            words,
            input,
            &folder,
            on_line,
            should_abort,
            false,
        );
    }
    let opened = open_when_absent_lines(
        host,
        alias,
        folder.as_path(),
        socket.as_str(),
        socket_file.as_path(),
    );
    match opened_answer_lines(
        host,
        opened,
        alias,
        folder.as_path(),
        socket.as_str(),
        &mut answered_address,
        false,
    )? {
        OpenedAnswer::Answered(answer) => return Ok(answer),
        OpenedAnswer::GoOn => {}
    }
    if !host_connection_stands(socket_file.as_path()) {
        host.no_kept.insert(socket.clone());
        return send_directly_lines(
            host,
            alias,
            words,
            input,
            &folder,
            on_line,
            should_abort,
            false,
        );
    }
    let mut once_args: Vec<String> = options.clone();
    once_args.push(String::from("-T"));
    once_args.push(alias.to_owned());
    once_args.extend_from_slice(words);
    let answer: HostSshStreamAnswer = run_stream_once(
        &host.settings,
        once_args.as_slice(),
        folder.as_path(),
        input,
        on_line,
        should_abort,
    );
    if answer.aborted {
        return Ok(HostLinesAnswer {
            status: answer.status,
            messages: answer.messages,
            stderr: answer.stderr,
            aborted: true,
            retried: false,
        });
    }
    if !answer.received_stdout && host_was_never_sent(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} no longer answered, so mvm dropped it and made it again once"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
        let reopened = open_when_absent_lines(
            host,
            alias,
            folder.as_path(),
            socket.as_str(),
            socket_file.as_path(),
        );
        match opened_answer_lines(
            host,
            reopened,
            alias,
            folder.as_path(),
            socket.as_str(),
            &mut answered_address,
            true,
        )? {
            OpenedAnswer::Answered(opened_result) => return Ok(opened_result),
            OpenedAnswer::GoOn => {}
        }
        if !host_connection_stands(socket_file.as_path()) {
            host.no_kept.insert(socket.clone());
            return send_directly_lines(
                host,
                alias,
                words,
                input,
                &folder,
                on_line,
                should_abort,
                true,
            );
        }
        let fresh: HostSshStreamAnswer = run_stream_once(
            &host.settings,
            once_args.as_slice(),
            folder.as_path(),
            input,
            on_line,
            should_abort,
        );
        if fresh.aborted {
            return Ok(HostLinesAnswer {
                status: fresh.status,
                messages: fresh.messages,
                stderr: fresh.stderr,
                aborted: true,
                retried: true,
            });
        }
        if fresh.status.is_none() || host_connection_broke(fresh.messages.as_str()) {
            drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
            return Err(HostError {
                message: broke_message(alias),
            });
        }
        return Ok(HostLinesAnswer {
            status: fresh.status,
            messages: fresh.messages,
            stderr: fresh.stderr,
            aborted: false,
            retried: true,
        });
    }
    if answer.status.is_none() || host_connection_broke(answer.messages.as_str()) {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} broke, so mvm dropped it for the next call to make again"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder.as_path(), socket.as_str());
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    return Ok(HostLinesAnswer {
        status: answer.status,
        messages: answer.messages,
        stderr: answer.stderr,
        aborted: false,
        retried: false,
    });
}

/// Open the kept connection when its socket does not stand.
fn open_when_absent_lines(
    host: &mut HostSsh,
    alias: &str,
    folder: &Path,
    socket: &str,
    socket_file: &Path,
) -> Option<HostSshAnswer> {
    if host_connection_stands(socket_file) {
        return Option::None;
    }
    return Some(open_host_connection(
        host,
        alias,
        folder,
        socket,
        host.settings.command_timeout_ms,
    ));
}

/// Interpret what opening the connection answered for the streaming caller.
fn opened_answer_lines(
    host: &mut HostSsh,
    opened: Option<HostSshAnswer>,
    alias: &str,
    folder: &Path,
    socket: &str,
    answered_address: &mut Option<String>,
    retried: bool,
) -> Result<OpenedAnswer, HostError> {
    let Some(opened_answer) = opened else {
        return Ok(OpenedAnswer::GoOn);
    };
    if let Some(address) = opened_answer.address_that_answered.as_ref() {
        *answered_address = Some(address.clone());
    }
    if opened_answer.status.is_none()
        || host_connection_broke(opened_answer.messages.as_str())
    {
        host.warn(
            "[mvm] [runOnHostLines]",
            format!(
                "the kept SSH connection to host {alias} broke, so mvm dropped it for the next call to make again"
            )
            .as_str(),
        );
        drop_kept_connection(host, alias, folder, socket);
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    if opened_answer.status != Some(0) {
        return Ok(OpenedAnswer::Answered(HostLinesAnswer {
            status: if opened_answer.timed_out {
                Option::None
            } else {
                opened_answer.status
            },
            aborted: opened_answer.timed_out,
            messages: opened_answer.messages,
            stderr: opened_answer.stderr,
            retried,
        }));
    }
    return Ok(OpenedAnswer::GoOn);
}

/// Send the streaming command directly,
/// without a kept connection.
#[allow(clippy::too_many_arguments)]
fn send_directly_lines(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    folder: &Path,
    on_line: &mut dyn FnMut(&str),
    should_abort: &mut dyn FnMut() -> bool,
    retried: bool,
) -> Result<HostLinesAnswer, HostError> {
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let reach_started_at: Instant = Instant::now();
    let reach = super::host_reach(host, alias, deadline_ms);
    let reach_options: Vec<String> = match &reach {
        super::HostReach::NoneAnswered => {
            return Err(HostError {
                message: no_answer_message(alias, Option::None, deadline_ms),
            });
        }
        super::HostReach::AsBefore => Vec::new(),
        super::HostReach::Answered {
            address: _address,
            options,
        } => options.clone(),
    };
    let answered_address: Option<String> = match &reach {
        super::HostReach::Answered {
            address,
            options: _options,
        } => Some(address.clone()),
        _other => Option::None,
    };
    let remaining_ms: u64 = deadline_ms.saturating_sub(
        reach_started_at
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX),
    );
    if remaining_ms == 0 {
        return Err(HostError {
            message: no_answer_message(alias, answered_address.as_deref(), deadline_ms),
        });
    }
    let mut args: Vec<String> = direct_options();
    args.extend_from_slice(reach_options.as_slice());
    args.push(String::from("-T"));
    args.push(alias.to_owned());
    args.extend_from_slice(words);
    let direct: HostSshStreamAnswer = run_stream_once(
        &host.settings,
        args.as_slice(),
        folder,
        input,
        on_line,
        should_abort,
    );
    if !direct.aborted && (direct.status.is_none() || host_connection_broke(direct.messages.as_str()))
    {
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    return Ok(HostLinesAnswer {
        status: direct.status,
        messages: direct.messages,
        stderr: direct.stderr,
        aborted: direct.aborted,
        retried,
    });
}
