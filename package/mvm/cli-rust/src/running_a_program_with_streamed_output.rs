//! What:
//!     Starts one program with its words,
//!     forwards both output pipes to the caller as bytes arrive,
//!     waits for the program with a deadline,
//!     and answers its streams and status.
//! Why:
//!     Beam's and Podman's `exec` both show a command's output while it runs,
//!     stop the program at its deadline,
//!     and keep only a bounded tail of each stream for the messages at the end.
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

/// Import the process builder,
/// the stderr pipe handle and its pipe kinds.
/// What:
///     `Command` describes the program to start,
///     `ChildStderr` is the started program's standard-error pipe,
///     `Stdio` names how its streams are wired,
///     and `ExitStatus` is its finished status.
///     Their siblings `ChildStdout` and `Child` are the output pipe and the running process.
/// Why:
///     Streaming starts the program with no input and both output pipes,
///     and the caller passes the reader for its standard-error pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    ChildStderr,
    Command,
    ExitStatus,
    Stdio,
};

/// Import the channel that carries each reader's result and the shared reference count.
/// What:
///     `mpsc::channel` passes one reader's result to the waiting thread,
///     and `Arc` shares one reader's wait record with the main thread.
///     Their sibling `AtomicBool` shares a flag without a wait.
/// Why:
///     Each pipe reader may stay blocked when a child keeps the pipes open,
///     so its result waits under a bound only while it waits on the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node promises settle or race a timer.
/// ```
use std::sync::{
    Arc,
    mpsc,
};

/// Import the thread spawner that drains each pipe beside the waiting main thread.
/// What:
///     `std::thread::spawn` starts one closure on another thread.
///     Its sibling `thread::scope` borrows locals instead of owning them.
/// Why:
///     A full pipe must never block the program while the main thread waits with its deadline.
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
///     A stuck command is stopped at today's deadline,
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

/// Import the shared missing-program sentence builder.
/// What:
///     `missing_program_sentence` builds today's two-line sentence for a missing executable and its advice line.
///     Its sibling is the shared runner's own `run_program`,
///     which answers the operating system's start error.
/// Why:
///     A missing Beam or Podman program prints the same wording in both runners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExecutableNotFoundError } from './spawn-errors.ts';
/// ```
use crate::running_a_program_with_a_deadline::missing_program_sentence;

/// Import the shared stream readers and their answer types.
/// What:
///     `ReaderProgress` records whether a reader waits on its pipe,
///     `StdoutStream` and `StreamedStderr` carry each stream's answer,
///     `StreamingAnswer` carries the whole call's answer,
///     and `stream_stdout` forwards standard output bytes unchanged.
///     Their sibling is Beam's `stream_stderr`,
///     which reads standard error through the caller's function.
/// Why:
///     Each pipe reader runs on its own thread and sends one of these answers back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
use crate::streaming_a_programs_output::{
    ReaderProgress,
    StdoutStream,
    StreamedStderr,
    StreamingAnswer,
    stream_stdout,
};

/// Pause between two checks whether the program has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 10;
/// ```
const POLL_MILLISECONDS: u64 = 10;

/// Longest wait for a pipe reader after the program has ended or been killed.
/// What:
///     Two seconds is enough to drain pipes that close with the program,
///     and stops a child holding them open from keeping the program waiting.
///     Its sibling is the one-hour command deadline.
/// Why:
///     The owner asked for a bound of its own after the program ends or is killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_CLOSE_WAIT_MS = 2_000;
/// ```
const PIPE_CLOSE_WAIT_MS: u64 = 2_000;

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

/// Receive one reader's result while it is still working,
/// and give up only when it has waited on its pipe past `bound`.
/// What:
///     `fn receive_while_reading` visits the result channel and the reader's wait record,
///     answering its result or nothing when the pipe wait passes the bound.
///     Its sibling is `RecvTimeoutError`,
///     which names why a short wait ended.
/// Why:
///     A slow reader of our output may still write for longer than the bound,
///     and only waiting on the program's pipe can be given up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function receiveWhileReading<T>(receiver, progress, bound) { while (!progress.stalledFor(bound)) { if (receiver.hasValue) return receiver.value; await delay(10); } return undefined; }
/// ```
fn receive_while_reading<T>(
    receiver: &mpsc::Receiver<T>,
    progress: &ReaderProgress,
    bound: Duration,
) -> Option<T> {
    loop {
        match receiver.try_recv() {
            // The reader finished and its result is here.
            Ok(value) => return Some(value),
            // The reader thread ended without sending a result.
            Err(mpsc::TryRecvError::Disconnected) => return None,
            // The reader is still working.
            Err(mpsc::TryRecvError::Empty) => {}
        }
        if progress.stalled_for(bound) {
            return None;
        }
        match receiver.recv_timeout(Duration::from_millis(POLL_MILLISECONDS)) {
            Ok(value) => return Some(value),
            // One short poll passed without a result.
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // The reader thread ended without sending a result.
            Err(mpsc::RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Start one streaming program call and answer its streams and status.
/// What:
///     `pub(crate) fn run_streaming` starts `executable` with `leading` and `args`,
///     gives it no standard input,
///     reads standard output at every pipe,
///     reads standard error through `read_stderr`,
///     forwards both pipes while the program runs,
///     stops it at the deadline or when the standard-output reader is gone,
///     and answers the bounded tails and status.
///     Its sibling is the shared runner's `run_with`,
///     which captures both streams to their end.
/// Why:
///     Streaming output and byte-exact forwarding need their own way of reading both pipes,
///     and Beam's and Podman's `exec` start theirs the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnSending({ executable, leading, remedy, args, deadlineMs, readStderr }): Promise<StreamingAnswer>
/// ```
pub(crate) fn run_streaming(
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    read_stderr: fn(ChildStderr, &ReaderProgress) -> StreamedStderr,
) -> Result<StreamingAnswer, String> {
    // What: the complete command builder with the executable, its leading words and this call's words.
    // Why:  every stream and word below belongs to that one start.
    let mut command = Command::new(executable);
    command.args(leading);
    command.args(args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: the started program, or this call's failure sentence when it cannot start.
    // Why:  a missing program gets today's two-line sentence and any other start failure its own reason.
    let mut child = match command.spawn() {
        // The program started; its pipes and process number are ready to read and wait on.
        Ok(started) => started,
        // The program could not start.
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(missing_program_sentence(executable, remedy));
            }
            return Err(format!("{error}"));
        }
    };
    // What: the program's standard-output pipe.
    // Why:  the reader thread takes ownership of it.
    let stdout_pipe = match child.stdout.take() {
        // The pipe the start created.
        Some(pipe) => pipe,
        // A start without both pipes cannot forward the command's bytes.
        None => {
            return Err(String::from("the command gave no standard output pipe"));
        }
    };
    // What: the program's standard-error pipe.
    // Why:  the second reader thread takes ownership of it.
    let stderr_pipe = match child.stderr.take() {
        // The pipe the start created.
        Some(pipe) => pipe,
        // A start without both pipes cannot forward the command's bytes.
        None => return Err(String::from("the command gave no standard error pipe")),
    };
    let (stdout_sender, stdout_receiver) = mpsc::channel();
    let (stderr_sender, stderr_receiver) = mpsc::channel();
    // What: each reader's shared wait record.
    // Why:  the main thread gives up on a reader only while it waits on its pipe past the bound.
    let stdout_progress: Arc<ReaderProgress> = Arc::new(ReaderProgress::default());
    let stderr_progress: Arc<ReaderProgress> = Arc::new(ReaderProgress::default());
    // What: this thread's own reference to each reader's wait record.
    // Why:  the closure takes one reference and the main thread keeps the other.
    let stdout_thread_progress: Arc<ReaderProgress> = Arc::clone(&stdout_progress);
    let stderr_thread_progress: Arc<ReaderProgress> = Arc::clone(&stderr_progress);
    let _stdout_thread = thread::spawn(move || {
        let _ = stdout_sender.send(stream_stdout(stdout_pipe, stdout_thread_progress.as_ref()));
    });
    let _stderr_thread = thread::spawn(move || {
        let _ = stderr_sender.send(read_stderr(stderr_pipe, stderr_thread_progress.as_ref()));
    });
    let started: Instant = Instant::now();
    // What: the program's exit status once it ends by itself.
    // Why:  a signal or the deadline leaves this empty and the caller reads status 1 or its timeout.
    let mut finished: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    // What: a failed wait's reason, when the operating system refused to report the status.
    // Why:  the caller answers that failure instead of an exit status.
    let mut wait_failure: Option<String> = None;
    // What: what standard output answered, once its reader has finished.
    // Why:  its failed write or gone reader ends the program early.
    let mut stdout_result: Option<StdoutStream> = None;
    loop {
        match child.try_wait() {
            // The program ended by itself or by a signal.
            Ok(Some(status)) => {
                finished = Some(status);
                break;
            }
            // The program still runs.
            Ok(None) => {
                if stdout_result.is_none() {
                    match stdout_receiver.try_recv() {
                        // The standard-output reader finished.
                        Ok(outcome) => {
                            // What: whether this reader ended because the caller's output could not be written.
                            // Why:  the program then has no reader for its output and is stopped.
                            let failed: bool = outcome.broken || outcome.write_error.is_some();
                            stdout_result = Some(outcome);
                            if failed {
                                let _ = child.kill();
                                let _ = child.wait();
                                break;
                            }
                        }
                        // The reader is still working.
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                        // The reader thread ended without sending a result.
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
            // The wait itself failed.
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                wait_failure = Some(error.to_string());
                break;
            }
        }
    }
    let bound: Duration = Duration::from_millis(PIPE_CLOSE_WAIT_MS);
    if stdout_result.is_none() {
        stdout_result = receive_while_reading(&stdout_receiver, stdout_progress.as_ref(), bound);
    }
    // What: what standard output answered, or an all-empty answer when the reader never sent one.
    // Why:  the caller reads its tail, its broken flag and its write failure.
    let stdout_stream: StdoutStream = stdout_result.unwrap_or_default();
    // What: what standard error answered, or an all-empty answer when the reader never sent one.
    // Why:  the caller reads its tail and, for Beam, its marker fields.
    let stderr_stream: StreamedStderr =
        receive_while_reading(&stderr_receiver, stderr_progress.as_ref(), bound)
            .unwrap_or_default();
    if let Some(message) = wait_failure {
        return Err(message);
    }
    // What: the program's exit status, or nothing when the deadline, a gone reader or a failed write ended it.
    // Why:  the caller reads 1 from nothing for those endings and the command's own code otherwise.
    let status: Option<i32> =
        if timed_out || stdout_stream.broken || stdout_stream.write_error.is_some() {
            None
        } else {
            finished.and_then(status_code_of)
        };
    // What: the streaming answer the caller reads.
    // Why:  one struct carries the status and both tails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, timedOut, sawCommandEndMarker: stderr_stream.saw_marker, stderrAfterCommandEnd: stderr_stream.after_marker, stderrTail: stderr_stream.tail, stdoutTail: stdout_stream.tail, stdoutWriteError: stdout_stream.write_error };
    // ```
    return Ok(StreamingAnswer {
        status,
        timed_out,
        saw_command_end_marker: stderr_stream.saw_marker,
        stderr_after_command_end: stderr_stream.after_marker,
        stderr_tail: stderr_stream.tail,
        stdout_tail: stdout_stream.tail,
        stdout_write_error: stdout_stream.write_error,
    });
}
