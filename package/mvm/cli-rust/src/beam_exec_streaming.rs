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

/// Import the JSON value type that reads the configured Beam command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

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

/// Import the clock and pause used for the deadline.
/// What:
///     `Instant` measures elapsed time,
///     and `Duration` names a span.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     A stuck Beam command is stopped at today's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(..., timeout) and Date.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the stream helpers that forward bytes and filter the end marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
use crate::beam_streamed_stderr::{
    StreamedStderr,
    stream_stderr,
    stream_stdout,
};

/// Environment variable naming the Beam command as a JSON array of non-empty strings,
/// copied from `BEAM_COMMAND_ENV` in `package/mvm/cli/src/backend/beam-configuration.ts:22`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_COMMAND_ENV = 'MVM_BEAM_COMMAND';
/// ```
const BEAM_COMMAND_ENV: &str = "MVM_BEAM_COMMAND";

/// Advice today's program prints when the Beam command cannot be started,
/// copied from `BEAM_REMEDY` in `package/mvm/cli/src/backend/beam-configuration.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_REMEDY = 'The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example ["beam"]).';
/// ```
const BEAM_REMEDY: &str = "The beam backend needs the Beam CLI (`beam`) on PATH, or MVM_BEAM_COMMAND set to a JSON array naming it (for example [\"beam\"]).";

/// Pause between two checks whether Beam has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 10;
/// ```
const POLL_MILLISECONDS: u64 = 10;

/// What one streaming Beam call answered.
/// What:
///     `status` is Beam's exit status,
///     `timed_out` says the deadline ended it,
///     the marker fields keep the stderr text after the guest script's end marker,
///     and the byte vectors keep every byte both streams wrote.
///     Its sibling is the shared runner's `BeamAnswer`,
///     which captures text only.
/// Why:
///     The caller decides gone machine,
///     output size,
///     timeout and forwarded bytes from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamingAnswer = { status?: number; timedOut: boolean; sawCommandEndMarker: boolean; stderrAfterCommandEnd: string; stderrTail: string; stdout: Buffer; stderr: Buffer };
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
    /// Every byte standard output wrote.
    pub(crate) stdout: Vec<u8>,
    /// Every byte standard error wrote outside the marker.
    pub(crate) stderr: Vec<u8>,
}

/// Read the configured Beam command and its leading arguments,
/// or nothing when the variable is malformed.
/// What:
///     `pub(crate) fn parse_streaming_beam_command` mirrors today's `beamCommand` for the streaming runner,
///     which needs the words itself.
///     Its sibling is the shared runner's parser that takes a `BeamCommand`.
/// Why:
///     A malformed variable is handed over to today's precise refusal before Beam starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCommand(): readonly [string, ...string[]]
/// ```
pub(crate) fn parse_streaming_beam_command() -> Option<(String, Vec<String>)> {
    // What: the variable's value,
    //       empty when it is unset.
    // Why:  empty names the bare `beam` word on PATH.
    let value: String = std::env::var(BEAM_COMMAND_ENV).unwrap_or_default();
    if value.is_empty() {
        return Some((String::from("beam"), Vec::new()));
    }
    let parsed: Value = serde_json::from_str(value.as_str()).ok()?;
    let elements = parsed.as_array()?;
    if elements.is_empty() {
        return None;
    }
    // What: the array's words in order.
    // Why:  the first is the executable,
    //       and the rest lead its arguments.
    let mut words: Vec<String> = Vec::with_capacity(elements.len());
    for element in elements {
        let word: &str = element.as_str()?;
        if word.is_empty() {
            return None;
        }
        words.push(word.to_owned());
    }
    let mut iterator = words.into_iter();
    let executable: String = iterator.next()?;
    let leading: Vec<String> = iterator.collect();
    return Some((executable, leading));
}

/// Build today's missing-program sentence for one configured executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingProgramSentence(executable: string): string { ... }
/// ```
fn missing_program_sentence(executable: &str) -> String {
    let first_line: String = if executable.contains('/') {
        format!("The executable {executable} does not exist, so nothing ran.")
    } else {
        format!(
            "The executable `{executable}` was not found in any directory of PATH, so nothing ran."
        )
    };
    return format!("{first_line}\n{BEAM_REMEDY}");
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

/// Start one streaming `beam vm exec` call and answer its streams and status.
/// What:
///     `pub(crate) fn run_streaming` builds today's streaming words,
///     forwards both pipes while the command runs,
///     stops Beam at the deadline,
///     and answers the collected streams and status.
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
    command_words: &(String, Vec<String>),
    full_name: &str,
    guest_words: &[String],
    deadline_ms: u64,
) -> Result<StreamingAnswer, String> {
    let executable: &str = command_words.0.as_str();
    let leading: &[String] = command_words.1.as_slice();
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
    let stdout_reader = thread::spawn(move || return stream_stdout(stdout_pipe));
    let stderr_reader = thread::spawn(move || return stream_stderr(stderr_pipe));
    let started: Instant = Instant::now();
    let mut finished: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    let mut wait_failure: Option<String> = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                finished = Some(status);
                break;
            }
            Ok(None) => {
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
    let stdout_bytes: Vec<u8> = stdout_reader.join().unwrap_or_default();
    let stderr_stream: StreamedStderr = stderr_reader.join().unwrap_or_default();
    if let Some(message) = wait_failure {
        return Err(message);
    }
    let status: Option<i32> = if timed_out {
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
        stdout: stdout_bytes,
        stderr: stderr_stream.all,
    });
}
