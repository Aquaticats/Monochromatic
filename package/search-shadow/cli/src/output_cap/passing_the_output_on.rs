//! What:
//! The copy that passes the real tool's output on to whoever asked for it,
//! stopping at a byte count.
//! Why:
//! This is where the whole cap is decided:
//! the tool's bytes leave a pipe and reach the caller's standard output,
//! and the loop stops reading and writing once the cap is full,
//! so nothing past the cap reaches a file on disk.
//! The loop is written so a unit test can hand it a byte slice and a buffer instead of a pipe,
//! which is the only way to show a byte boundary exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passing-the-output-on.ts
//! export type Forwarding = { kind: 'complete' } | { kind: 'capped' } | { kind: 'failed'; error: Error };
//! export function passOn(from: Readable, to: Writable, cap: number): Forwarding { ... }
//! ```

/// Imports the trait that gives a value a `.read(...)` method,
/// `io` for the error type,
/// and `Write` for `.write_all(...)` and `.flush()`.
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// `const READ_CHUNK: usize = 64 * 1024;` is the most bytes read from the tool at once.
/// The siblings a reader might expect are `u32` (not a memory length) and `u64` (a byte count on a pipe here,
/// not a length of memory);
/// `usize` is what a slice length and `Read::read` take.
/// Why:
/// 64 KiB is the size of a Linux pipe buffer (`/proc/sys/fs/pipe-max-size` is 1,048,576 and the default is 65,536
/// bytes),
/// so one full pipe is one read and one write,
/// and the copy adds no partial buffers of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHUNK = 64 * 1024;
/// ```
const READ_CHUNK: usize = 64 * 1024;

/// What:
/// `pub enum Forwarding` says how passing the tool's output on ended:
/// every byte arrived (`Complete`),
/// the cap was passed (`Capped`),
/// or the bytes could not be written or read (`Failed`,
/// carrying the system's error).
/// Why:
/// The caller ends the run differently in each case:
/// it waits for a tool that finished,
/// it stops a tool the cap caught,
/// and it reports a failed delivery and keeps the tool's own status.
/// The three must be told apart rather than collapsed into one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Forwarding = { kind: 'complete' } | { kind: 'capped' } | { kind: 'failed'; error: Error };
/// ```
#[derive(Debug)]
pub enum Forwarding {
    /// Every byte the tool printed reached the caller,
    /// and the tool print no more than the cap.
    Complete,
    /// The tool printed past the cap;
    /// exactly the cap was passed on and the rest was dropped.
    Capped,
    /// The output could not be written to the caller's standard output,
    /// or could not be read from the tool.
    Failed(
        /// The system's own answer for what went wrong,
        /// whose kind tells a reader that left apart from a disk that filled.
        io::Error,
    ),
    /// A signal arrived before any byte did,
    /// so the copy stopped without an answer.
    ///
    /// The caller carries the signal to the tool and asks for more output.
    Interrupted,
}

/// What:
/// `enum Taken` is the four answers one read from the tool gives:
/// some bytes (`Data`,
/// with how many),
/// the end of the output (`End`),
/// an interruption by a signal (`Interrupted`,
/// which is not an end),
/// or a failure (`Failed`,
/// carrying the system's error).
/// Why:
/// `Read::read` answers a `Result<usize, io::Error>` in which `Ok(0)` means the end and `Interrupted` means "ask
/// again",
/// and those three meanings plus an error are what the copy loop needs to tell apart.
/// The type is private because only this file's loop reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Taken = { kind: 'data'; length: number } | { kind: 'end' } | { kind: 'interrupted' } | { kind: 'failed'; error: Error };
/// ```
#[derive(Debug)]
enum Taken {
    /// Some bytes arrived in the buffer that was read into.
    Data(
        /// How many bytes arrived,
        /// counted as a memory length.
        usize,
    ),
    /// The tool's output ended:
    /// it printed no more.
    End,
    /// A signal arrived before any byte did,
    /// so the read must be asked again.
    Interrupted,
    /// The read failed.
    Failed(
        /// The system's own answer for the failed read.
        io::Error,
    ),
}

/// What:
/// `pub struct Passing<'a>` is the copy in progress:
/// the tool's output (`from`),
/// the caller's standard output (`to`),
/// the cap,
/// and how many bytes have been passed on so far.
/// Why:
/// The count is what the cap is compared with,
/// and keeping it in the record lets the loop ask one question per read ("how many bytes may this read take?").
/// Gotcha:
/// `&'a mut dyn Read` is Rust's "some value that has `read`,
/// borrowed for changes for the length of `'a`":
/// the translation to TS is an interface parameter,
/// and the `'a` is the promise that the borrow ends with the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passing = { from: Readable; to: Writable; cap: number; passed: number };
/// ```
pub struct Passing<'a> {
    /// The tool's standard output,
    /// read from.
    from: &'a mut dyn Read,
    /// The caller's standard output,
    /// written to.
    to: &'a mut dyn Write,
    /// The most bytes that may be passed on.
    cap: u64,
    /// The bytes passed on so far.
    passed: u64,
}

/// The behaviour of the copy.
impl<'a> Passing<'a> {
    /// What:
    /// `pub fn new(from, to, cap) -> Passing` starts a copy with nothing passed on yet.
    /// Why:
    /// The caller has the two streams and the cap,
    /// and the count must start at zero for the cap to mean bytes of this run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newPassing = (from: Readable, to: Writable, cap: number): Passing => ({ from, to, cap, passed: 0 });
    /// ```
    pub fn new(
        from: &'a mut dyn Read,
        to: &'a mut dyn Write,
        cap: u64,
    ) -> Passing<'a> {
        // What:     This record literal is the return value: the two borrowed streams, the cap, and a count of zero.
        // Why:      Nothing has been passed on when the copy starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { from, to, cap, passed: 0 };
        // ```
        return Passing {
            from,
            to,
            cap,
            passed: 0,
        };
    }

    /// What:
    /// `pub fn pass_everything(&mut self) -> Forwarding` copies the tool's output on until it ends or passes the cap,
    /// then flushes the caller's standard output once.
    /// Why:
    /// Standard output is buffered,
    /// so a complete answer that does not end in a newline would sit in the shadow's own
    /// buffer and reach the file short;
    /// flushing on every path makes that one step instead of four.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function passEverything(passing: Passing): Forwarding {
    ///   const found = copyUntilAnEnd(passing);
    ///   if (!flush(passing.to)) return { kind: 'failed', error };
    ///   return found;
    /// }
    /// ```
    pub fn pass_everything(&mut self) -> Forwarding {
        // What:     `copy_until_an_end` does the work without the flush, and its answer is kept so the flush can
        // replace it only when the flush itself fails.
        // Why:      The two steps are separate so the flush happens exactly once on every path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found: Forwarding = copyUntilAnEnd(passing);
        // ```
        let found: Forwarding = self.copy_until_an_end();
        // What:     This tail hands the answer to `hand_over`, which flushes and returns.
        // Why:      A failed flush is an output that did not arrive, and only this step can see it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handOver(passing, found);
        // ```
        return self.hand_over(found);
    }

    /// What:
    /// `fn hand_over(&mut self, found: Forwarding) -> Forwarding` flushes the caller's standard output and answers with
    /// the copy's own answer,
    /// or with the flush's failure.
    /// Why:
    /// A writer that accepted every byte and then could not hand them over left the caller with a short answer that
    /// looks complete,
    /// which is the failure this crate exists to prevent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function handOver(passing: Passing, found: Forwarding): Forwarding {
    ///   try { flush(passing.to); } catch (error) { return { kind: 'failed', error }; }
    ///   return found;
    /// }
    /// ```
    fn hand_over(
        &mut self,
        found: Forwarding,
    ) -> Forwarding {
        // What:     `if let Err(error) = self.to.flush()` runs the block when the writer could not hand over what it
        // held; `self.to` is the borrowed writer and `.flush()` is the trait's method.
        // Why:      The caller's answer would otherwise be short with nothing saying so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (flushFails) return { kind: 'failed', error };
        // ```
        if let Err(error) = self.to.flush() {
            // What:     `Forwarding::Failed(error)` is the failure variant, wrapping the system's own error.
            // Why:      The caller prints that error's text, so the reader learns what the output failed on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'failed', error };
            // ```
            return Forwarding::Failed(error);
        }
        return found;
    }

    /// What:
    /// `fn copy_until_an_end(&mut self) -> Forwarding` is the loop:
    /// read a chunk from the tool,
    /// write it on,
    /// and stop when the tool's output ends or the cap is full.
    /// Why:
    /// The cap is compared with the running count before every read,
    /// so no read can pass it,
    /// and the bytes that reach the caller are exactly the first `cap` bytes of the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function copyUntilAnEnd(passing: Passing): Forwarding {
    ///   const buffer = new Uint8Array(READ_CHUNK);
    ///   while (true) {
    ///     if (passing.passed === passing.cap) return oneMoreByteDecides(passing);
    ///     const wanted = Math.min(Number(passing.cap - passing.passed), READ_CHUNK);
    ///     const taken = takeInto(passing, wanted, buffer);
    ///     if (taken.kind === 'data') { write(passing.to, buffer.subarray(0, taken.length)); passing.passed += taken.length; continue; }
    ///     if (taken.kind === 'end') return { kind: 'complete' };
    ///     if (taken.kind === 'interrupted') continue;
    ///     return { kind: 'failed', error: taken.error };
    ///   }
    /// }
    /// ```
    fn copy_until_an_end(&mut self) -> Forwarding {
        // What:     `[0; READ_CHUNK]` is a fixed-size array of 65,536 zero bytes on this function's stack: the room
        // one read writes into. The siblings are `Vec<u8>` (grows, allocates on the heap) and `&mut [u8]` (a borrowed
        // window into someone else's bytes); an array is the simplest thing here because the size never changes.
        // Why:      The copy needs a place to put what it read before writing it on, and allocating one per run would
        // cost a heap allocation on every search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = new Uint8Array(READ_CHUNK);
        // ```
        let mut buffer: [u8; READ_CHUNK] = [0; READ_CHUNK];
        loop {
            // What:     `self.passed == self.cap` asks whether the cap is exactly full; `self` is the copy and both
            // sides are byte counts.
            // Why:      Only a byte still unread can decide between an answer that ended at the cap and one that did
            // not, so the loop asks that question in one place (`one_more_byte_decides`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (passing.passed === passing.cap) return oneMoreByteDecides(passing);
            // ```
            if self.passed == self.cap {
                return self.one_more_byte_decides();
            }
            // What:     `self.cap - self.passed` is how many bytes may still be passed on, kept as `u64` because both
            // sides are byte counts.
            // Why:      The read below must never ask for more than that, or the shadow would print past the cap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const remaining = passing.cap - passing.passed;
            // ```
            let remaining: u64 = self.cap - self.passed;
            // What:     `usize::try_from(remaining)` turns the remaining byte count into the length a read takes.
            // `.unwrap_or(READ_CHUNK)` substitutes the chunk length when the count does not fit a `usize` (only a
            // machine whose memory is narrower than its byte counts, which cannot happen on Linux), and `.min(...)`
            // keeps the read at one chunk.
            // Why:      `Read::read` takes a buffer length, so the count must become one, and the smallest of the two
            // is what the last read before the cap may take.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wanted = Math.min(Number(remaining), READ_CHUNK); // Number is 64-bit here
            // ```
            let wanted: usize = usize::try_from(remaining).unwrap_or(READ_CHUNK).min(READ_CHUNK);
            // What:     `self.take_into(wanted, &mut buffer)` reads at most `wanted` bytes into the borrowed buffer,
            // and the `match` picks the branch for each of the four answers.
            // Why:      One place decides what a read meant, so the loop below only says what to do about it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const taken = takeInto(passing, wanted, buffer);
            // ```
            match self.take_into(wanted, &mut buffer) {
                Taken::Data(taken) => {
                    // What:     `self.to.write_all(&buffer[..taken])` writes the first `taken` bytes of the buffer to
                    // the caller and keeps going until all of them are written; `&buffer[..taken]` borrows exactly
                    // those bytes and gives up nothing.
                    // Why:      A partial write would leave the caller's file with a hole in the middle of the answer.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // writeAll(passing.to, buffer.subarray(0, taken));
                    // ```
                    if let Err(error) = self.to.write_all(&buffer[..taken]) {
                        return Forwarding::Failed(error);
                    }
                    // What:     `self.passed += taken as u64` adds the bytes just written to the running count.
                    // Why:      The next read's `wanted` is the cap minus this count, which is what keeps the total at
                    // or under the cap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // passing.passed += taken;
                    // ```
                    self.passed += taken as u64;
                }
                Taken::End => return Forwarding::Complete,
                // What:     `Taken::Interrupted` is a read a signal cut short, and the copy answers it as such instead of
                // asking again.
                // Why:      The caller is the one holding the tool's process number, so only it can carry the signal on;
                // asking again here would swallow the stop for as long as the tool stays quiet.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (taken.kind === 'interrupted') return { kind: 'interrupted' };
                // ```
                Taken::Interrupted => return Forwarding::Interrupted,
                Taken::Failed(error) => return Forwarding::Failed(error),
            }
        }
    }

    /// What:
    /// `fn one_more_byte_decides(&mut self) -> Forwarding` asks the tool for one more byte once the cap is exactly
    /// full:
    /// no byte means the answer ended at the cap (`Complete`),
    /// a byte means it did not (`Capped`).
    /// Why:
    /// An answer of exactly the cap is not past it,
    /// and cutting that answer would lose nothing but would report a stop that did not happen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneMoreByteDecides(passing: Passing): Forwarding {
    ///   const one = new Uint8Array(1);
    ///   const taken = read(passing.from, one);
    ///   if (taken === 0) return { kind: 'complete' };
    ///   return { kind: 'capped' };
    /// }
    /// ```
    fn one_more_byte_decides(&mut self) -> Forwarding {
        // What:     `[0; 1]` is a one-byte array: the room to receive the byte that decides whether the answer
        // ended at the cap.
        // Why:      Reading one byte is the least the shadow can take to answer that question, and that byte is not
        // passed on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = new Uint8Array(1);
        // ```
        let mut one: [u8; 1] = [0; 1];
        // What:     This tail is the answer for the byte that decides: `Ok(0)` is the end of the answer at the cap,
        // `Ok(_)` is a byte past it,
        // an interruption is carried by the caller and the read is then asked again, and any other error is a failed
        // delivery.
        // Why:      One read answers the question, so no loop is needed here; the caller's loop asks for the copy to
        // go on after carrying a signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return oneReadDecides(passing, one);
        // ```
        return match self.from.read(&mut one) {
            Ok(0) => Forwarding::Complete,
            Ok(_) => Forwarding::Capped,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Forwarding::Interrupted,
            Err(error) => Forwarding::Failed(error),
        };
    }

    /// What:
    /// `fn take_into(&mut self, wanted: usize, buffer: &mut [u8]) -> Taken` reads at most `wanted` bytes from the tool
    /// into `buffer` and says which of the four things happened.
    /// Why:
    /// The three meanings `Read::read` packs into one answer (`Ok(0)` is the end,
    /// `Ok(n)` is data,
    /// `Interrupted` is "ask again") are told apart here once,
    /// so the loop reads as a list of cases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function takeInto(passing: Passing, wanted: number, buffer: Uint8Array): Taken {
    ///   try {
    ///     const taken = read(passing.from, buffer.subarray(0, wanted));
    ///     if (taken === 0) return { kind: 'end' };
    ///     return { kind: 'data', length: taken };
    ///   } catch (error) {
    ///     if (error.code === 'EINTR') return { kind: 'interrupted' };
    ///     return { kind: 'failed', error };
    ///   }
    /// }
    /// ```
    fn take_into(
        &mut self,
        wanted: usize,
        buffer: &mut [u8],
    ) -> Taken {
        // What:     `&mut buffer[..wanted]` borrows the first `wanted` bytes of the buffer for the read to fill, and
        // `self.from.read(...)` is the trait's read of the tool's pipe.
        // Why:      A read must be given a window no longer than what may still be passed on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read(passing.from, buffer.subarray(0, wanted));
        // ```
        return match self.from.read(&mut buffer[..wanted]) {
            // What:     `Ok(0)` is a read of nothing: the tool closed its end of the pipe and printed no more.
            // Why:      That is the end of an answer, not a failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (taken === 0) return { kind: 'end' };
            // ```
            Ok(0) => Taken::End,
            // What:     `Ok(taken)` is `taken` bytes now sitting in the buffer; the name is shadowing-free because
            // the count is a new value.
            // Why:      The loop writes exactly those bytes on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'data', length: taken };
            // ```
            Ok(taken) => Taken::Data(taken),
            // What:     `Err(error) if error.kind() == io::ErrorKind::Interrupted` is a read a signal cut short
            // before any byte arrived.
            // Why:      It is not the end of the output: the tool is still writing, so the loop must ask again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'EINTR') return { kind: 'interrupted' };
            // ```
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Taken::Interrupted,
            Err(error) => Taken::Failed(error),
        };
    }
}

/// The unit tests of the copy and the byte boundary.
#[cfg(test)]
#[path = "passing_the_output_on_tests.rs"]
mod tests;
