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
    start_streaming_program_for,
    start_streaming_program_with_stdin_file_for,
    stream_started_program,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     A streamed program starts with the caller's environment and writes to the caller's streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the reference-counted reader that a reader thread owns.
/// What:
///     `Arc` shares one standard-error reader between the start call and its reader thread.
///     Its sibling `Box` owns its value in one place only.
/// Why:
///     A reader that writes to who asked's streams is a closure carried into the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS functions already capture their environment.
/// ```
use std::sync::Arc;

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

/// Import the open file type of a call's standard input.
/// What:
///     `File` owns one open file passed to the started program as its standard input.
///     Its sibling `Stdio` names a pipe or the null device instead.
/// Why:
///     A caller's own standard input reaches its command as one open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Start one streaming program call for who asked.
/// What:
///     `run_streaming_for` starts the program with the caller's environment and working folder,
///     gives it no standard input,
///     forwards standard output bytes to the caller's output and reads its error through `read_stderr`,
///     stops it at the deadline or when the standard-output reader is gone,
///     and answers the bounded tails and status.
///     `on_first_output` is called once when the first byte of output arrives,
///     and `Option::None` asks for no such call.
///     Its sibling is the shared runner's `run_with`,
///     which captures both streams to their end.
/// Why:
///     Two commands in one server stream to their own outputs with their own environments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStreamingFor(who, executable, leading, remedy, args, deadlineMs, readStderr, onFirstOutput) { ... }
/// ```
pub(crate) fn run_streaming_for<F>(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    read_stderr: F,
    on_first_output: Option<&mut dyn FnMut()>,
) -> Result<StreamingAnswer, String>
where
    F: Fn(ChildStderr, &ReaderProgress) -> StreamedStderr + Send + Sync + 'static,
{
    return run_streaming_child_for(
        who,
        executable,
        leading,
        remedy,
        args,
        deadline_ms,
        Option::None,
        false,
        read_stderr,
        on_first_output,
    );
}

/// Start one streaming call whose child reads the caller's open input file.
/// What:
///     `run_streaming_with_stdin_file_for` gives the child `stdin_file` as its standard input,
///     forwards both streams to who asked as they arrive,
///     stops the child when who asked is asked to end,
///     and answers the status and tails.
///     Its sibling `run_streaming_for` writes no input and watches no ending.
/// Why:
///     A command forwarding its caller's input hands that open file to the child
///     and stops the child when the caller asks to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStreamingWithStdinFileFor(who, executable, leading, remedy, args, deadlineMs, stdinFile, readStderr) { ... }
/// ```
pub(crate) fn run_streaming_with_stdin_file_for<F>(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    stdin_file: File,
    read_stderr: F,
) -> Result<StreamingAnswer, String>
where
    F: Fn(ChildStderr, &ReaderProgress) -> StreamedStderr + Send + Sync + 'static,
{
    return run_streaming_child_for(
        who,
        executable,
        leading,
        remedy,
        args,
        deadline_ms,
        Some(stdin_file),
        true,
        read_stderr,
        Option::None,
    );
}

/// Run one streaming child with optional input file and ending watch.
/// What:
///     `run_streaming_child_for` starts the program,
/// pumps its streams and answers its tails.
/// Why:
///     Both streaming entry points share one start,
/// one pump and one answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStreamingChildFor(who, executable, leading, remedy, args, deadlineMs, stdinFile, watchEnding, readStderr, onFirstOutput) { ... }
/// ```
fn run_streaming_child_for<F>(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    remedy: &str,
    args: &[String],
    deadline_ms: u64,
    stdin_file: Option<File>,
    watch_ending: bool,
    read_stderr: F,
    on_first_output: Option<&mut dyn FnMut()>,
) -> Result<StreamingAnswer, String>
where
    F: Fn(ChildStderr, &ReaderProgress) -> StreamedStderr + Send + Sync + 'static,
{
    // What: the started child with both output pipes, or this call's failure sentence.
    // Why:  a missing program gets today's two-line sentence and any other start failure its own reason.
    let started = match stdin_file {
        // The child reads the caller's open input file.
        Some(file) => streaming_a_started_program::start_streaming_program_with_stdin_file_for(
            who, executable, leading, args, file,
        ),
        // The child writes no input and reads none.
        None => streaming_a_started_program::start_streaming_program_for(
            who,
            executable,
            leading,
            args,
            Option::None,
        ),
    };
    // What: the started child, or its start failure.
    // Why:  a missing program gets today's two-line sentence and another failure its reason.
    let child = match started {
        // The program started; its pipes and process number are ready to read and wait on.
        Ok(child) => child,
        // The program could not start.
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(missing_program_sentence(executable, remedy));
            }
            return Err(format!("{error}"));
        }
    };
    // What: whether who asked wishes the command to end.
    // Why:  the pump asks this on every poll and ends the child's tree when it turns true.
    let mut asked_to_end = || return who.asked_to_end();
    // What: the caller's ending wish as the pump's abort question, when this call watches it.
    // Why:  a call without an ending watch runs to its own end.
    let abort: Option<&mut dyn FnMut() -> bool> = if watch_ending {
        Some(&mut asked_to_end)
    } else {
        Option::None
    };
    // What: the answer shared by every spawning caller.
    // Why:  Beam and Podman read only its status, deadline flag and both tails.
    let answer: StreamedProgramAnswer = stream_started_program(StartedProgram {
        child,
        input: Option::None,
        deadline_ms: Some(deadline_ms),
        quiet_wait_ms: Option::None,
        abort,
        on_first_output,
        stdout: StdoutSink::ForwardTo(who.clone()),
        stderr: StderrSink::Parsed(Arc::new(read_stderr)),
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
