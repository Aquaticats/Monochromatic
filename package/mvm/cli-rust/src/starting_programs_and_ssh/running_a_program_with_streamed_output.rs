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

/// Declare the shared pump for one started child's streams.
#[path = "streaming_a_started_program.rs"]
mod streaming_a_started_program;

/// Import the finished-answer type of the shared pump.
use streaming_a_started_program::StreamedProgramAnswer;
/// Export the shared pump and its stream sink choices.
/// What:
///     `StartedProgram` carries one started child and its stream sinks,
///     `StdoutSink` chooses byte forwarding or line splitting,
///     `StderrSink` chooses a parsed reader or collected text,
///     and `start_streaming_program` and `stream_started_program` start and pump it.
///     Their sibling is this module's `run_streaming`,
///     which is Beam's and Podman's wrapper around them.
/// Why:
///     Host line streaming and guest ssh streaming share this one process pump.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './streaming-a-started-program.ts';
/// ```
pub(crate) use streaming_a_started_program::{
    StartedProgram,
    StderrSink,
    StdoutSink,
    start_streaming_program,
    stream_started_program,
};

/// Import the error kind that names a missing program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports a missing program with error.code === 'ENOENT'.
/// ```
use std::io::ErrorKind;

/// Import the standard-error pipe handle for the stderr reader type.
use std::process::ChildStderr;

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
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::missing_program_sentence;

/// Import the shared stream reader and answer types.
/// What:
///     `ReaderProgress` records whether a reader waits on its pipe,
///     and `StreamedStderr` and `StreamingAnswer` carry the call's stream answers.
///     Their sibling is `StdoutStream`,
///     which the shared pump answers from its standard-output reader.
/// Why:
///     Beam's reader parses its end marker through `StreamedStderr`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwardBeamStderr } from './backend/beam/beam-stream-stderr.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    ReaderProgress,
    StreamedStderr,
    StreamingAnswer,
};

/// Start one streaming program call and answer its streams and status.
/// What:
///     `pub(crate) fn run_streaming` starts `executable` with `leading` and `args`,
///     gives it no standard input,
///     forwards standard output bytes unchanged,
///     reads standard error through `read_stderr`,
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
pub(crate) fn run_streaming_with_first_output(
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    read_stderr: fn(ChildStderr, &ReaderProgress) -> StreamedStderr,
    on_first_output: Option<&mut dyn FnMut()>,
) -> Result<StreamingAnswer, String> {
    // What: the started child with both output pipes, or this call's failure sentence.
    // Why:  a missing program gets today's two-line sentence and any other start failure its own reason.
    let child = match start_streaming_program(executable, leading, args, Option::None) {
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
    // What: the answer shared by every spawning caller.
    // Why:  Beam and Podman read only its status, deadline flag and both tails.
    let answer: StreamedProgramAnswer = stream_started_program(StartedProgram {
        child,
        input: Option::None,
        deadline_ms: Some(deadline_ms),
        quiet_wait_ms: Option::None,
        abort: Option::None,
        on_first_output,
        stdout: StdoutSink::Forward,
        stderr: StderrSink::Parsed(read_stderr),
    });
    if let Some(message) = answer.wait_failure {
        return Err(message);
    }
    // What: the streaming answer the caller reads.
    // Why:  one struct carries the status and both tails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, timedOut, sawCommandEndMarker: stderr.saw_marker, stderrAfterCommandEnd: stderr.after_marker, stderrTail: stderr.tail, stdoutTail: stdout.tail, stdoutWriteError: stdout.write_error };
    // ```
    return Ok(StreamingAnswer {
        status: answer.status,
        timed_out: answer.timed_out,
        saw_command_end_marker: answer.stderr.saw_marker,
        stderr_after_command_end: answer.stderr.after_marker,
        stderr_tail: answer.stderr.tail,
        stdout_tail: answer.stdout.tail,
        stdout_write_error: answer.stdout.write_error,
    });
}

/// Start one streaming program call and answer its streams and status.
/// What:
///     `pub(crate) fn run_streaming` calls `run_streaming_with_first_output`
///     without a first-output place.
///     Its sibling is `run_streaming_with_first_output`.
/// Why:
///     Podman's exec and Beam's plain exec need no first-output signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnSending({ executable, leading, remedy, args, deadlineMs, readStderr }): Promise<StreamingAnswer> { ... }
/// ```
pub(crate) fn run_streaming(
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    read_stderr: fn(ChildStderr, &ReaderProgress) -> StreamedStderr,
) -> Result<StreamingAnswer, String> {
    return run_streaming_with_first_output(
        executable,
        leading,
        remedy,
        args,
        deadline_ms,
        read_stderr,
        Option::None,
    );
}
