//! What:
//!     Forwards the streams of one streaming Beam exec,
//!     strips the guest script's end marker from standard error,
//!     and keeps a bounded tail of each stream for the messages at the end.
//! Why:
//!     Command bytes reach the caller as they arrive,
//!     including bytes that are not valid UTF-8,
//!     while Beam's own client lines stay apart from the command's output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/beam-stream-stderr.ts and beam-client-end.ts
//! ```

/// Import the stream reader and writer traits.
/// What:
///     `Read::read` fills a byte buffer from one pipe,
///     and `Write::write_all` writes bytes to a stream.
///     Their siblings `BufRead` and `fmt::Write` read lines and write text.
/// Why:
///     Each stream is read byte for byte and forwarded unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node readable streams deliver Buffer chunks and writable streams take them.
/// ```
use std::io::{
    ErrorKind,
    Read,
    Write,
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

/// Sentinel the streaming wrapper prints on standard error after the guest script ends,
/// copied from `BEAM_STREAM_END_MARKER` in `package/mvm/cli/src/backend/beam/beam-client-end.ts:31`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_STREAM_END_MARKER = '__MVM_BEAM_STREAM_END_5c2f0a__';
/// ```
pub(crate) const BEAM_STREAM_END_MARKER: &str = "__MVM_BEAM_STREAM_END_5c2f0a__";

/// Bytes of the end marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = Buffer.from(BEAM_STREAM_END_MARKER, 'utf8');
/// ```
const BEAM_STREAM_END_MARKER_BYTES: &[u8] = BEAM_STREAM_END_MARKER.as_bytes();

/// Characters of streamed standard error kept to recognise Beam's refusals,
/// copied from `STREAMED_STDERR_TAIL_CHARS` in `package/mvm/cli/src/backend/beam/beam-stream-stderr.ts:22`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STREAMED_STDERR_TAIL_CHARS = 16_384;
/// ```
const STREAMED_STDERR_TAIL_CHARS: usize = 16_384;

/// Bytes held back while a possible Beam refusal is checked,
/// and the bound of each stream's kept tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_BACK_BYTES = 16_384;
/// ```
const HELD_BACK_BYTES: usize = 16_384;

/// Characters of preceding standard error that can complete a split output-too-large phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DETECTION_TAIL_CHARS = 256;
/// ```
const DETECTION_TAIL_CHARS: usize = 256;

/// Bytes one pipe read asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHUNK_BYTES = 8_192;
/// ```
const READ_CHUNK_BYTES: usize = 8_192;

/// What one filtered stderr stream answered.
/// What:
///     `saw_marker` says the end marker arrived,
///     `after_marker` holds text after the last marker,
///     and `tail` holds the bounded end of standard error.
///     Its sibling is the std tail of standard output.
/// Why:
///     The caller tells a gone machine from a command's own output from these fields.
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
///     The caller sizes the timeout message from the tail,
///     ends Beam when the reader is gone,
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
        return match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
    }

    /// Mark that this reader is about to wait on its pipe.
    fn begin_read(&self) {
        let mut state = self.state();
        state.waiting = true;
        state.since = Some(Instant::now());
    }

    /// Mark that this reader's read call has answered.
    fn end_read(&self) {
        let mut state = self.state();
        state.waiting = false;
        state.since = None;
    }

    /// Whether this reader has been waiting on its pipe for at least `bound`.
    pub(crate) fn stalled_for(
        &self,
        bound: Duration,
    ) -> bool {
        let state = self.state();
        let Some(since) = state.since else {
            return false;
        };
        return state.waiting && since.elapsed() >= bound;
    }
}

/// Build the stderr filter state one streaming call starts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { pending: Buffer.alloc(0), sawCommandEndMarker: false, stderrAfterCommandEnd: '', stderrTail: '', heldBack: Buffer.alloc(0), suppress: false };
/// ```
#[derive(Default)]
struct StderrFilter {
    /// Bytes held before this chunk arrived.
    pending: Vec<u8>,
    /// The tail kept for gone and output-size messages.
    tail: String,
    /// The short tail that completes a split output-too-large phrase.
    detection_tail: String,
    /// Whether the guest script's end marker has arrived.
    saw_marker: bool,
    /// Text after the last end marker.
    after_marker: String,
    /// Whether a Beam output-too-large refusal was seen,
    /// so later bytes wait for a marker.
    suppress_forwarding: bool,
    /// Whether more than the held bound proved the text was the command's own.
    refusal_check_ended: bool,
    /// Bytes held while a possible refusal awaits the marker.
    held_back: Vec<u8>,
}

/// Find one byte run inside another.
/// What:
///     `fn find_bytes` answers the first byte index where a whole needle stands,
///     or nothing.
///     Its sibling is `str::find`,
///     which works on UTF-8 text only.
/// Why:
///     The end marker must be removed from arbitrary bytes without decoding them first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = pending.indexOf(marker);
/// ```
fn find_bytes(
    haystack: &[u8],
    needle: &[u8],
) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let mut start: usize = 0;
    while start + needle.len() <= haystack.len() {
        let mut offset: usize = 0;
        while offset < needle.len() && haystack[start + offset] == needle[offset] {
            offset += 1;
        }
        if offset == needle.len() {
            return Some(start);
        }
        start += 1;
    }
    return None;
}

/// Count the longest end of pending bytes that could start the marker.
/// What:
///     `fn marker_prefix_hold` answers the length of the longest suffix that equals a prefix of the end marker,
///     shorter than the whole marker.
///     Its sibling is `find_bytes`,
///     which finds a whole marker.
/// Why:
///     Only bytes that could begin a split marker are held back,
///     so a short line arrives at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = longestMarkerPrefixSuffix(pending);
/// ```
fn marker_prefix_hold(pending: &[u8]) -> usize {
    let mut length: usize = pending.len().min(BEAM_STREAM_END_MARKER_BYTES.len() - 1);
    while length > 0 {
        let start: usize = pending.len() - length;
        if pending[start..] == BEAM_STREAM_END_MARKER_BYTES[..length] {
            return length;
        }
        length -= 1;
    }
    return 0;
}

/// Collapse every run of whitespace in a lower-cased answer to one space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withSingleSpaces(text: string): string { ... }
/// ```
fn with_single_spaces(text: &str) -> String {
    let mut output = String::new();
    let mut in_whitespace: bool = false;
    for character in text.to_lowercase().chars() {
        if character.is_whitespace() {
            if !in_whitespace {
                output.push(' ');
                in_whitespace = true;
            }
            continue;
        }
        output.push(character);
        in_whitespace = false;
    }
    return output;
}

/// Whether Beam's client refused an answer larger than its message ceiling.
/// What:
///     `pub(crate) fn is_beam_output_too_large` collapses whitespace in the lower-cased text,
///     and requires both words of today's refusal.
///     Its sibling is today's `isBeamOutputTooLarge`.
/// Why:
///     The refusal may wrap at any space,
///     and its message must name the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTPUT_TOO_LARGE_WORDS = ['resourceexhausted', 'received message larger than max'];
/// const isBeamOutputTooLarge = (text) => OUTPUT_TOO_LARGE_WORDS.every((word) => withSingleSpaces(text.toLowerCase()).includes(word));
/// ```
pub(crate) fn is_beam_output_too_large(text: &str) -> bool {
    let normalized: String = with_single_spaces(text);
    return normalized.contains("resourceexhausted")
        && normalized.contains("received message larger than max");
}

/// Keep the last `limit` characters of a text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepTail = (text, added, limit) => (text + added).slice(-limit);
/// ```
fn append_and_keep_tail(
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
fn write_stderr_bytes(bytes: &[u8]) {
    let mut error_stream = std::io::stderr().lock();
    let _ = error_stream.write_all(bytes);
    let _ = error_stream.flush();
}

/// Write forwarded bytes and update the filter's recorded text.
/// What:
///     `StderrFilter::emit` appends bytes to the bounded tails,
///     holds bytes back once a possible Beam refusal is seen,
///     prints held bytes when the marker arrives,
///     and writes other bytes to standard error and flushes them.
/// Why:
///     Command bytes reach the caller as they arrive while client diagnostics stay out of that stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emit(bytes: Buffer): void { if (bytes.length === 0) return; ... target.write(bytes); }
/// ```
impl StderrFilter {
    /// Write held-back bytes to standard error now.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function flushHeld(): void { target.write(held); held = Buffer.alloc(0); }
    /// ```
    fn flush_held_back(&mut self) {
        if !self.held_back.is_empty() {
            write_stderr_bytes(self.held_back.as_slice());
            self.held_back.clear();
        }
    }

    /// Emit one run of bytes that carried no end marker.
    fn emit(
        &mut self,
        bytes: &[u8],
    ) {
        if bytes.is_empty() {
            return;
        }
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        append_and_keep_tail(&mut self.tail, text.as_str(), STREAMED_STDERR_TAIL_CHARS);
        if self.saw_marker {
            append_and_keep_tail(
                &mut self.after_marker,
                text.as_str(),
                STREAMED_STDERR_TAIL_CHARS,
            );
            return;
        }
        if !self.refusal_check_ended {
            let mut detection: String = self.detection_tail.clone();
            detection.push_str(text.as_str());
            if is_beam_output_too_large(detection.as_str()) {
                self.suppress_forwarding = true;
            }
            append_and_keep_tail(&mut detection, "", DETECTION_TAIL_CHARS);
            self.detection_tail = detection;
        }
        if self.suppress_forwarding {
            if self.held_back.len() + bytes.len() <= HELD_BACK_BYTES {
                self.held_back.extend_from_slice(bytes);
                return;
            }
            self.suppress_forwarding = false;
            self.refusal_check_ended = true;
            let mut to_print: Vec<u8> = std::mem::take(&mut self.held_back);
            to_print.extend_from_slice(bytes);
            write_stderr_bytes(to_print.as_slice());
            return;
        }
        // What: standard error's locked handle,
        //       written and flushed now.
        // Why:  a held buffer would hide a first line until the command ends.
        write_stderr_bytes(bytes);
    }

    /// Remove markers from pending bytes,
    /// emit visible bytes,
    /// and hold only a possible marker prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function filterBytes({ chunk, final }): void { ... }
    /// ```
    fn filter_bytes(
        &mut self,
        final_chunk: bool,
    ) {
        if final_chunk {
            let remaining: Vec<u8> = std::mem::take(&mut self.pending);
            self.emit(remaining.as_slice());
            return;
        }
        loop {
            let Some(at) = find_bytes(self.pending.as_slice(), BEAM_STREAM_END_MARKER_BYTES) else {
                break;
            };
            let before: Vec<u8> = self.pending[..at].to_vec();
            self.emit(before.as_slice());
            self.saw_marker = true;
            self.after_marker.clear();
            self.flush_held_back();
            self.pending
                .drain(..at + BEAM_STREAM_END_MARKER_BYTES.len());
        }
        let held: usize = marker_prefix_hold(self.pending.as_slice());
        let emit_length: usize = self.pending.len() - held;
        if emit_length > 0 {
            let visible: Vec<u8> = self.pending[..emit_length].to_vec();
            self.emit(visible.as_slice());
            self.pending.drain(..emit_length);
        }
    }
}

/// Read standard error to its end,
/// filtering markers and forwarding visible bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forwardBeamStderr({ stream, streams, target }): void { ... }
/// ```
pub(crate) fn stream_stderr(
    mut pipe: impl Read,
    progress: &ReaderProgress,
) -> StreamedStderr {
    let mut filter = StderrFilter::default();
    let mut buffer = [0u8; READ_CHUNK_BYTES];
    loop {
        progress.begin_read();
        let read_result = pipe.read(buffer.as_mut_slice());
        progress.end_read();
        let count: usize = match read_result {
            Ok(0) => break,
            Ok(found) => found,
            Err(_) => break,
        };
        filter.pending.extend_from_slice(&buffer[..count]);
        filter.filter_bytes(false);
    }
    filter.filter_bytes(true);
    return StreamedStderr {
        saw_marker: filter.saw_marker,
        after_marker: filter.after_marker,
        tail: filter.tail,
    };
}

/// Read standard output to its end,
/// forwarding every byte and keeping only a bounded tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stream.on('data', (chunk) => target.write(chunk));
/// ```
pub(crate) fn stream_stdout(
    mut pipe: impl Read,
    progress: &ReaderProgress,
) -> StdoutStream {
    let mut result = StdoutStream::default();
    let mut buffer = [0u8; READ_CHUNK_BYTES];
    loop {
        progress.begin_read();
        let read_result = pipe.read(buffer.as_mut_slice());
        progress.end_read();
        let count: usize = match read_result {
            Ok(0) => break,
            Ok(found) => found,
            Err(_) => break,
        };
        let chunk: &[u8] = &buffer[..count];
        let text: String = String::from_utf8_lossy(chunk).into_owned();
        append_and_keep_tail(&mut result.tail, text.as_str(), STREAMED_STDERR_TAIL_CHARS);
        // What: standard output's locked handle,
        //       written and flushed now.
        // Why:  a first line must reach the person before later lines exist.
        let mut output_stream = std::io::stdout().lock();
        let write_result = output_stream.write_all(chunk);
        let flush_result = output_stream.flush();
        let write_failure: Option<std::io::Error> = match write_result {
            Ok(()) => flush_result.err(),
            Err(error) => Some(error),
        };
        if let Some(error) = write_failure {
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
