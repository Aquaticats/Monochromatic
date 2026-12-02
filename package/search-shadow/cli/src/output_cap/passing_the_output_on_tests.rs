//! What:
//! Unit tests of one stream's copy:
//! the byte boundary of its cap,
//! a writer that refuses,
//! a flush that fails,
//! a reader that fails,
//! a signal that cuts a read short,
//! and a count that survives between steps.
//! Why:
//! The byte boundary is the whole rule,
//! and only a unit test can hand the copy an input of exactly the cap,
//! one byte more,
//! and a writer that refuses,
//! without building a file of megabytes to do it.
//! The count matters as much as the boundary:
//! a signal cuts one step short and the copy is asked again,
//! so a count that started over would pass more than the cap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passing-the-output-on.unit.test.ts
//! describe('step', () => { ... });
//! ```

/// Imports the copy,
/// its answer to a step and the chunk size.
use super::{
    Passing,
    READ_CHUNK,
    Stepping,
};

/// Imports `Cursor` (a byte slice that can be read),
/// `io` for the error type and its kinds,
/// and the `Read` and `Write` traits the stand-ins implement.
use std::io::{
    self,
    Cursor,
    Read,
    Write,
};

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
    /// The copy must report a failed delivery and not a capped stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(bytes: Uint8Array): number { throw new Error('EPIPE'); }
    /// ```
    fn write(
        &mut self,
        _bytes: &[u8],
    ) -> io::Result<usize> {
        // What:     `Err(io::Error::from(io::ErrorKind::BrokenPipe))` builds the failure from the kind a closed pipe
        // reports, which is `EPIPE`.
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
        // Why:      The first failure a reader of a test's message meets must be the write's.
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
/// the bytes are written into the page cache and the failure appears when they are handed to the device,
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
        // Why:      The copy treats this as a failed delivery, which is what a full disk is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the caller is gone');
        // ```
        return Err(io::Error::other("the caller is gone"));
    }
}

/// What:
/// `struct BrokenReader;` is a reader that fails on its first read.
/// Why:
/// A pipe that cannot be read must fail the copy rather than pass for the end of a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BrokenReader { read(): never { throw new Error('EIO'); } }
/// ```
struct BrokenReader;

/// Reading anything from it fails.
impl Read for BrokenReader {
    /// What:
    /// `fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize>` fails every read with the kind `Other`.
    /// Why:
    /// The copy must report it as a failed delivery,
    /// which is what a broken pipe is.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(): number { throw new Error('the pipe broke'); }
    /// ```
    fn read(
        &mut self,
        _buffer: &mut [u8],
    ) -> io::Result<usize> {
        // What:     `Err(io::Error::other(...))` is the failure variant with the kind `Other`.
        // Why:      Only `Interrupted` means "ask again"; every other failure is the end of the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the pipe broke');
        // ```
        return Err(io::Error::other("the pipe broke"));
    }
}

/// What:
/// `struct InterruptedOnce { remaining: Vec<u8>, interrupted: bool }` is a reader that gives its bytes,
/// then answers one `Interrupted`,
/// then its end.
/// Why:
/// A signal arrives in the middle of a stream and not only before its first byte,
/// and the copy must answer it without losing the count of what it already passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InterruptedOnce { constructor(remaining) { this.remaining = remaining; this.interrupted = false; } }
/// ```
struct InterruptedOnce {
    /// The bytes not yet given.
    remaining: Vec<u8>,
    /// Whether the one interruption has been answered.
    interrupted: bool,
}

/// Its reads give the bytes,
/// one interruption,
/// then the end.
impl Read for InterruptedOnce {
    /// What:
    /// `fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>` gives what fits,
    /// then one `Interrupted`,
    /// then zero,
    /// which is the end.
    /// Why:
    /// The order is what makes the case reach the branch:
    /// a copy that asked again on its own would hide the signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(buffer: Uint8Array): number {
    ///   if (this.remaining.length > 0) { const taken = this.remaining.splice(0, buffer.length); buffer.set(taken); return taken.length; }
    ///   if (!this.interrupted) { this.interrupted = true; throw new InterruptedError(); }
    ///   return 0;
    /// }
    /// ```
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        // What:     `!self.remaining.is_empty()` is the state in which there are bytes to give.
        // Why:      The bytes come before the interruption, so a count of what passed is already under way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.remaining.length > 0) { ... }
        // ```
        if !self.remaining.is_empty() {
            // What:         `self.remaining.len().min(buffer.len())` is how many bytes fit, and `drain(..that)` moves
            // those bytes out of the list in their own order.
            // Why:          Handing out bytes in order is what a pipe does, and the test compares what arrived with
            // them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const taken = this.remaining.splice(0, buffer.length);
            // ```
            let fitting: usize = self.remaining.len().min(buffer.len());
            let given: Vec<u8> = self.remaining.drain(..fitting).collect();
            buffer[..given.len()].copy_from_slice(&given);
            return Ok(given.len());
        }
        // What:     `if !self.interrupted` answers the one interruption, and the block sets the flag before it does.
        // Why:      A reader that answered `Interrupted` twice would let a copy that asks again loop for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.interrupted) { this.interrupted = true; throw new InterruptedError(); }
        // ```
        if !self.interrupted {
            self.interrupted = true;
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        // What:     `Ok(0)` is the end of the stream.
        // Why:      After the interruption the reader has nothing more to give.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ok(0);
    }
}

/// What:
/// `fn step_until_it_stops(passing: &mut Passing<'_>) -> Stepping` steps a copy until one step is not a carried chunk,
/// and answers that step.
/// Why:
/// Every case below is the same few lines around one different input,
/// and the headers of tests are where the difference belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepUntilItStops = (passing: Passing): Stepping => { while (true) { const found = step(passing, new Uint8Array(READ_CHUNK)); if (found.kind !== 'carried') return found; } };
/// ```
fn step_until_it_stops(passing: &mut Passing<'_>) -> Stepping {
    // What:     `[0; READ_CHUNK]` is the buffer one step reads into, the same size the loop hands a copy.
    // Why:      The copy takes the buffer from its caller, so the case supplies the shipped chunk size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array(READ_CHUNK);
    // ```
    let mut buffer: [u8; READ_CHUNK] = [0; READ_CHUNK];
    loop {
        // What:         `passing.step(&mut buffer)` is one read and one write, and the answer decides whether the loop
        // goes on.
        // Why:          A step that carried bytes is not an answer; every other answer is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = step(passing, buffer); if (found.kind !== 'carried') return found;
        // ```
        let found: Stepping = passing.step(&mut buffer);
        if !matches!(found, Stepping::Carried) {
            return found;
        }
    }
}

/// What:
/// `fn pass(input: &mut dyn Read, cap: u64) -> (Stepping, Vec<u8>)` runs a copy over a reader and answers how it
/// stopped and what reached the writer.
/// Why:
/// Every case below differs only in the reader and the cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pass(input: Readable, cap: number) { const to = []; const passing = newPassing(input, to, cap); return { outcome: stepUntilItStops(passing), to }; }
/// ```
fn pass(
    input: &mut dyn Read,
    cap: u64,
) -> (Stepping, Vec<u8>) {
    // What:     `Vec::new()` is the empty caller's stream standing in for standard output.
    // Why:      The copy takes readers and writers, not files, which is what lets these cases run without a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const to: number[] = [];
    // ```
    let mut to: Vec<u8> = Vec::new();
    // What:     This tail builds one stream's copy from the reader and the writer, runs it to its answer, and hands
    // back that answer with the bytes that reached the writer.
    // Why:      Each case compares one of the two halves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = stepUntilItStops(newPassing(input, to, cap));
    // return { outcome, to };
    // ```
    let outcome: Stepping = {
        let mut passing: Passing<'_> = Passing::new(input, &mut to, cap);
        step_until_it_stops(&mut passing)
    };
    return (outcome, to);
}

/// A stream shorter than the cap is passed on whole and reported ended.
#[test]
fn a_stream_under_the_cap_is_carried_and_then_ended() {
    // What:     Five bytes under a cap of eight, so the stream ends before the cap.
    // Why:      This is the ordinary case: almost every stream ends under its cap and must not be touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(cursorOf('short'), CAP);
    // expect(outcome.kind).toBe('ended'); expect(to).toEqual(bytes('short'));
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"short");
    let (outcome, to): (Stepping, Vec<u8>) = pass(&mut input, CAP);
    assert!(matches!(outcome, Stepping::Ended), "{outcome:?}");
    assert_eq!(to, b"short");
}

/// A stream of exactly the cap is not past it:
/// the tool printed everything it had.
#[test]
fn a_stream_of_exactly_the_cap_is_ended() {
    // What:     Eight bytes under a cap of eight: the byte after the cap has to be asked for to learn the stream
    // ended.
    // Why:      A copy that stopped this stream would report a cut that did not happen, and a caller would go looking
    // for text that does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(cursorOf('12345678'), CAP);
    // expect(outcome.kind).toBe('ended'); expect(to).toEqual(bytes('12345678'));
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"12345678");
    let (outcome, to): (Stepping, Vec<u8>) = pass(&mut input, CAP);
    assert!(matches!(outcome, Stepping::Ended), "{outcome:?}");
    assert_eq!(to, b"12345678");
}

/// One byte past the cap stops the copy there:
/// exactly the cap reaches the caller and the rest is dropped.
#[test]
fn one_byte_past_the_cap_passes_the_cap() {
    // What:     Nine bytes under a cap of eight, so the ninth decides the stream did not end at the cap.
    // Why:      The bytes that reach the caller must be exactly the first eight, byte for byte, so a redirected file
    // holds the beginning of the stream and no invented text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(cursorOf('123456789'), CAP);
    // expect(outcome.kind).toBe('passed-the-cap'); expect(to).toEqual(bytes('12345678'));
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"123456789");
    let (outcome, to): (Stepping, Vec<u8>) = pass(&mut input, CAP);
    assert!(matches!(outcome, Stepping::PassedTheCap), "{outcome:?}");
    assert_eq!(to, b"12345678");
}

/// A stream that ended is not read again,
/// and its count keeps what it passed.
#[test]
fn a_stream_that_ended_stays_ended() {
    // What:     One case steps a short stream to its end twice, and the second answer must be the end again with no
    // byte more written.
    // Why:      The loop stops watching an ended stream, but a control or a caller's signal can ask for a step again,
    // and a read of a closed pipe is not what this copy should do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passing = newPassing(cursorOf('short'), to, CAP);
    // expect(stepUntilItStops(passing).kind).toBe('ended');
    // expect(passing.step(new Uint8Array(READ_CHUNK)).kind).toBe('ended');
    // expect(passing.passedOn()).toBe(5);
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to: Vec<u8> = Vec::new();
    let mut buffer: [u8; READ_CHUNK] = [0; READ_CHUNK];
    let first: Stepping = {
        let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
        let found: Stepping = step_until_it_stops(&mut passing);
        let again: Stepping = passing.step(&mut buffer);
        assert!(matches!(again, Stepping::Ended), "{again:?}");
        assert_eq!(
            passing.passed_on(),
            5,
            "the count must survive the end of the stream"
        );
        found
    };
    assert!(matches!(first, Stepping::Ended), "{first:?}");
    assert_eq!(to, b"short");
}

/// A signal that cuts the read at the cap short is an interruption,
/// and the count of what passed survives it.
#[test]
fn a_signal_at_the_cap_is_an_interruption_and_the_count_survives_it() {
    // What:     The reader gives exactly the cap and then answers one `Interrupted`, and the case steps twice.
    // Why:      A count that started over after a signal would let the shadow pass the cap many times over,
    // so the second answer must not read those bytes again, and the byte the cap waits for must not be taken for a
    // byte past the cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passing = newPassing(new InterruptedOnce(bytes('12345678')), to, CAP);
    // expect(stepUntilItStops(passing).kind).toBe('interrupted');
    // expect(passing.passedOn()).toBe(8);
    // expect(stepUntilItStops(passing).kind).toBe('ended');
    // ```
    let mut input: InterruptedOnce = InterruptedOnce {
        remaining: b"12345678".to_vec(),
        interrupted: false,
    };
    let mut to: Vec<u8> = Vec::new();
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    let interrupted: Stepping = step_until_it_stops(&mut passing);
    assert!(
        matches!(interrupted, Stepping::Interrupted),
        "{interrupted:?}"
    );
    assert_eq!(
        passing.passed_on(),
        CAP,
        "the count must not start over after a signal"
    );
    let afterwards: Stepping = step_until_it_stops(&mut passing);
    assert!(matches!(afterwards, Stepping::Ended), "{afterwards:?}");
    assert_eq!(to, b"12345678");
}

/// A signal that arrives before the first byte of a stream is an interruption too.
#[test]
fn a_signal_before_the_first_byte_is_an_interruption() {
    // What:     The reader answers one `Interrupted` before it gives any byte, and then its end.
    // Why:      A stop that arrives while the shadow waits on a quiet stream must reach the tool rather than being
    // swallowed by a copy that asks again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passing = newPassing(new InterruptedOnce(bytes('')), to, CAP);
    // expect(stepUntilItStops(passing).kind).toBe('interrupted');
    // expect(stepUntilItStops(passing).kind).toBe('ended');
    // ```
    let mut input: InterruptedOnce = InterruptedOnce {
        remaining: Vec::new(),
        interrupted: false,
    };
    let mut to: Vec<u8> = Vec::new();
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    let interrupted: Stepping = step_until_it_stops(&mut passing);
    assert!(
        matches!(interrupted, Stepping::Interrupted),
        "{interrupted:?}"
    );
    assert_eq!(
        passing.passed_on(),
        0,
        "no byte of the stream had passed when the signal arrived"
    );
    let afterwards: Stepping = step_until_it_stops(&mut passing);
    assert!(matches!(afterwards, Stepping::Ended), "{afterwards:?}");
    assert!(to.is_empty());
}

/// A writer that refuses is a failed delivery and not the cap.
#[test]
fn a_writer_that_refuses_ends_the_copy_with_its_error() {
    // What:     `RefusingWriter` fails the first write with the kind a closed pipe reports.
    // Why:      `rg PATTERN | head` is the ordinary case of a reader that stopped listening, and it must not be
    // reported as a capped run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passing = newPassing(cursorOf('short'), new RefusingWriter(), CAP);
    // expect(stepUntilItStops(passing)).toEqual({ kind: 'failed', error: { code: 'EPIPE' } });
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to: RefusingWriter = RefusingWriter;
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    let outcome: Stepping = step_until_it_stops(&mut passing);
    match outcome {
        Stepping::Failed(error) => assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "{error}"),
        other => panic!("a writer that refuses must be a failed delivery: {other:?}"),
    }
}

/// A flush that fails is a stream that did not arrive,
/// even when every byte was accepted.
#[test]
fn a_flush_that_fails_is_a_failed_hand_over() {
    // What:     `UnflushableWriter` keeps every byte and fails the flush.
    // Why:      A disk that filled accepts the bytes and fails when they are handed to the device; a copy that ended
    // quietly there would leave a stream that looks complete and is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passing = newPassing(cursorOf('short'), new UnflushableWriter(), CAP);
    // expect(stepUntilItStops(passing).kind).toBe('ended');
    // expect(passing.handOver()).toBeDefined();
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to: UnflushableWriter = UnflushableWriter {
        kept: Vec::new(),
    };
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    let outcome: Stepping = step_until_it_stops(&mut passing);
    assert!(matches!(outcome, Stepping::Ended), "{outcome:?}");
    assert!(
        passing.hand_over().is_some(),
        "a flush that fails must be reported"
    );
    assert_eq!(to.kept, b"short");
}

/// A flush that works answers nothing.
#[test]
fn a_flush_that_works_answers_nothing() {
    // What:     A writer that holds nothing hands over successfully.
    // Why:      A copy that reported a failure there would print a line for a stream that arrived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(newPassing(cursorOf(''), [], CAP).handOver()).toBeUndefined();
    // ```
    let mut input: Cursor<&[u8]> = Cursor::new(b"");
    let mut to: Vec<u8> = Vec::new();
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    assert!(
        passing.hand_over().is_none(),
        "a flush that works must answer nothing"
    );
}

/// A pipe that cannot be read fails the copy rather than passing for the end of a stream.
#[test]
fn a_reader_that_fails_is_a_failed_delivery() {
    // What:     `BrokenReader` fails its first read.
    // Why:      A read error must never look like the end of a stream: the caller would take a short stream for the
    // whole one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stepUntilItStops(newPassing(new BrokenReader(), [], CAP)).kind).toBe('failed');
    // ```
    let mut input: BrokenReader = BrokenReader;
    let mut to: Vec<u8> = Vec::new();
    let mut passing: Passing<'_> = Passing::new(&mut input, &mut to, CAP);
    let outcome: Stepping = step_until_it_stops(&mut passing);
    match outcome {
        Stepping::Failed(error) => assert_eq!(error.to_string(), "the pipe broke"),
        other => panic!("a reader that fails must be a failed delivery: {other:?}"),
    }
    assert!(to.is_empty());
}
