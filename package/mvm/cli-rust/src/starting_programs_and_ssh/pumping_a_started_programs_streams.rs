//! What:
//!     Pumps one started child's two output pipes while it runs,
//!     forwarding standard output byte for byte or line by line,
//!     collecting standard error as parsed text,
//!     and waiting with an optional deadline,
//!     abort question and quiet-pipe bound.
//! Why:
//!     The shared stream callers need one child wait and one pair of pipe readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts and backend/hosts/ssh-stream-client.ts
//! ```

/// Import the shared atomic activity counter.
use std::sync::atomic::Ordering;
/// Import the channel and receiver errors.
use std::sync::mpsc;
/// Import the thread pause used while a finished stream waits for the child.
use std::thread;
/// Import the clock and pause used for bounds and polling.
use std::time::{
    Duration,
    Instant,
};

/// Import the shared child-tree ending used when a caller aborts the call.
/// What:
///     `kill_the_tree_of_a_started_program` ends the child and every process below it.
///     Its sibling `Child::kill` ends only the child itself.
/// Why:
///     A command that is aborted must leave nothing it started still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { killTheTreeOfAStartedProgram } from '../ending-a-started-program/ending-everything-it-started.ts';
/// ```
use crate::ending_a_started_program::ending_everything_it_started::kill_the_tree_of_a_started_program;
/// Import the shared types,
/// events and helpers.
use super::started_program_streams::{
    PIPE_CLOSE_WAIT_MILLISECONDS,
    POLL_MILLISECONDS,
    StartedProgram,
    StderrEvent,
    StdoutEvent,
    StdoutSink,
    StreamedProgramAnswer,
    emit_last_line,
    push_completed_lines,
    receive_while_reading,
    status_code_of,
};
/// Import the reader-thread starter and its shared records.
use super::starting_the_readers_of_a_started_program::start_readers;
/// Import the shared stream answer types.
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    StdoutStream,
    StreamedStderr,
};

/// Pump one started child's streams to their sinks and answer what it saw.
pub(crate) fn stream_started_program(started: StartedProgram<'_>) -> StreamedProgramAnswer {
    let StartedProgram {
        mut child,
        input,
        deadline_ms,
        quiet_wait_ms,
        mut abort,
        ending,
        mut on_first_output,
        mut stdout,
        stderr,
    } = started;
    let line_mode: bool = matches!(&stdout, StdoutSink::Lines(_));
    let forward_who = match &stdout {
        // A byte-forwarding command writes to the output of who asked.
        StdoutSink::ForwardTo(who) => Some(who.clone()),
        // Line streaming hands completed lines to its callback instead.
        StdoutSink::Lines(_) => Option::None,
    };
    let readers = start_readers(&mut child, input, line_mode, forward_who, stderr);
    let stdout_receiver = readers.stdout_receiver;
    let stderr_receiver = readers.stderr_receiver;
    let stdout_progress = readers.stdout_progress;
    let stderr_progress = readers.stderr_progress;
    let activity = readers.activity;
    let collected_stderr: bool = readers.collected_stderr;
    let started_at: Instant = Instant::now();
    let mut exit_code: Option<i32> = Option::None;
    let mut exited: bool = false;
    let mut exited_at: Option<Instant> = Option::None;
    let mut wait_failure: Option<String> = Option::None;
    let mut timed_out: bool = false;
    let mut aborted: bool = false;
    let mut last_activity: Instant = Instant::now();
    let mut seen_activity: u64 = 0;
    // What: whether the first-output place has been called.
    // Why:  the place hears the first output once, not every poll.
    let mut heard_first_output: bool = false;
    let mut pending_stdout: Vec<u8> = Vec::new();
    let mut received_stdout: bool = false;
    let mut stdout_forwarded: Option<StdoutStream> = Option::None;
    let mut stdout_lines_done: Option<bool> = Option::None;
    let mut stderr_streamed: Option<StreamedStderr> = Option::None;
    let mut stderr_text: Option<String> = Option::None;
    loop {
        if !exited {
            match child.try_wait() {
                Ok(Some(status)) => {
                    exit_code = status_code_of(status);
                    exited = true;
                    exited_at = Some(Instant::now());
                    last_activity = Instant::now();
                }
                Ok(None) => {}
                Err(error) => {
                    exited = true;
                    wait_failure = Some(error.to_string());
                    exited_at = Some(Instant::now());
                    last_activity = Instant::now();
                }
            }
        }
        let called_abort: bool = match abort.as_mut() {
            // The caller's abort question said to stop the child.
            Some(should_abort) => (**should_abort)(),
            // No abort question was given.
            None => false,
        };
        let ending_wish: bool = match ending.as_ref() {
            // The asker recorded an ending signal.
            Some(who) => who.asked_to_end(),
            // This call watches no ending signal.
            None => false,
        };
        if called_abort || ending_wish {
            aborted = true;
            // What: the child's process number taken before its tree is ended.
            // Why:  the tree reader needs the leader's number while it still stands.
            kill_the_tree_of_a_started_program(Some(child.id()));
            let _ = child.wait();
            break;
        }
        if !heard_first_output && (stdout_progress.saw_bytes() || stderr_progress.saw_bytes()) {
            heard_first_output = true;
            if let Some(place) = on_first_output.as_mut() {
                // What: the caller's first-output place, called now.
                // Why:  a watcher waiting for a first sign starts from this moment.
                (**place)();
            }
        }
        let activity_now: u64 = activity.load(Ordering::SeqCst);
        if activity_now != seen_activity {
            seen_activity = activity_now;
            last_activity = Instant::now();
        }
        let stdout_finished: bool = stdout_forwarded.is_some() || stdout_lines_done.is_some();
        if !stdout_finished {
            match stdout_receiver.recv_timeout(Duration::from_millis(POLL_MILLISECONDS)) {
                Ok(StdoutEvent::Chunk {
                    bytes,
                }) => {
                    received_stdout = true;
                    last_activity = Instant::now();
                    if let StdoutSink::Lines(on_line) = &mut stdout {
                        push_completed_lines(&mut pending_stdout, bytes.as_slice(), &mut **on_line);
                    }
                }
                Ok(StdoutEvent::LinesDone {
                    received,
                }) => {
                    if received {
                        received_stdout = true;
                    }
                    stdout_lines_done = Some(received);
                }
                Ok(StdoutEvent::Forwarded(stream)) => {
                    let failed: bool = stream.broken || stream.write_error.is_some();
                    stdout_forwarded = Some(stream);
                    if failed && !exited {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    if line_mode {
                        stdout_lines_done = Some(received_stdout);
                    } else {
                        stdout_forwarded = Some(StdoutStream::default());
                    }
                }
            }
        } else {
            thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
        }
        if stderr_streamed.is_none() && stderr_text.is_none() {
            match stderr_receiver.try_recv() {
                Ok(StderrEvent::Streamed(stream)) => stderr_streamed = Some(stream),
                Ok(StderrEvent::TextDone(text)) => stderr_text = Some(text),
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
        }
        if let Some(deadline) = deadline_ms
            && !exited
            && started_at.elapsed() >= Duration::from_millis(deadline)
        {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break;
        }
        if let Some(quiet) = quiet_wait_ms {
            let stdout_now_finished: bool =
                stdout_forwarded.is_some() || stdout_lines_done.is_some();
            let stderr_finished: bool = stderr_streamed.is_some() || stderr_text.is_some();
            if exited && stdout_now_finished && stderr_finished {
                break;
            }
            if let Some(moment) = exited_at
                && moment.elapsed() >= Duration::from_millis(quiet)
                && last_activity.elapsed() >= Duration::from_millis(quiet)
            {
                break;
            }
        } else if exited {
            break;
        }
    }
    let bound: Duration = Duration::from_millis(PIPE_CLOSE_WAIT_MILLISECONDS);
    let stdout_stream: StdoutStream = if let Some(stream) = stdout_forwarded {
        stream
    } else if line_mode {
        if let StdoutSink::Lines(on_line) = &mut stdout {
            emit_last_line(&mut pending_stdout, &mut **on_line);
        }
        StdoutStream::default()
    } else {
        match receive_while_reading(&stdout_receiver, stdout_progress.as_ref(), bound) {
            Some(StdoutEvent::Forwarded(stream)) => stream,
            _other => StdoutStream::default(),
        }
    };
    let stderr_stream: StreamedStderr = if let Some(stream) = stderr_streamed {
        stream
    } else if collected_stderr {
        StreamedStderr::default()
    } else {
        match receive_while_reading(&stderr_receiver, stderr_progress.as_ref(), bound) {
            Some(StderrEvent::Streamed(stream)) => stream,
            _other => StreamedStderr::default(),
        }
    };
    let collected_text: String = if let Some(text) = stderr_text {
        text
    } else if collected_stderr {
        match receive_while_reading(&stderr_receiver, stderr_progress.as_ref(), bound) {
            Some(StderrEvent::TextDone(text)) => text,
            _other => String::new(),
        }
    } else {
        String::new()
    };
    if line_mode {
        received_stdout = received_stdout || stdout_lines_done.unwrap_or(false);
    }
    let bad_stdout: bool = stdout_stream.broken || stdout_stream.write_error.is_some();
    let status: Option<i32> = if timed_out || aborted || bad_stdout {
        Option::None
    } else {
        exit_code
    };
    return StreamedProgramAnswer {
        status,
        timed_out,
        aborted,
        stdout: stdout_stream,
        received_stdout,
        stderr: stderr_stream,
        stderr_text: collected_text,
        wait_failure,
    };
}
