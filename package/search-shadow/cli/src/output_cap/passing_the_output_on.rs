//! What:
//! One stream's copy:
//! the tool's bytes leave a pipe and reach the caller's stream,
//! and the copy stops reading once that stream's cap is full.
//! Why:
//! This is where the cap is decided for a stream:
//! the loop stops reading and writing once the count is full,
//! so nothing past the cap reaches a file on disk.
//! One stream's copy is the whole of that decision,
//! and a second stream is a second copy of it with a count of its own,
//! which is why the count lives here rather than in the loop that waits on both pipes.
//! The copy is written so a unit test can hand it a byte slice and a buffer instead of a pipe,
//! which is the only way to show a byte boundary exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passing-the-output-on.ts
//! export type Stepping = { kind: 'carried' } | { kind: 'ended' } | { kind: 'passed-the-cap' } | { kind: 'interrupted' } | { kind: 'failed'; error: Error };
//! export function step(passing: Passing, buffer: Uint8Array): Stepping { ... }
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
/// `pub const READ_CHUNK: usize = 64 * 1024;` is the most bytes read from the tool at once.
/// The siblings a reader might expect are `u32` (not a memory length) and `u64` (a byte count on a pipe here,
/// not a length of memory);
/// `usize` is what a slice length and `Read::read` take.
/// Why:
/// 64 KiB is the size of a Linux pipe buffer (`/proc/sys/fs/pipe-max-size` is 1,048,576 and the default is 65,536
/// bytes),
/// so one full pipe is one read and one write,
/// and the copy adds no partial buffers of its own.
/// The loop that waits on both pipes borrows the same figure for the buffer it hands each copy in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const READ_CHUNK = 64 * 1024;
/// ```
pub const READ_CHUNK: usize = 64 * 1024;

/// What:
/// `pub enum Stepping` says what one step of a copy did:
/// it carried some bytes on (`Carried`),
/// the stream ended (`Ended`),
/// the stream passed its cap (`PassedTheCap`),
/// a signal arrived before any byte did (`Interrupted`),
/// or the bytes could not be written or read (`Failed`,
/// carrying the system's error).
/// Why:
/// The caller has to tell these apart rather than collapse them into one number:
/// it asks a stream that is still going for more,
/// it stops asking a stream that ended,
/// it ends the whole run at a cap,
/// it carries a signal to the tool,
/// and it prints what a delivery failed on.
/// `Ended` and `PassedTheCap` are the pair a reader of the cap most needs apart:
/// a stream of exactly the cap ended,
/// and a stream past it did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stepping = { kind: 'carried' } | { kind: 'ended' } | { kind: 'passed-the-cap' } | { kind: 'interrupted' } | { kind: 'failed'; error: Error };
/// ```
#[derive(Debug)]
pub enum Stepping {
    /// Some bytes were read from the stream and are now on the caller's stream.
    Carried,
    /// The stream ended:
    /// the tool printed no more of it.
    Ended,
    /// The stream printed past its cap;
    /// exactly the cap was passed on and the rest was dropped.
    PassedTheCap,
    /// A signal arrived before any byte did,
    /// so the step stopped without an answer.
    ///
    /// The caller carries the signal to the tool and asks for more of the stream.
    Interrupted,
    /// The bytes could not be written to the caller's stream,
    /// or could not be read from the tool.
    Failed(
        /// The system's own answer for what went wrong,
        /// whose kind tells a reader that left apart from a disk that filled.
        io::Error,
    ),
}

/// What:
/// `enum Taken` is the four answers one read from the tool gives:
/// some bytes (`Data`,
/// with how many),
/// the end of the stream (`End`),
/// an interruption by a signal (`Interrupted`,
/// which is not an end),
/// or a failure (`Failed`,
/// carrying the system's error).
/// Why:
/// `Read::read` answers a `Result<usize, io::Error>` in which `Ok(0)` means the end and `Interrupted` means "ask
/// again",
/// and those three meanings plus an error are what one step needs to tell apart.
/// The type is private because only this file's step reads it.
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
    /// The stream ended:
    /// the tool printed no more of it.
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
/// `pub struct Passing<'a>` is one stream's copy:
/// the tool's end (`from`),
/// the caller's stream (`to`),
/// the cap,
/// how many bytes have been passed on so far,
/// and whether the stream ended.
/// Why:
/// The count is what the cap is compared with,
/// and it must survive between the steps of one run,
/// including a step a signal cut short,
/// or a signal would let the shadow pass more than the cap.
/// `ended` is kept rather than the copy being dropped,
/// because a copy that ended still owes its caller a flush.
///
/// Gotcha:
/// `&'a mut dyn Read` is Rust's "some value that has `read`,
/// borrowed for changes for the length of `'a`":
/// the translation to TS is an interface parameter,
/// and the `'a` is the promise that the borrow ends with the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passing = { from: Readable; to: Writable; cap: number; passed: number; ended: boolean };
/// ```
pub struct Passing<'a> {
    /// The tool's side of one stream,
    /// read from.
    from: &'a mut dyn Read,
    /// The caller's side of that stream,
    /// written to.
    to: &'a mut dyn Write,
    /// The most bytes of this stream that may be passed on.
    cap: u64,
    /// The bytes of this stream passed on so far.
    passed: u64,
    /// Whether this stream has ended.
    ended: bool,
}

/// The behaviour of one stream's copy.
impl<'a> Passing<'a> {
    /// What:
    /// `pub fn new(from, to, cap) -> Passing` starts a copy of one stream with nothing passed on yet.
    /// Why:
    /// The caller has the two streams and the cap,
    /// and the count must start at zero for the cap to mean bytes of this run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newPassing = (from: Readable, to: Writable, cap: number): Passing => ({ from, to, cap, passed: 0, ended: false });
    /// ```
    pub fn new(
        from: &'a mut dyn Read,
        to: &'a mut dyn Write,
        cap: u64,
    ) -> Passing<'a> {
        // What:     This record literal is the return value: the two borrowed streams, the cap, a count of zero and a
        // stream that has not ended.
        // Why:      Nothing has been passed on when the copy starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { from, to, cap, passed: 0, ended: false };
        // ```
        return Passing {
            from,
            to,
            cap,
            passed: 0,
            ended: false,
        };
    }

    /// What:
    /// `pub fn has_ended(&self) -> bool` answers whether this stream ended,
    /// which is what says the loop has nothing more to wait for on it.
    /// Why:
    /// A stream that ended has no pipe left to watch,
    /// and waiting on it would be a wait nothing can end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const hasEnded = (passing: Passing): boolean => passing.ended;
    /// ```
    pub fn has_ended(&self) -> bool {
        // What:     `self.ended` is the flag the step below sets when its read answered the end of the stream.
        // Why:      One field answers the question, so the loop asks it in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return passing.ended;
        // ```
        return self.ended;
    }

    /// What:
    /// `pub fn passed_on(&self) -> u64` answers how many bytes of this stream reached the caller,
    /// which is the count the cap is compared with.
    /// Why:
    /// A unit test asserts what survived a signal by this number;
    /// the run itself reads it only inside `step`,
    /// where the next read's size is the cap minus it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const passedOn = (passing: Passing): number => passing.passed;
    /// ```
    #[cfg(test)]
    pub fn passed_on(&self) -> u64 {
        // What:     `self.passed` is the running count the step adds to after every write.
        // Why:      The cap is compared with this count, so it is the one number that says how much passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return passing.passed;
        // ```
        return self.passed;
    }

    /// What:
    /// `pub fn step(&mut self, buffer: &mut [u8]) -> Stepping` reads one chunk of this stream and writes it on,
    /// and answers what that step did.
    /// Why:
    /// The caller waits on both pipes and then asks the stream that has bytes for one step,
    /// which is what keeps the count of one stream from being mixed with the other's;
    /// and a step is also the whole boundary rule:
    /// while the count is under the cap it reads at most what is left of it,
    /// and once the count is exactly the cap it reads one more byte to decide between an end and a cut.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function step(passing: Passing, buffer: Uint8Array): Stepping {
    ///   if (passing.ended) return { kind: 'ended' };
    ///   if (passing.passed === passing.cap) return oneMoreByteDecides(passing);
    ///   const wanted = Math.min(Number(passing.cap - passing.passed), buffer.length);
    ///   const taken = takeInto(passing, wanted, buffer);
    ///   if (taken.kind === 'data') { writeAll(passing.to, buffer.subarray(0, taken.length)); passing.passed += taken.length; return { kind: 'carried' }; }
    ///   if (taken.kind === 'end') { passing.ended = true; return { kind: 'ended' }; }
    ///   if (taken.kind === 'interrupted') return { kind: 'interrupted' };
    ///   return { kind: 'failed', error: taken.error };
    /// }
    /// ```
    pub fn step(
        &mut self,
        buffer: &mut [u8],
    ) -> Stepping {
        // What:     `if self.ended` answers a stream that has already ended, so no read is asked of its closed pipe.
        // Why:      The loop stops watching an ended stream, but a step is reachable from a control too, and a read on
        // a closed pipe is not what this copy should do twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passing.ended) return { kind: 'ended' };
        // ```
        if self.ended {
            return Stepping::Ended;
        }
        // What:     `self.passed == self.cap` asks whether the cap is exactly full.
        // Why:      Only a byte still unread can decide between a stream that ended at the cap and one that did not,
        // so the question is asked in one place (`one_more_byte_decides`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passing.passed === passing.cap) return oneMoreByteDecides(passing);
        // ```
        if self.passed == self.cap {
            return self.one_more_byte_decides();
        }
        // What:     `self.cap - self.passed` is how many bytes of this stream may still be passed on, kept as `u64`
        // because both sides are byte counts.
        // Why:      The read below must never ask for more than that, or the shadow would print past the cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = passing.cap - passing.passed;
        // ```
        let remaining: u64 = self.cap - self.passed;
        // What:     `usize::try_from(remaining)` turns the remaining byte count into a length, `.unwrap_or(READ_CHUNK)`
        // substitutes the chunk length when the count does not fit a `usize` (only a machine whose memory is narrower
        // than its byte counts, which cannot happen on Linux), and `.min(buffer.len())` keeps the read inside the buffer
        // the caller handed over.
        // Why:      `Read::read` takes a buffer length, and the smallest of the three is what the last read before the
        // cap may take.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wanted = Math.min(Number(remaining), buffer.length);
        // ```
        let wanted: usize = usize::try_from(remaining)
            .unwrap_or(READ_CHUNK)
            .min(buffer.len());
        // What:     `self.take_into(wanted, buffer)` reads at most `wanted` bytes into the borrowed buffer, and the
        // `match` picks the branch for each of the four answers.
        // Why:      One place decides what a read meant, so each branch below only says what the step did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = takeInto(passing, wanted, buffer);
        // ```
        return match self.take_into(wanted, buffer) {
            Taken::Data(taken) => {
                // What:     `self.to.write_all(&buffer[..taken])` writes the first `taken` bytes of the buffer to the
                // caller and keeps going until all of them are written; `&buffer[..taken]` borrows exactly those bytes.
                // Why:      A partial write would leave the caller's file with a hole in the middle of the stream.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeAll(passing.to, buffer.subarray(0, taken));
                // ```
                if let Err(error) = self.to.write_all(&buffer[..taken]) {
                    return Stepping::Failed(error);
                }
                // What:     `self.passed += taken as u64` adds the bytes just written to this stream's running count.
                // Why:      The next step's `wanted` is this stream's cap minus this count, which is what keeps the total
                // at or under the cap.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // passing.passed += taken;
                // ```
                self.passed += taken as u64;
                Stepping::Carried
            }
            Taken::End => {
                // What:     `self.ended = true` records that this stream printed no more, and `Stepping::Ended` answers
                // the caller with it.
                // Why:      The loop asks `has_ended` before it waits on a stream, so a recorded end is a pipe it no
                // longer watches.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // passing.ended = true; return { kind: 'ended' };
                // ```
                self.ended = true;
                Stepping::Ended
            }
            // What:     `Taken::Interrupted` is a read a signal cut short, and the step answers it as such instead of
            // asking again.
            // Why:      The caller is the one holding the tool's process number, so only it can carry the signal on;
            // asking again here would swallow the stop for as long as the tool stays quiet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (taken.kind === 'interrupted') return { kind: 'interrupted' };
            // ```
            Taken::Interrupted => Stepping::Interrupted,
            Taken::Failed(error) => Stepping::Failed(error),
        };
    }

    /// What:
    /// `fn one_more_byte_decides(&mut self) -> Stepping` asks the tool for one more byte once this stream's count is
    /// exactly the cap:
    /// no byte means the stream ended at the cap (`Ended`),
    /// a byte means it did not (`PassedTheCap`).
    /// Why:
    /// A stream of exactly the cap is not past it,
    /// and cutting that stream would lose nothing but would report a stop that did not happen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneMoreByteDecides(passing: Passing): Stepping {
    ///   const one = new Uint8Array(1);
    ///   const taken = read(passing.from, one);
    ///   if (taken === 0) { passing.ended = true; return { kind: 'ended' }; }
    ///   return { kind: 'passed-the-cap' };
    /// }
    /// ```
    fn one_more_byte_decides(&mut self) -> Stepping {
        // What:     `[0; 1]` is a one-byte array: the room to receive the byte that decides whether the stream ended
        // at the cap.
        // Why:      Reading one byte is the least the shadow can take to answer that question, and that byte is not
        // passed on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const one = new Uint8Array(1);
        // ```
        let mut one: [u8; 1] = [0; 1];
        // What:     This tail is the answer for the byte that decides: `Ok(0)` is the end of the stream at the cap,
        // `Ok(_)` is a byte past it,
        // an interruption is carried by the caller and the step is then asked again, and any other error is a failed
        // delivery.
        // Why:      One read answers the question, so no loop is needed here; the caller's loop asks for the copy to go
        // on after carrying a signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return oneReadDecides(passing, one);
        // ```
        return match self.from.read(&mut one) {
            Ok(0) => {
                // What:         `self.ended = true` records the end this read found, and `Stepping::Ended` answers it.
                // Why:          A stream that ended at exactly the cap never reaches the cap's cut, so the caller must
                // read it as complete and not as stopped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // passing.ended = true; return { kind: 'ended' };
                // ```
                self.ended = true;
                Stepping::Ended
            }
            Ok(_) => Stepping::PassedTheCap,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Stepping::Interrupted,
            Err(error) => Stepping::Failed(error),
        };
    }

    /// What:
    /// `fn take_into(&mut self, wanted: usize, buffer: &mut [u8]) -> Taken` reads at most `wanted` bytes of this
    /// stream into `buffer` and says which of the four things happened.
    /// Why:
    /// The three meanings `Read::read` packs into one answer (`Ok(0)` is the end,
    /// `Ok(n)` is data,
    /// `Interrupted` is "ask again") are told apart here once,
    /// so the step reads as a list of cases.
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
        // `self.from.read(...)` is the trait's read of this stream's pipe.
        // Why:      A read must be given a window no longer than what may still be passed on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read(passing.from, buffer.subarray(0, wanted));
        // ```
        return match self.from.read(&mut buffer[..wanted]) {
            // What:     `Ok(0)` is a read of nothing: the tool closed its end of this stream's pipe and printed no
            // more of it.
            // Why:      That is the end of a stream, not a failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (taken === 0) return { kind: 'end' };
            // ```
            Ok(0) => Taken::End,
            // What:     `Ok(taken)` is `taken` bytes now sitting in the buffer.
            // Why:      The step writes exactly those bytes on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'data', length: taken };
            // ```
            Ok(taken) => Taken::Data(taken),
            // What:     `Err(error) if error.kind() == io::ErrorKind::Interrupted` is a read a signal cut short before
            // any byte arrived.
            // Why:      It is not the end of the stream: the tool is still writing, so the step must be asked again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'EINTR') return { kind: 'interrupted' };
            // ```
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Taken::Interrupted,
            Err(error) => Taken::Failed(error),
        };
    }

    /// What:
    /// `pub fn hand_over(&mut self) -> Option<io::Error>` flushes the caller's stream and answers the failure when the
    /// flush failed.
    /// Why:
    /// Standard output is buffered,
    /// so a complete answer that does not end in a newline would sit in the shadow's own buffer and reach the file
    /// short;
    /// and a writer that accepted every byte and then could not hand them over left the caller with an answer that
    /// looks complete,
    /// which is the failure this crate exists to prevent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const handOver = (passing: Passing): Error | undefined => { try { flush(passing.to); } catch (error) { return error; } return undefined; };
    /// ```
    pub fn hand_over(&mut self) -> Option<io::Error> {
        // What:     `if let Err(error) = self.to.flush()` runs the block when the writer could not hand over what it
        // held; `self.to` is the borrowed writer and `.flush()` is the trait's method.
        // Why:      The caller would otherwise hold a stream that is short with nothing saying so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (flushFails) return error;
        // ```
        if let Err(error) = self.to.flush() {
            // What:         `Some(error)` hands the system's own answer back, which the caller prints.
            // Why:          A reader learns what the stream failed on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return error;
            // ```
            return Some(error);
        }
        // What:     `None` is the absent case of `Option`, which says the flush succeeded.
        // Why:      A flush that worked is not an answer the caller must read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
}

/// The unit tests of the copy and the byte boundary.
#[cfg(test)]
#[path = "passing_the_output_on_tests.rs"]
mod tests;
