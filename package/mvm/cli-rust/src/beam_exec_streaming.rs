//! What:
//!     Starts one streaming `beam vm exec` child with today's words,
//!     waits for it with a deadline,
//!     and answers its streams and status.
//! Why:
//!     The shared Beam runner captures both streams to their end,
//!     so streaming output as it arrives needs its own way of starting Beam.
//!     A caller sees a command's output while it runs and gets its bytes unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/beam-command-sending.ts
//! ```

/// Import the error kind that names a missing program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports a missing program with error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the process builder and its pipe kinds.
/// What:
///     `Command` describes the program to start,
///     and `Stdio` names how its streams are wired.
///     Their sibling `Child` is the started process.
/// Why:
///     Streaming starts Beam with no input and both output pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Import the channel that carries each reader's bounded result.
/// What:
///     `mpsc::channel` passes one reader's result to the waiting thread,
///     and `TryRecvError` says whether it has arrived.
///     Their sibling `AtomicBool` shares a flag without a wait.
/// Why:
///     Each pipe reader may stay blocked when a child keeps the pipes open,
///     so its result waits under a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node promises settle or race a timer.
/// ```
use std::sync::mpsc;

/// Import the thread spawner that drains each pipe beside the waiting main thread.
/// What:
///     `std::thread::spawn` starts one closure on another thread.
///     Its sibling `thread::scope` borrows locals instead of owning them.
/// Why:
///     A full pipe must never block Beam while the main thread waits with its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams are read asynchronously,
/// // so no thread call is needed.
/// ```
use std::thread;

/// Import the clock and pause used for the deadline and the pipe bound.
/// What:
///     `Instant` measures elapsed time,
///     and `Duration` names a span.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     A stuck Beam command is stopped at today's deadline,
///     and a pipe held by a child stops being waited for after its own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(..., timeout) and Date.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the shared Beam command words and missing-program sentence.
/// What:
///     `BeamCommand` holds the configured executable and leading words,
///     and `missing_program_sentence` builds today's refusal for a missing Beam.
///     Their siblings are the shared runner and this streaming starter.
/// Why:
///     The command variable has one parser and the missing-program sentence one wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCommand, BEAM_REMEDY } from './backend/beam-configuration.ts';
/// ```
use crate::beam_list_command::{
    BeamCommand,
    missing_program_sentence,
};

/// Import the stream helpers that forward bytes and filter the end marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
use crate::beam_streamed_stderr::{
    StdoutStream,
    StreamedStderr,
    stream_stderr,
    stream_stdout,
};

/// Pause between two checks whether Beam has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 10;
/// ```
const POLL_MILLISECONDS: u64 = 10;

/// Longest wait for a pipe reader after Beam has ended or been killed.
/// What:
///     Two seconds is enough to drain pipes that close with Beam,
///     and stops a child holding them open from keeping the program waiting.
///     Its sibling is the one-hour command deadline.
/// Why:
///     The owner asked for a bound of its own after Beam ends or is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_CLOSE_WAIT_MS = 2_000;
/// ```
const PIPE_CLOSE_WAIT_MS: u64 = 2_000;

/// What one streaming Beam call answered.
/// What:
///     `status` is Beam's exit status,
///     `timed_out` says the deadline ended it,
///     the marker fields keep the stderr text after the guest script's end marker,
///     the tails keep bounded ends of each stream,
///     and `stdout_broken` says its reader is gone.
///     Its sibling is the shared runner's `BeamAnswer`,
///     which captures text only.
/// Why:
///     The caller decides gone machine,
///     output size,
///     timeout and exit from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamingAnswer = { status?: number; timedOut: boolean; sawCommandEndMarker: boolean; stderrAfterCommandEnd: string; stderrTail: string; stdoutTail: string; stdoutBroken: boolean };
/// ```
pub(crate) struct StreamingAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended Beam.
    pub(crate) status: Option<i32>,
    /// Whether the deadline ended Beam.
    pub(crate) timed_out: bool,
    /// Whether the guest script's end marker arrived on standard error.
    pub(crate) saw_command_end_marker: bool,
    /// Standard error after the last end marker,
    /// or empty before one arrives.
    pub(crate) stderr_after_command_end: String,
    /// The bounded end of standard error without markers.
    pub(crate) stderr_tail: String,
    /// The bounded end of standard output.
    pub(crate) stdout_tail: String,
    /// Whether the standard-output reader went away.
    pub(crate) stdout_broken: bool,
}

/// Read one exit status's numeric code,
/// or nothing when a signal ended the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = status.code;
/// ```
fn status_code_of(status: ExitStatus) -> Option<i32> {
    return status.code();
}

/// Receive one reader's result before its deadline passes.
/// What:
///     `fn receive_until` waits for a channel value until `deadline`,
///     or answers nothing when none arrives.
///     Its sibling is `RecvTimeoutError`,
///     which names why a wait ended.
/// Why:
///     One bound covers both pipes when a child keeps them open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await Promise.race([reader, delay(1000)]);
/// ```
fn receive_until<T>(
    receiver: &mpsc::Receiver<T>,
    deadline: Instant,
) -> Option<T> {
    let remaining: Duration = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return receiver.try_recv().ok();
    }
    return receiver.recv_timeout(remaining).ok();
}

/// Start one streaming `beam vm exec` call and answer its streams and status.
/// What:
///     `pub(crate) fn run_streaming` builds today's streaming words,
///     forwards both pipes while the command runs,
///     stops Beam at the deadline or when the standard-output reader is gone,
///     and answers the bounded tails and status.
///     Its sibling is the shared runner's `run_with`,
///     which captures both streams to their end.
/// Why:
///     Streaming output and byte-exact forwarding need their own way of reading both pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnBeamSending({ executable, leading, fullName, words, streamTimeoutMs }): Promise<StreamingAnswer>
/// ```
pub(crate) fn run_streaming(
    command_words: &BeamCommand,
    full_name: &str,
    guest_words: &[String],
    deadline_ms: u64,
) -> Result<StreamingAnswer, String> {
    let executable: &str = command_words.executable.as_str();
    let leading: &[String] = command_words.leading.as_slice();
    let mut command = Command::new(executable);
    command.args(leading);
    command.args([
        "--no-input",
        "vm",
        "exec",
        "--cwd",
        "/root",
        full_name,
        "--",
    ]);
    command.args(guest_words);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(started) => started,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(missing_program_sentence(executable));
            }
            return Err(format!("{error}"));
        }
    };
    let stdout_pipe = match child.stdout.take() {
        Some(pipe) => pipe,
        None => {
            return Err(String::from(
                "the beam command gave no standard output pipe",
            ));
        }
    };
    let stderr_pipe = match child.stderr.take() {
        Some(pipe) => pipe,
        None => return Err(String::from("the beam command gave no standard error pipe")),
    };
    let (stdout_sender, stdout_receiver) = mpsc::channel();
    let (stderr_sender, stderr_receiver) = mpsc::channel();
    let _stdout_thread = thread::spawn(move || {
        let _ = stdout_sender.send(stream_stdout(stdout_pipe));
    });
    let _stderr_thread = thread::spawn(move || {
        let _ = stderr_sender.send(stream_stderr(stderr_pipe));
    });
    let started: Instant = Instant::now();
    let mut finished: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    let mut wait_failure: Option<String> = None;
    let mut stdout_result: Option<StdoutStream> = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                finished = Some(status);
                break;
            }
            Ok(None) => {
                if stdout_result.is_none() {
                    match stdout_receiver.try_recv() {
                        Ok(outcome) => {
                            let broken: bool = outcome.broken;
                            stdout_result = Some(outcome);
                            if broken {
                                let _ = child.kill();
                                let _ = child.wait();
                                break;
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            stdout_result = Some(StdoutStream::default());
                        }
                    }
                }
                if started.elapsed() >= Duration::from_millis(deadline_ms) {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                wait_failure = Some(error.to_string());
                break;
            }
        }
    }
    // What: the one moment both pipe waits end at.
    // Why:  both pipes are bounded by one wait after Beam ended or was killed.
    let pipe_deadline: Instant = Instant::now() + Duration::from_millis(PIPE_CLOSE_WAIT_MS);
    if stdout_result.is_none() {
        stdout_result = receive_until(&stdout_receiver, pipe_deadline);
    }
    let stdout_stream: StdoutStream = stdout_result.unwrap_or_default();
    let stderr_stream: StreamedStderr =
        receive_until(&stderr_receiver, pipe_deadline).unwrap_or_default();
    if let Some(message) = wait_failure {
        return Err(message);
    }
    let status: Option<i32> = if timed_out || stdout_stream.broken {
        None
    } else {
        finished.and_then(status_code_of)
    };
    return Ok(StreamingAnswer {
        status,
        timed_out,
        saw_command_end_marker: stderr_stream.saw_marker,
        stderr_after_command_end: stderr_stream.after_marker,
        stderr_tail: stderr_stream.tail,
        stdout_tail: stdout_stream.tail,
        stdout_broken: stdout_stream.broken,
    });
}
