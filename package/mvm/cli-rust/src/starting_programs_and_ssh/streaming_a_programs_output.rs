//! What:
//!     Forwards a program's output streams to the caller as bytes arrive,
//!     keeps a bounded tail of each stream for the messages at the end,
//!     and holds the shared answer types of one streaming call.
//! Why:
//!     Beam's and Podman's `exec` both show a command's output while it runs,
//!     give its bytes to the caller unchanged,
//!     and word their deadline messages from the tails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/beam-stream-stderr.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's standard output and standard error destinations.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     A streamed command forwards bytes to the streams of the caller it serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the stream reader and writer traits,
/// and the error kind that names a closed output reader.
/// What:
///     `Read::read` fills a byte buffer from one pipe,
///     `Write::write_all` writes bytes to a stream,
///     and `ErrorKind::BrokenPipe` names a caller that stopped reading.
///     Their siblings `BufRead` and `fmt::Write` read lines and write text.
/// Why:
///     Each stream is read byte for byte and forwarded unchanged,
///     and a broken output pipe is told from another write failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node readable streams deliver Buffer chunks and writable streams take them.
/// ```
use std::io::{
    ErrorKind,
    Read,
};

/// Import the started program's two output pipe handles.
/// What:
///     `ChildStdout` is the program's standard-output pipe,
///     and `ChildStderr` is its standard-error pipe.
///     Their sibling `Child` is the still-running process that owns them.
/// Why:
///     Each reader thread owns one pipe handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child.stdout and child.stderr are readable streams.
/// ```
use std::process::{
    ChildStderr,
    ChildStdout,
};

/// Import the lock that records whether a reader waits on its pipe.
/// What:
///     `Mutex` gives one shared record between the waiting main thread and each reader thread.
///     Its sibling `RwLock` allows many readers and one writer.
/// Why:
///     The main thread gives up only while a reader waits on its pipe,
///     not while it writes forwarded bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one object read and written on one thread.
/// ```
use std::sync::Mutex;

/// Import the clock that times a reader's wait on its pipe.
/// What:
///     `Instant` measures elapsed time,
///     and `Duration` names the bound.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     Only a wait on the pipe that passes the bound ends the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Characters of streamed standard error kept to recognise a program's refusals,
/// copied from `STREAMED_STDERR_TAIL_CHARS` in `package/mvm/cli/src/backend/beam/beam-stream-stderr.ts:22`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAMED_STDERR_TAIL_CHARS = 16_384;
/// ```
pub(crate) const STREAMED_STDERR_TAIL_CHARS: usize = 16_384;

/// Bytes one pipe read asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHUNK_BYTES = 8_192;
/// ```
pub(crate) const READ_CHUNK_BYTES: usize = 8_192;

/// What one streamed stderr reading answered.
/// What:
///     `saw_marker` says Beam's end marker arrived,
///     `after_marker` holds text after the last marker,
///     and `tail` holds the bounded end of standard error.
///     Its sibling is the tail of standard output.
/// Why:
///     Beam tells a gone machine from a command's own output from the marker fields,
///     and both callers word a deadline message from the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamStreams = { sawCommandEndMarker: boolean; stderrAfterCommandEnd: string; stderrTail: string };
/// ```
#[derive(Default)]
pub(crate) struct StreamedStderr {
    /// Whether the guest script's end marker arrived.
    pub(crate) saw_marker: bool,
    /// Text after the last end marker.
    pub(crate) after_marker: String,
    /// The bounded end of standard error without markers.
    pub(crate) tail: String,
}

/// What streamed standard output answered.
/// What:
///     `tail` holds its bounded end,
///     `broken` says its reader is gone,
///     and `write_error` names another failed write's reason.
///     Its sibling is the filtered stderr stream.
/// Why:
///     The caller sizes a timeout message from the tail,
///     ends the program when the reader is gone,
///     and says another write failure in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StdoutStream = { tail: string; broken: boolean; writeError?: string };
/// ```
#[derive(Default)]
pub(crate) struct StdoutStream {
    /// The bounded end of standard output.
    pub(crate) tail: String,
    /// Whether a write failed because the standard-output reader went away.
    pub(crate) broken: bool,
    /// Another write failure's reason,
    /// or nothing when writes succeeded.
    pub(crate) write_error: Option<String>,
}

/// What one streaming call answered.
/// What:
///     `status` is the program's exit status,
///     `timed_out` says the deadline ended it,
///     the marker fields keep the stderr text after Beam's guest script end marker,
///     the tails keep bounded ends of each stream,
///     and `stdout_write_error` names another failed standard-output write's reason.
///     Its sibling is the shared runner's `ProgramAnswer`,
///     which captures text only.
/// Why:
///     The caller decides gone machine,
///     output size,
///     timeout and exit from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamingAnswer = { status?: number; timedOut: boolean; sawCommandEndMarker: boolean; stderrAfterCommandEnd: string; stderrTail: string; stdoutTail: string; stdoutWriteError?: string };
/// ```
pub(crate) struct StreamingAnswer {
    /// Exit status,
    /// or nothing when a signal or the deadline ended the program.
    pub(crate) status: Option<i32>,
    /// Whether the deadline ended the program.
    pub(crate) timed_out: bool,
    /// Whether the guest script's end marker arrived on standard error.
    pub(crate) saw_command_end_marker: bool,
    /// Standard error after the last end marker,
    /// or empty before one arrives.
    pub(crate) stderr_after_command_end: String,
    /// The bounded end of standard error.
    pub(crate) stderr_tail: String,
    /// The bounded end of standard output.
    pub(crate) stdout_tail: String,
    /// Another failed standard-output write's reason,
    /// or nothing when writes succeeded.
    pub(crate) stdout_write_error: Option<String>,
}

/// Whether one reader is waiting on its pipe and since when.
/// What:
///     `waiting` is true only while a read call waits on the pipe,
///     and `since` is the moment that wait began.
///     Its sibling is the reader's result channel.
/// Why:
///     Writes to the caller's streams and arriving bytes do not count as waiting for the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReaderProgressState = { waiting: boolean; since: number };
/// ```
#[derive(Default)]
struct ReaderProgressState {
    /// Whether the reader is blocked in a read call.
    waiting: bool,
    /// When the current read call began.
    since: Option<Instant>,
    /// Whether the reader has read any byte so far.
    read_bytes: bool,
}

/// Shared record of one reader's wait on its pipe.
/// What:
///     `ReaderProgress` holds the locked state of one reader thread.
///     Its sibling is the channel that carries the reader's result.
/// Why:
///     The main thread checks whether a reader has waited on its pipe past the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const progress = { waiting: false, since: 0 };
/// ```
#[derive(Default)]
pub(crate) struct ReaderProgress {
    /// The locked wait record.
    state: Mutex<ReaderProgressState>,
}

/// Build one reader's shared wait record.
impl ReaderProgress {
    /// Borrow the locked wait record,
    /// even after another thread panicked.
    fn state(&self) -> std::sync::MutexGuard<'_, ReaderProgressState> {
        // What: the lock's guard, or the record inside a lock another thread poisoned.
        // Why:  a panicked reader thread must not turn the wait into a second panic.
        return match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
    }

    /// Mark that this reader is about to wait on its pipe.
    pub(crate) fn begin_read(&self) {
        // What: the locked wait record.
        // Why:  the main thread reads the same record while the read blocks.
        let mut state = self.state();
        state.waiting = true;
        // What: `Some(Instant::now())` records the moment the read began.
        // Why:  the bound counts from this moment.
        state.since = Some(Instant::now());
    }

    /// Mark that this reader has read bytes from its pipe.
    /// What:
    ///     `pub(crate) fn note_bytes` sets the reader's read-bytes mark.
    ///     Its sibling is `end_read`,
    ///     which only clears the wait.
    /// Why:
    ///     The pump hears the first output of a streaming call while it runs,
    ///     not only at its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// progress.sawOutput = true;
    /// ```
    pub(crate) fn note_bytes(&self) {
        // What: the locked wait record.
        // Why:  the pump reads the same record while the reader runs.
        let mut state = self.state();
        state.read_bytes = true;
    }

    /// Whether this reader has read any byte so far.
    /// What:
    ///     `pub(crate) fn saw_bytes` answers the reader's read-bytes mark.
    ///     Its sibling is `stalled_for`,
    ///     which reads the wait half of the same record.
    /// Why:
    ///     The pump calls a caller's first-output place once,
    /// when output first stands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// progress.sawOutput
    /// ```
    pub(crate) fn saw_bytes(&self) -> bool {
        // What: the locked wait record.
        // Why:  the mark stands beside the wait the pump already reads.
        let state = self.state();
        return state.read_bytes;
    }

    /// Mark that this reader's read call has answered.
    pub(crate) fn end_read(&self) {
        let mut state = self.state();
        state.waiting = false;
        // What: `None` clears the moment a read was waiting.
        // Why:  a reader that writes forwarded bytes is not waiting on its pipe.
        state.since = None;
    }

    /// Whether this reader has been waiting on its pipe for at least `bound`.
    pub(crate) fn stalled_for(
        &self,
        bound: Duration,
    ) -> bool {
        let state = self.state();
        // What: the moment the current read began, or nothing when no read waits.
        // Why:  `?` would leave the function early, so this `let ... else` answers false instead.
        let Some(since) = state.since else {
            return false;
        };
        return state.waiting && since.elapsed() >= bound;
    }
}

/// Keep the last `limit` characters of a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepTail = (text, added, limit) => (text + added).slice(-limit);
/// ```
pub(crate) fn append_and_keep_tail(
    existing: &mut String,
    added: &str,
    limit: usize,
) {
    existing.push_str(added);
    let characters: usize = existing.chars().count();
    if characters <= limit {
        return;
    }
    // What: drop the first `characters - limit` characters at a whole-character boundary.
    // Why:  the tail keeps whole characters,
    //       never half of one.
    let skip: usize = characters - limit;
    if let Some((byte_index, _character)) = existing.char_indices().nth(skip) {
        existing.drain(..byte_index);
    }
}

/// Write one run of bytes to standard error and flush it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStderrBytes(bytes: Buffer): void { target.write(bytes); }
/// ```
pub(crate) fn write_stderr_bytes(bytes: &[u8]) {
    return write_stderr_bytes_for(&WhoAsked::of_this_process(), bytes);
}

/// Write one run of bytes to standard error of who asked and flush it.
/// What:
///     `write_stderr_bytes_for` writes the bytes to the caller's error stream and ignores a failure.
///     Its sibling `write_stderr_bytes` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server forward errors to their own rooms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStderrBytesFor(who, bytes) { who.error.write(bytes); }
/// ```
pub(crate) fn write_stderr_bytes_for(
    who: &WhoAsked,
    bytes: &[u8],
) {
    let _ = who.write_error(bytes);
}

/// Build today's one-line refusal for a standard-output write that failed.
/// What:
///     `pub(crate) fn standard_output_write_message(reason: &str) -> String` answers
///     `cannot write standard output: <reason>`,
///     the message both streaming exec answers print.
///     Its sibling is `refused`,
///     which adds `mvm: ` and exit status one.
/// Why:
///     Beam's and Podman's exec word a failed write of the caller's output the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = `cannot write standard output: ${reason}`;
/// ```
pub(crate) fn standard_output_write_message(reason: &str) -> String {
    // What: the sentence naming the operating system's reason.
    // Why:  the caller prints it with status one.
    return format!("cannot write standard output: {reason}");
}

/// Read one chunk from a pipe while recording whether the read waits on it.
/// What:
///     `pub(crate) fn read_pipe_chunk` fills `buffer` and answers the bytes read,
///     or zero at the pipe's end or on a read failure.
///     Its sibling is a blocking `read` call that never records its wait.
/// Why:
///     Every stream reader shares the same wait record so a stuck pipe can be given up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPipeChunk(stream, buffer, progress) { progress.beginRead(); const n = stream.read(buffer); progress.endRead(); return n; }
/// ```
pub(crate) fn read_pipe_chunk<R: Read>(
    pipe: &mut R,
    buffer: &mut [u8],
    progress: &ReaderProgress,
) -> usize {
    progress.begin_read();
    let read_result = pipe.read(buffer);
    progress.end_read();
    return match read_result {
        Ok(0) => 0,
        Ok(found) => {
            // What: the reader's read-bytes mark, set for this chunk.
            // Why:  a first chunk wakes the pump's first-output place at once.
            progress.note_bytes();
            return found;
        }
        Err(_error) => 0,
    };
}

/// Read standard output to its end,
/// forwarding every byte to the caller's output and keeping only a bounded tail.
/// What:
///     `stream_stdout_for` writes every chunk to who asked's output and answers the failed write.
///     Its sibling is the line sink that hands completed lines to a callback.
/// Why:
///     Two commands in one server forward their output to their own rooms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function streamStdoutFor(who, pipe, progress) { ... }
/// ```
pub(crate) fn stream_stdout_for(
    who: &WhoAsked,
    mut pipe: ChildStdout,
    progress: &ReaderProgress,
) -> StdoutStream {
    // What: the answer with an empty tail and no failed write yet.
    // Why:  each read extends it until the pipe closes.
    let mut result = StdoutStream::default();
    let mut buffer = [0u8; READ_CHUNK_BYTES];
    loop {
        let count: usize = read_pipe_chunk(&mut pipe, buffer.as_mut_slice(), progress);
        if count == 0 {
            break;
        }
        let chunk: &[u8] = &buffer[..count];
        let text: String = String::from_utf8_lossy(chunk).into_owned();
        append_and_keep_tail(&mut result.tail, text.as_str(), STREAMED_STDERR_TAIL_CHARS);
        // What: the write's result, including the flush after every chunk.
        // Why:  a first line must reach the person before later lines exist.
        let write_result = who.write_output(chunk);
        // What: the failed write, when this chunk failed to reach the caller.
        // Why:  the caller stops the program and words the failure.
        if let Err(error) = write_result {
            if error.kind() == ErrorKind::BrokenPipe {
                result.broken = true;
            } else {
                result.write_error = Some(error.to_string());
            }
            return result;
        }
    }
    return result;
}

/// Read standard error to its end,
/// forwarding every byte to the error stream of who asked and keeping only a bounded tail.
/// What:
///     `stream_stderr_plain_for` writes every chunk to the caller's error stream.
/// Why:
///     Two commands in one server forward their errors to their own rooms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function streamStderrPlainFor(who, pipe, progress) { ... }
/// ```
pub(crate) fn stream_stderr_plain_for(
    who: &WhoAsked,
    mut pipe: ChildStderr,
    progress: &ReaderProgress,
) -> StreamedStderr {
    // What: the answer with an empty tail and no marker seen.
    // Why:  each read extends it until the pipe closes.
    let mut result = StreamedStderr::default();
    let mut buffer = [0u8; READ_CHUNK_BYTES];
    loop {
        let count: usize = read_pipe_chunk(&mut pipe, buffer.as_mut_slice(), progress);
        if count == 0 {
            break;
        }
        let chunk: &[u8] = &buffer[..count];
        let text: String = String::from_utf8_lossy(chunk).into_owned();
        append_and_keep_tail(&mut result.tail, text.as_str(), STREAMED_STDERR_TAIL_CHARS);
        write_stderr_bytes_for(who, chunk);
    }
    return result;
}
