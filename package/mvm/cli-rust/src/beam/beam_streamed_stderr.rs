//! What:
//!     Strips the guest script's end marker from one streaming Beam exec's standard error,
//!     forwards the rest of its bytes to the caller,
//!     and keeps text after the marker apart from the command's own output.
//! Why:
//!     Beam's own client lines stay apart from the command's output,
//!     and a command printing Beam's output-too-large words itself is not refused.
//!     Standard-output forwarding and the shared tail helpers stand in `streaming_a_programs_output.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/beam-stream-stderr.ts and beam-client-end.ts
//! ```

/// Import the stream reader trait.
/// What:
///     `Read::read` fills a byte buffer from one pipe.
///     Its sibling `BufRead` reads whole lines as text.
/// Why:
///     Standard error is read byte for byte before its marker is searched for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node readable streams deliver Buffer chunks.
/// ```
use std::io::Read;

/// Import the standard-error pipe handle.
/// What:
///     `ChildStderr` is the started program's standard-error pipe.
///     Its sibling `ChildStdout` is its standard-output pipe,
///     which the shared reader drains.
/// Why:
///     The reader thread owns the stderr pipe and hands it to this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child.stderr is a readable stream.
/// ```
use std::process::ChildStderr;

/// Import the shared streaming byte-forwarding helpers and result types.
/// What:
///     `ReaderProgress` records whether a reader waits on its pipe,
///     `StreamedStderr` holds the marker fields and bounded tail,
///     `append_and_keep_tail` bounds a text tail,
///     `write_stderr_bytes` writes and flushes forwarded bytes,
///     `READ_CHUNK_BYTES` sizes one pipe read,
///     and `STREAMED_STDERR_TAIL_CHARS` bounds the kept tail.
///     Their sibling is the shared runner that starts this reader beside the program.
/// Why:
///     The streaming mechanics are written once and used by Beam and Podman alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendAndKeepTail, writeStderrBytes } from './beam-stream-stderr.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    READ_CHUNK_BYTES,
    ReaderProgress,
    STREAMED_STDERR_TAIL_CHARS,
    StreamedStderr,
    append_and_keep_tail,
    write_stderr_bytes,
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

/// Bytes held back while a possible Beam refusal is checked.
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
    mut pipe: ChildStderr,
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
        // What: the reader's read-bytes mark.
        // Why:  guest standard error is output too, so its first chunk wakes
        //       the pump's first-output place.
        progress.note_bytes();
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
