//! What:
//! Unit tests of the loop that copies both streams:
//! the byte boundary of each stream's own cap,
//! which stream the answer names when one passes it,
//! a stream that ends while the other keeps writing,
//! a wait a signal cut short,
//! a wait that failed,
//! a write that failed,
//! a flush that failed,
//! and a run with only one stream piped.
//! Why:
//! The loop is the one place both streams are decided,
//! and only a unit test can hand it an input of exactly a cap,
//! one byte more on either side,
//! and a wait that says what a pipe would,
//! without building a file of megabytes or a tool that floods.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-loop-that-waits-on-both-pipes.unit.test.ts
//! describe('copyUntilACapOrAnEnd', () => { ... });
//! ```

/// Imports the loop,
/// the record one stream in flight is,
/// the wait's answer and the copy's answer.
use super::{
    Forwarding,
    InFlight,
    Ready,
    copy_until_a_cap_or_an_end,
};

/// Imports `Cursor` (a byte slice that can be read),
/// `io` for the error type and its kinds,
/// and the `Write` trait the failing writers implement.
use std::io::{
    self,
    Cursor,
    Write,
};

/// Imports `RawFd`,
/// the number the wait is given for a pipe,
/// and `Stream`,
/// the name of the stream a cut is reported with.
use std::os::unix::io::RawFd;

/// Imports the name of the stream the tests ask the answer about.
use crate::output_cap::the_two_streams_of_a_tool::Stream;

/// What:
/// `const CAP: u64 = 8;` is the cap these cases use:
/// a handful of bytes,
/// so a failure message shows the boundary itself.
/// Why:
/// A case that used the shipped 8 MiB would have to build an 8 MiB input to cross it,
/// and the rule under test is the same at eight bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAP = 8;
/// ```
const CAP: u64 = 8;

/// What:
/// `const NO_PIPE: RawFd = -1;` is the descriptor a case hands a copy of a byte slice.
/// Why:
/// A byte slice has no pipe to watch,
/// and the wait these cases pass reads no descriptor at all,
/// so the number only has to be one no pipe can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_PIPE = -1;
/// ```
const NO_PIPE: RawFd = -1;

/// What:
/// `fn both_streams_have_bytes(...) -> io::Result<Ready>` is a wait that answers that both pipes can be read.
/// Why:
/// A byte slice is always ready,
/// and this is the wait that lets the loop step both streams in its own fixed order,
/// which is exactly what the kernel's answer does when both pipes have bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bothStreamsHaveBytes = (): Ready => ({ standardOutput: true, standardError: true });
/// ```
fn both_streams_have_bytes(
    _standard_output: Option<RawFd>,
    _standard_error: Option<RawFd>,
) -> io::Result<Ready> {
    // What:     `Ok(Ready { ... })` answers both streams readable.
    // Why:      Every case below needs the loop to step both streams until one ends or passes its cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { standardOutput: true, standardError: true };
    // ```
    return Ok(Ready {
        standard_output: true,
        standard_error: true,
    });
}

/// What:
/// `fn the_wait_was_interrupted(...) -> io::Result<Ready>` is a wait a signal cut short.
/// Why:
/// A signal arrives while the loop waits on the pipes,
/// and the loop must answer it so the caller can carry it to the tool rather than swallowing the stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWaitWasInterrupted = (): Ready => { throw new InterruptedError(); };
/// ```
fn the_wait_was_interrupted(
    _standard_output: Option<RawFd>,
    _standard_error: Option<RawFd>,
) -> io::Result<Ready> {
    // What:     `Err(io::Error::from(io::ErrorKind::Interrupted))` is the kind the kernel's `EINTR` becomes.
    // Why:      The loop tells that kind apart from every other failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new InterruptedError();
    // ```
    return Err(io::Error::from(io::ErrorKind::Interrupted));
}

/// What:
/// `fn the_wait_failed(...) -> io::Result<Ready>` is a wait the system refused to answer.
/// Why:
/// A pipe that cannot be watched is a failed copy and not a complete answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWaitFailed = (): Ready => { throw new Error('the pipe broke'); };
/// ```
fn the_wait_failed(
    _standard_output: Option<RawFd>,
    _standard_error: Option<RawFd>,
) -> io::Result<Ready> {
    // What:     `Err(io::Error::other(...))` is a failure of no particular kind, which is every failure but
    // `Interrupted` for this loop.
    // Why:      The case pins that the loop answers a failed wait with the wait's own reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error('the pipe broke');
    // ```
    return Err(io::Error::other("the pipe broke"));
}

/// What:
/// `struct RefusingWriter;` is a writer that refuses every byte,
/// the shape of a caller that has closed its stream.
/// Why:
/// A caller that stops listening (`rg PATTERN | head`) must be told apart from the cap,
/// and this is that caller without a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RefusingWriter { write(): never { throw new Error('EPIPE'); } }
/// ```
struct RefusingWriter;

/// Writing anything to it fails with the error a closed pipe gives.
impl Write for RefusingWriter {
    /// What:
    /// `fn write(&mut self, _bytes: &[u8]) -> io::Result<usize>` fails every write with the closed pipe's error.
    /// Why:
    /// The loop must report a failed delivery and not a capped stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(bytes: Uint8Array): number { throw new Error('EPIPE'); }
    /// ```
    fn write(
        &mut self,
        _bytes: &[u8],
    ) -> io::Result<usize> {
        // What:     `Err(io::Error::from(io::ErrorKind::BrokenPipe))` builds the failure from the kind a closed
        // pipe reports, which is `EPIPE`.
        // Why:      The capped run tells this kind apart from every other failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('EPIPE');
        // ```
        return Err(io::Error::from(io::ErrorKind::BrokenPipe));
    }

    /// What:
    /// `fn flush(&mut self) -> io::Result<()>` succeeds,
    /// because this writer holds nothing.
    /// Why:
    /// The case is about the write,
    /// so the flush must not be the thing that fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void {}
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        // What:     `Ok(())` is the success of a flush with nothing to hand over.
        // Why:      The loop's flush step must be able to succeed after a failed write, so the answer is the write's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
/// `struct UnflushableWriter { kept: Vec<u8> }` is a writer that accepts every byte and fails to hand them over.
/// Why:
/// A full disk behaves this way:
/// the bytes go into the page cache and the failure appears when they are handed to the device,
/// so only the flush can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnflushableWriter { kept = []; write(b) { this.kept.push(b); } flush() { throw new Error('ENOSPC'); } }
/// ```
struct UnflushableWriter {
    /// What was written before the flush.
    kept: Vec<u8>,
}

/// Writing succeeds and flushing fails.
impl Write for UnflushableWriter {
    /// What:
    /// `fn write(&mut self, bytes: &[u8]) -> io::Result<usize>` keeps the bytes and reports all of them written.
    /// Why:
    /// The case must reach the flush with every byte accepted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(bytes: Uint8Array): number { this.kept.push(...bytes); return bytes.length; }
    /// ```
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<usize> {
        // What:     `self.kept.extend_from_slice(bytes)` copies the borrowed bytes onto the end of the kept list.
        // Why:      The case checks afterwards that every byte was accepted before the flush failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.kept.push(...bytes);
        // ```
        self.kept.extend_from_slice(bytes);
        // What:     `Ok(bytes.len())` reports every byte as written.
        // Why:      Only the flush may fail here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes.length;
        // ```
        return Ok(bytes.len());
    }

    /// What:
    /// `fn flush(&mut self) -> io::Result<()>` fails with a message,
    /// which is the kind `Other`.
    /// Why:
    /// A flush that fails is the only way to show a stream that did not arrive after every byte was accepted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void { throw new Error('the caller is gone'); }
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        // What:     `Err(io::Error::other(...))` is the failure variant carrying a message and the kind `Other`.
        // Why:      The loop treats every kind but `BrokenPipe` as a failed delivery, and this case needs that path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the caller is gone');
        // ```
        return Err(io::Error::other("the caller is gone"));
    }
}

/// Both streams under their caps arrive whole,
/// and the copy answers that it completed.
#[test]
fn both_streams_under_their_caps_arrive_whole_and_the_copy_is_complete() {
    // What:     Five bytes of standard output and eight of standard error, with a cap of eight on each.
    // Why:      This is the ordinary run: both streams end under their caps and neither may be touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromOutput = cursorOf('short'); const toOutput = []; const fromError = cursorOf('messages'); const toError = [];
    // const found = copyUntilACapOrAnEnd(newInFlight(fromOutput, toOutput, CAP, NO_PIPE), newInFlight(fromError, toError, CAP, NO_PIPE), bothStreamsHaveBytes);
    // expect(found.kind).toBe('complete');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"messages");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(matches!(found, Forwarding::Complete), "{found:?}");
    assert_eq!(to_output, b"short");
    assert_eq!(to_error, b"messages");
}

/// A stream that ends exactly at its cap is complete:
/// the byte after the cap is what would have decided otherwise,
/// and there is none.
#[test]
fn a_stream_that_ends_exactly_at_its_cap_is_complete() {
    // What:     Eight bytes of standard output under a cap of eight, and three of standard error, so the output has
    // to be asked for one more byte to learn that it ended.
    // Why:      A stream of exactly the cap is not past it, and cutting it would report a stop that never happened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromOutput = cursorOf('12345678'); const toOutput = []; const fromError = cursorOf('abc'); const toError = [];
    // expect(copyUntilACapOrAnEnd(...).kind).toBe('complete');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"12345678");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(matches!(found, Forwarding::Complete), "{found:?}");
    assert_eq!(to_output, b"12345678");
    assert_eq!(to_error, b"abc");
}

/// One byte past the cap on standard output stops the copy there and the answer names standard output.
#[test]
fn standard_output_past_its_cap_is_the_stream_the_answer_names() {
    // What:     Nine bytes of standard output under a cap of eight, so the ninth decides the stream did not end at
    // the cap, and three bytes of standard error which must still arrive.
    // Why:      The bytes that reach the caller must be exactly the first eight, and the answer has to say which
    // stream passed or the line printed from it would name the wrong side of the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = copyUntilACapOrAnEnd(...cursorOf('123456789')..., ...cursorOf('abc')...);
    // expect(found).toEqual({ kind: 'capped', stream: 'standard-output' });
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"123456789");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(
        matches!(found, Forwarding::Capped(Stream::StandardOutput)),
        "{found:?}"
    );
    assert_eq!(to_output, b"12345678");
    assert_eq!(to_error, b"abc");
}

/// One byte past the cap on standard error stops the copy there and the answer names standard error.
#[test]
fn standard_error_past_its_cap_is_the_stream_the_answer_names() {
    // What:     Three bytes of standard output, which must arrive, and nine bytes of standard error under a cap of
    // eight.
    // Why:      This is the shape the owner's answer is about: a flood of messages ends a run whose answer was
    // ordinary, so the answer has to reach the caller and the answer must name standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = copyUntilACapOrAnEnd(...cursorOf('abc')..., ...cursorOf('123456789')...);
    // expect(found).toEqual({ kind: 'capped', stream: 'standard-error' });
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"123456789");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(
        matches!(found, Forwarding::Capped(Stream::StandardError)),
        "{found:?}"
    );
    assert_eq!(to_output, b"abc");
    assert_eq!(to_error, b"12345678");
}

/// A stream that ends while the other keeps writing is not a cut:
/// the other stream is copied to its own end.
#[test]
fn a_stream_that_ends_before_the_other_keeps_the_other_copying() {
    // What:     No bytes of standard output at all, and five bytes of standard error.
    // Why:      A tool whose answer is empty and whose messages are not is an ordinary run, and a copy that stopped
    // when the first stream ended would drop every message of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(copyUntilACapOrAnEnd(...cursorOf('')..., ...cursorOf('later')...).kind).toBe('complete');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"later");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(matches!(found, Forwarding::Complete), "{found:?}");
    assert!(to_output.is_empty());
    assert_eq!(to_error, b"later");
}

/// A run with only one stream piped copies that stream alone.
#[test]
fn a_run_with_only_one_stream_piped_copies_that_stream_alone() {
    // What:     No standard output is in flight, and twelve bytes of standard error are under a cap of twelve, so
    // that stream reaches its cap and ends there.
    // Why:      A stream the decision did not cap is a terminal the tool keeps, so the copy has to work with one
    // stream and must not wait on the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(copyUntilACapOrAnEnd(undefined, newInFlight(cursorOf('abcabcabcabc'), [], CAP + 4, NO_PIPE), bothStreamsHaveBytes).kind).toBe('complete');
    // ```
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abcabcabcabc");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut error: InFlight<'_> =
            InFlight::new(&mut from_error, &mut to_error, CAP + 4, NO_PIPE);
        copy_until_a_cap_or_an_end(None, Some(&mut error), &both_streams_have_bytes)
    };
    assert!(matches!(found, Forwarding::Complete), "{found:?}");
    assert_eq!(to_error, b"abcabcabcabc");
}

/// A wait a signal cut short is an interruption,
/// which the caller carries to the tool.
#[test]
fn a_wait_a_signal_cut_short_is_an_interruption() {
    // What:     The wait answers the kind a signal gives a blocked call.
    // Why:      The loop must hand that answer back so the caller can carry the signal, instead of asking again and
    // swallowing a `kill` or a `timeout`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(copyUntilACapOrAnEnd(..., theWaitWasInterrupted).kind).toBe('interrupted');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &the_wait_was_interrupted,
        )
    };
    assert!(matches!(found, Forwarding::Interrupted), "{found:?}");
}

/// A wait the system refused is a failed copy that carries the system's reason.
#[test]
fn a_wait_that_failed_is_a_failed_copy() {
    // What:     The wait answers an error of its own.
    // Why:      A pipe that cannot be watched must not pass for a stream that ended, or the caller would take a
    // short answer for the whole one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(copyUntilACapOrAnEnd(..., theWaitFailed).kind).toBe('failed');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(Some(&mut output), Some(&mut error), &the_wait_failed)
    };
    match found {
        Forwarding::Failed(error) => assert_eq!(error.to_string(), "the pipe broke"),
        other => panic!("a refused wait must be a failed copy: {other:?}"),
    }
}

/// A caller whose stream refuses the bytes is a failed copy and not a cut.
#[test]
fn a_writer_that_refuses_ends_the_copy_with_its_error() {
    // What:     The caller's standard error is a writer that fails every write with the closed pipe's error.
    // Why:      `rg PATTERN | head` is the ordinary case of a reader that stopped listening, and it must not be
    // reported as a capped run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = copyUntilACapOrAnEnd(..., newInFlight(cursorOf('abc'), new RefusingWriter(), CAP, NO_PIPE), bothStreamsHaveBytes);
    // expect(found).toEqual({ kind: 'failed', error: { code: 'EPIPE' } });
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: RefusingWriter = RefusingWriter;
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    match found {
        Forwarding::Failed(error) => assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "{error}"),
        other => panic!("a writer that refuses must be a failed copy: {other:?}"),
    }
}

/// A flush that fails is a failed copy,
/// even when every byte was accepted.
#[test]
fn a_flush_that_fails_is_a_failed_copy() {
    // What:     The caller's standard error accepts every byte and fails to hand them over.
    // Why:      A disk that filled accepts the bytes and fails when they are handed to the device, and a run that
    // ended quietly there would leave a stream that looks complete and is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = copyUntilACapOrAnEnd(undefined, newInFlight(cursorOf('abc'), new UnflushableWriter(), CAP, NO_PIPE), bothStreamsHaveBytes);
    // expect(found.kind).toBe('failed');
    // ```
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abc");
    let mut to_error: UnflushableWriter = UnflushableWriter {
        kept: Vec::new(),
    };
    let found: Forwarding = {
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(None, Some(&mut error), &both_streams_have_bytes)
    };
    assert!(matches!(found, Forwarding::Failed(_)), "{found:?}");
    assert_eq!(to_error.kept, b"abc");
}

/// Each stream's own cap is counted alone:
/// a stream that fills its cap does not spend the other stream's bytes.
#[test]
fn each_stream_counts_its_own_cap() {
    // What:     Eight bytes on each stream under a cap of eight, so both reach the cap exactly and both must be
    // asked for the byte that decides, and both end there.
    // Why:      One count over both streams would stop this run at four bytes of each, and the owner's answer says
    // the count is per stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(copyUntilACapOrAnEnd(...cursorOf('12345678')..., ...cursorOf('abcdefgh')...).kind).toBe('complete');
    // ```
    let mut from_output: Cursor<&[u8]> = Cursor::new(b"12345678");
    let mut to_output: Vec<u8> = Vec::new();
    let mut from_error: Cursor<&[u8]> = Cursor::new(b"abcdefgh");
    let mut to_error: Vec<u8> = Vec::new();
    let found: Forwarding = {
        let mut output: InFlight<'_> =
            InFlight::new(&mut from_output, &mut to_output, CAP, NO_PIPE);
        let mut error: InFlight<'_> = InFlight::new(&mut from_error, &mut to_error, CAP, NO_PIPE);
        copy_until_a_cap_or_an_end(
            Some(&mut output),
            Some(&mut error),
            &both_streams_have_bytes,
        )
    };
    assert!(matches!(found, Forwarding::Complete), "{found:?}");
    assert_eq!(to_output, b"12345678");
    assert_eq!(to_error, b"abcdefgh");
}
