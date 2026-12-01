//! What:
//! Unit tests of the copy in `passing_the_output_on.rs`:
//! the byte boundary of the cap,
//! a writer that refuses,
//! a flush that fails
//! and a reader that fails.
//! Why:
//! The byte boundary is the whole rule,
//! and only a unit test can hand the copy an input of exactly the cap,
//! one byte more,
//! and a writer that refuses,
//! without building a file of megabytes to do it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passing-the-output-on.unit.test.ts
//! describe('passEverything', () => { ... });
//! ```

/// Imports the copy and its answer type,
/// which these cases drive directly.
use super::{
    Forwarding,
    Passing,
};

/// Imports `Cursor` (a byte slice that can be read),
/// `io` for the error type and its kinds,
/// and the `Read` and `Write` traits the test writers implement.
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
/// the shape of a reader that has closed the pipe.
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
    /// `fn write(&mut self, _bytes: &[u8]) -> io::Result<usize>` is the trait's write;
    /// the underscore on `_bytes` says the bytes are not looked at.
    /// Why:
    /// The copy calls this for every chunk,
    /// and it must see a failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(bytes: Uint8Array): number { throw new Error('EPIPE'); }
    /// ```
    fn write(
        &mut self,
        _bytes: &[u8],
    ) -> io::Result<usize> {
        // What:     `Err(io::Error::from(io::ErrorKind::BrokenPipe))` builds the failure variant of `Result` from the
        // error kind a closed pipe reports, which is `EPIPE`.
        // Why:      The copy tells this kind apart from every other failure: it is a reader that left, not a disk that
        // filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('EPIPE');
        // ```
        return Err(io::Error::from(io::ErrorKind::BrokenPipe));
    }

    /// What:
    /// `fn flush(&mut self) -> io::Result<()>` is the trait's flush;
    /// this writer has nothing to hand over,
    /// so it succeeds.
    /// Why:
    /// The case is about the write,
    /// so the flush must not be the thing that fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void {}
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        // What:     `Ok(())` is the success variant holding the unit value, a value that carries nothing.
        // Why:      The trait's flush answers `Result`, and this writer always succeeds.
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
/// class UnflushableWriter { kept: Uint8Array[] = []; write(b) { this.kept.push(b); } flush() { throw new Error('ENOSPC'); } }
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
        // What:     `Ok(bytes.len())` reports every byte as written, which is what a buffered writer does.
        // Why:      Only the flush may fail here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes.length;
        // ```
        return Ok(bytes.len());
    }

    /// What:
    /// `fn flush(&mut self) -> io::Result<()>` fails with `io::Error::other`,
    /// which builds an error from a message alone.
    /// Why:
    /// A flush that fails is the only way to show an output that did not arrive after every byte was accepted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void { throw new Error('the caller is gone'); }
    /// ```
    fn flush(&mut self) -> io::Result<()> {
        // What:     `Err(io::Error::other("the caller is gone"))` is the failure variant carrying a message and the
        // kind `Other`.
        // Why:      The kind matters: the copy treats every kind but `BrokenPipe` as a failed delivery.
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
/// A pipe that cannot be read must fail the copy rather than pass for a complete output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BrokenReader { read(): never { throw new Error('EIO'); } }
/// ```
struct BrokenReader;

/// Reading anything from it fails.
impl Read for BrokenReader {
    /// What:
    /// `fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize>` is the trait's read,
    /// which fails here.
    /// Why:
    /// The copy must report the failure and not the end of an answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(): number { throw new Error('the pipe broke'); }
    /// ```
    fn read(
        &mut self,
        _buffer: &mut [u8],
    ) -> io::Result<usize> {
        // What:     `Err(io::Error::other("the pipe broke"))` is the failure variant with the kind `Other`.
        // Why:      The copy reports it as a failed delivery, which is what a broken pipe is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('the pipe broke');
        // ```
        return Err(io::Error::other("the pipe broke"));
    }
}

/// What:
/// `fn pass(input: &[u8], cap: u64) -> (Forwarding, Vec<u8>)` runs the copy over a byte slice and answers what it
/// decided and what reached the writer.
/// Why:
/// Every case below is the same three lines around one different input,
/// and the headers of tests are where the difference belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pass(input: Uint8Array, cap: number) {
///   const from = cursorOf(input); const to: number[] = [];
///   const outcome = passEverything(newPassing(from, to, cap));
///   return { outcome, to };
/// }
/// ```
fn pass(
    input: &[u8],
    cap: u64,
) -> (Forwarding, Vec<u8>) {
    // What:     `Cursor::new(input)` wraps the byte slice as something readable, and `Vec::new()` is an empty growable
    // list of bytes standing in for the caller's standard output.
    // Why:      The copy takes readers and writers, not files, which is what lets these cases run without a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = cursorOf(input); const to: number[] = [];
    // ```
    let mut from: Cursor<&[u8]> = Cursor::new(input);
    let mut to: Vec<u8> = Vec::new();
    // What:     This tail builds the copy from the two borrowed streams and the cap, runs it, and hands back the
    // answer with the bytes that reached the writer.
    // Why:      Each case compares one of the two halves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = passEverything(newPassing(from, to, cap));
    // return { outcome, to };
    // ```
    let mut passing: Passing<'_> = Passing::new(&mut from, &mut to, cap);
    let outcome: Forwarding = passing.pass_everything();
    return (outcome, to);
}

/// An output shorter than the cap is passed on whole and reported complete.
#[test]
fn an_output_under_the_cap_is_complete() {
    // What:     Five bytes under a cap of eight, so the answer ends before the cap.
    // Why:      This is the ordinary case: almost every search ends under the cap and must not be touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(bytes('short'), CAP);
    // ```
    let (outcome, to): (Forwarding, Vec<u8>) = pass(b"short", CAP);
    assert!(matches!(outcome, Forwarding::Complete), "{outcome:?}");
    assert_eq!(to, b"short");
}

/// An output of exactly the cap is not past it:
/// the tool printed everything it had.
#[test]
fn an_output_of_exactly_the_cap_is_complete() {
    // What:     Eight bytes under a cap of eight: the last byte has to be asked for to know the answer ended.
    // Why:      A cap that stopped this answer would report a cut that did not happen, and a caller would go looking
    // for text that does not exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(bytes('12345678'), CAP);
    // ```
    let (outcome, to): (Forwarding, Vec<u8>) = pass(b"12345678", CAP);
    assert!(matches!(outcome, Forwarding::Complete), "{outcome:?}");
    assert_eq!(to, b"12345678");
}

/// One byte past the cap stops the copy there:
/// exactly the cap reaches the caller and the rest is dropped.
#[test]
fn one_byte_past_the_cap_stops_at_the_cap() {
    // What:     Nine bytes under a cap of eight, so the ninth decides the answer did not end at the cap.
    // Why:      The bytes that reach the caller must be exactly the first eight, byte for byte, so a redirected
    // file holds the beginning of the answer and no invented text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { outcome, to } = pass(bytes('123456789'), CAP);
    // expect(outcome.kind).toBe('capped'); expect(to).toEqual(bytes('12345678'));
    // ```
    let (outcome, to): (Forwarding, Vec<u8>) = pass(b"123456789", CAP);
    assert!(matches!(outcome, Forwarding::Capped), "{outcome:?}");
    assert_eq!(to, b"12345678");
}

/// A writer that refuses is a failed delivery and not the cap,
/// so the caller can keep the tool's own status.
#[test]
fn a_writer_that_refuses_ends_the_copy_with_its_error() {
    // What:     `RefusingWriter` fails the first write with the kind a closed pipe reports.
    // Why:      `rg PATTERN | head` is the ordinary case of a reader that stopped listening, and it must not be
    // reported as a capped run with status 124.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = passEverything(newPassing(cursorOf(bytes('short')), new RefusingWriter(), CAP));
    // ```
    let mut from: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to: RefusingWriter = RefusingWriter;
    let mut passing: Passing<'_> = Passing::new(&mut from, &mut to, CAP);
    let outcome: Forwarding = passing.pass_everything();
    assert!(matches!(outcome, Forwarding::Failed(_)), "{outcome:?}");
    // What:     `error.kind()` names what kind of failure it was, and the case pins the kind the shim reads.
    // Why:      The shim treats `BrokenPipe` as a reader that left and every other kind as a failed delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(outcome.error.code).toBe('EPIPE');
    // ```
    if let Forwarding::Failed(error) = &outcome {
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe, "{error}");
    }
}

/// A flush that fails is an output that did not arrive,
/// even when every byte was accepted.
#[test]
fn a_flush_that_fails_is_a_failed_output() {
    // What:     `UnflushableWriter` keeps every byte and fails the flush.
    // Why:      A disk that filled accepts the bytes and fails when they are handed to the device; a run that ended
    // quietly there would leave a short answer that looks complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const to = new UnflushableWriter();
    // const outcome = passEverything(newPassing(cursorOf(bytes('short')), to, CAP));
    // ```
    let mut from: Cursor<&[u8]> = Cursor::new(b"short");
    let mut to: UnflushableWriter = UnflushableWriter {
        kept: Vec::new(),
    };
    let mut passing: Passing<'_> = Passing::new(&mut from, &mut to, CAP);
    let outcome: Forwarding = passing.pass_everything();
    assert!(matches!(outcome, Forwarding::Failed(_)), "{outcome:?}");
    assert_eq!(to.kept, b"short");
}

/// A pipe that cannot be read fails the copy rather than passing for a complete output.
#[test]
fn a_reader_that_fails_is_a_failed_output() {
    // What:     `BrokenReader` fails its first read.
    // Why:      A read error must never look like the end of an answer: the caller would take a short output for the
    // whole one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = passEverything(newPassing(new BrokenReader(), to, CAP));
    // ```
    let mut from: BrokenReader = BrokenReader;
    let mut to: Vec<u8> = Vec::new();
    let mut passing: Passing<'_> = Passing::new(&mut from, &mut to, CAP);
    let outcome: Forwarding = passing.pass_everything();
    assert!(matches!(outcome, Forwarding::Failed(_)), "{outcome:?}");
    assert!(to.is_empty());
}
