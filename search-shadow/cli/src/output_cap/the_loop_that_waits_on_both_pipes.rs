//! What:
//! The loop that copies a tool's two streams at once:
//! it waits for whichever pipe has bytes,
//! copies that stream on through its own count,
//! and ends the copy when both streams have ended or when either stream passes its cap.
//! Why:
//! Two pipes need one thread that waits on both.
//! A loop that read one stream to its end first would deadlock against a tool that wrote the other stream
//! until the shadow read it:
//! a tool that writes 64 KiB of standard error while the shadow waits on standard output has filled that pipe,
//! so it blocks,
//! and the shadow waits for bytes that cannot come.
//! So the wait is the kernel's (`poll`),
//! and what it says decides which stream takes the next step.
//! One thread also keeps the counter of each stream in one place:
//! a stream that passes its cap ends the whole copy,
//! because the cap's promise is that the run ends and both of the tool's pipes close.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-loop-that-waits-on-both-pipes.ts
//! export type Forwarding = { kind: 'complete' } | { kind: 'capped'; stream: Stream } | { kind: 'failed'; error: Error } | { kind: 'interrupted' };
//! export function copyUntilACapOrAnEnd(streams: Array<Passing | null>, wait: Wait): Forwarding { ... }
//! ```

/// Imports `io` for the error type and its kinds,
/// which decide whether a reader left or the output could not be delivered.
use std::io;

/// Imports the borrowed read and write traits a stream's copy is built from,
/// and the descriptor type the wait watches.
use std::io::{
    Read,
    Write,
};

/// Imports `RawFd`,
/// the number the system names an open pipe by.
use std::os::unix::io::RawFd;

/// Imports the copy of one stream,
/// its answer to a step,
/// and the chunk size the buffer holds.
use super::passing_the_output_on::{
    Passing,
    READ_CHUNK,
    Stepping,
};

/// Imports the two streams and their names,
/// because a copy that ends at a cap has to answer which stream passed it.
use super::the_two_streams_of_a_tool::{
    STREAMS,
    Stream,
};

/// What:
/// `const NO_DESCRIPTOR: RawFd = -1;` is the number a watched entry carries when that stream is not being copied.
/// The siblings a reader might expect are `0` and `Option<RawFd>`:
/// `0` is standard input,
/// which would then be watched,
/// and `Option<RawFd>` is the wait's own argument,
/// which `poll` cannot read.
/// Why:
/// `poll(2)` ignores an entry whose descriptor is negative,
/// so a stream that ended keeps its place in the list of two and is watched by nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_DESCRIPTOR = -1;
/// ```
const NO_DESCRIPTOR: RawFd = -1;

/// What:
/// `const NO_DEADLINE: libc::c_int = -1;` is the timeout the wait is given:
/// none.
/// Why:
/// The shadow's own bound is the stop's five seconds and the caller's signals,
/// not a poll timeout;
/// a timeout here would turn a quiet tool into a busy loop that asks the kernel about both pipes forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_DEADLINE = -1;
/// ```
const NO_DEADLINE: libc::c_int = -1;

/// What:
/// `const WATCHED: usize = 2;` is how many pipes one wait watches.
/// Why:
/// `poll` takes the length of the array it is given,
/// and a length that disagreed with the array would read past it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WATCHED = 2;
/// ```
const WATCHED: usize = 2;

/// What:
/// `pub enum Forwarding` says how passing the tool's two streams on ended:
/// every byte of both arrived (`Complete`),
/// one stream passed its cap (`Capped`,
/// carrying which one),
/// or the bytes could not be written or read (`Failed`,
/// carrying the system's error),
/// or a signal arrived before any byte did (`Interrupted`).
/// Why:
/// The caller ends the run differently in each case:
/// it waits for a tool that finished,
/// it stops a tool the cap caught and says which stream passed,
/// it reports a failed delivery and keeps the tool's own status,
/// and it carries a signal to the tool.
/// The four must be told apart rather than collapsed into one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Forwarding = { kind: 'complete' } | { kind: 'capped'; stream: Stream } | { kind: 'failed'; error: Error } | { kind: 'interrupted' };
/// ```
#[derive(Debug)]
pub enum Forwarding {
    /// Every byte of both streams reached the caller,
    /// and neither stream printed more than its cap.
    Complete,
    /// One stream printed past its cap;
    /// exactly its cap was passed on,
    /// the rest of that stream was dropped,
    /// and the other stream stopped where the copy stopped.
    Capped(
        /// Which stream passed its cap,
        /// which the line that is printed names.
        Stream,
    ),
    /// A stream could not be written to the caller,
    /// or could not be read from the tool.
    Failed(
        /// The system's own answer for what went wrong,
        /// whose kind tells a reader that left apart from a disk that filled.
        io::Error,
    ),
    /// A signal arrived before any byte did,
    /// so the copy stopped without an answer.
    ///
    /// The caller carries the signal to the tool and asks for more of both streams.
    Interrupted,
}

/// What:
/// `pub struct InFlight<'a>` is one stream being copied:
/// its copy and the pipe's own descriptor.
/// Why:
/// The wait needs the descriptor and the step needs the copy,
/// and a stream the loop gave up on is the absent case of the `Option` that holds this record.
/// Gotcha:
/// The descriptor is the pipe's number and not the copy's own:
/// a unit test hands the copy a byte slice,
/// which has no descriptor,
/// and the wait it hands the loop reads none,
/// so a number that names no pipe is all a test needs to pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InFlight = { passing: Passing; descriptor: RawFd };
/// ```
pub struct InFlight<'a> {
    /// The copy of this stream.
    passing: Passing<'a>,
    /// The pipe this stream's bytes arrive on.
    descriptor: RawFd,
}

/// What the loop asks of one stream in flight.
impl<'a> InFlight<'a> {
    /// What:
    /// `pub fn new(from, to, cap, descriptor) -> InFlight` starts one stream's copy with the pipe it is read from,
    /// the caller's stream it is written to,
    /// its cap and that pipe's descriptor.
    /// Why:
    /// The loop builds one of these per stream the decision capped,
    /// and every value must be there before the first wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newInFlight = (from, to, cap, descriptor): InFlight => ({ passing: newPassing(from, to, cap), descriptor });
    /// ```
    pub fn new(
        from: &'a mut dyn Read,
        to: &'a mut dyn Write,
        cap: u64,
        descriptor: RawFd,
    ) -> InFlight<'a> {
        // What:     `Passing::new(from, to, cap)` is this stream's copy and `descriptor` is the pipe it reads.
        // Why:      One record keeps the two together, so the wait and the step cannot be given different streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { passing: newPassing(from, to, cap), descriptor };
        // ```
        return InFlight {
            passing: Passing::new(from, to, cap),
            descriptor,
        };
    }

    /// What:
    /// `pub fn descriptor(&self) -> RawFd` is the pipe this stream's bytes arrive on.
    /// Why:
    /// The wait is given it,
    /// and a stream that ended is the one whose descriptor the wait must not be given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const descriptor = (inFlight: InFlight): RawFd => inFlight.descriptor;
    /// ```
    pub fn descriptor(&self) -> RawFd {
        // What:     `self.descriptor` is the number the record was built with.
        // Why:      The wait watches exactly the pipes the copy reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return inFlight.descriptor;
        // ```
        return self.descriptor;
    }

    /// What:
    /// `pub fn has_ended(&self) -> bool` answers whether this stream printed no more.
    /// Why:
    /// A stream that ended is not waited on and not stepped,
    /// and a stream that is quiet but open is both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const hasEnded = (inFlight: InFlight): boolean => inFlight.passing.ended;
    /// ```
    pub fn has_ended(&self) -> bool {
        // What:     `self.passing.has_ended()` is the copy's own record of the end its last read found.
        // Why:      The end is a fact of the copy and not of the loop, so one place holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return inFlight.passing.ended;
        // ```
        return self.passing.has_ended();
    }

    /// What:
    /// `fn step(&mut self, buffer: &mut [u8]) -> Stepping` takes one step of this stream's copy,
    /// writing into the buffer the loop owns.
    /// Why:
    /// One buffer is handed to both streams in turn,
    /// so two streams do not need 128 KiB of stack and the loop keeps the memory of the copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = (inFlight: InFlight, buffer: Uint8Array): Stepping => stepStream(inFlight.passing, buffer);
    /// ```
    fn step(
        &mut self,
        buffer: &mut [u8],
    ) -> Stepping {
        // What:     `self.passing.step(buffer)` is the copy's one step, with this stream's own count and cap.
        // Why:      The rule that stops at a byte count lives in the copy, so the loop cannot invent a second one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stepStream(inFlight.passing, buffer);
        // ```
        return self.passing.step(buffer);
    }

    /// What:
    /// `fn hand_over(&mut self) -> Option<io::Error>` flushes the caller's stream of this stream's copy.
    /// Why:
    /// Every path of the loop ends with both caller's streams flushed,
    /// so a short buffer in the shadow's own memory cannot pass for a short answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const handOver = (inFlight: InFlight): Error | undefined => handOverStream(inFlight.passing);
    /// ```
    fn hand_over(&mut self) -> Option<io::Error> {
        // What:     `self.passing.hand_over()` answers the failure of the flush, or nothing.
        // Why:      The loop only has to pass that answer on as a failed copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handOverStream(inFlight.passing);
        // ```
        return self.passing.hand_over();
    }
}

/// What:
/// `pub struct Ready` says which of the two streams the wait found bytes on.
/// The siblings a reader might expect are `Vec<Stream>` (which allocates a list of at most two)
/// and a count alone (which would not say which stream).
/// Why:
/// One wait can find both streams ready,
/// and the loop then steps both in the fixed order `STREAMS` gives,
/// so a run of the same bytes copies them the same way every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ready = { standardOutput: boolean; standardError: boolean };
/// ```
#[derive(Debug)]
pub struct Ready {
    /// Whether the tool's standard output has bytes to read.
    pub standard_output: bool,
    /// Whether the tool's standard error has bytes to read.
    pub standard_error: bool,
}

/// What:
/// `pub fn wait_on_pipes(standard_output: Option<RawFd>, standard_error: Option<RawFd>) -> io::Result<Ready>`
/// blocks until one of the given pipes has bytes or has ended,
/// and answers which of them can be read.
/// Why:
/// This is the one call that keeps the copy from blocking on a stream the tool is not writing:
/// the kernel answers which pipe has bytes,
/// and only that stream is read.
/// A signal interrupts it rather than being swallowed,
/// which is how `kill <pid>` and `timeout` still end the search.
/// Gotcha:
/// The timeout is none,
/// so this call returns only when a pipe has something to say or a signal arrives;
/// a pipe whose writing end closed answers `POLLHUP`,
/// which is an end the step then reads as `Ok(0)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitOnPipes(standardOutput: RawFd | undefined, standardError: RawFd | undefined): Ready {
///   const watched = [{ fd: standardOutput ?? -1, events: POLLIN, revents: 0 }, { fd: standardError ?? -1, events: POLLIN, revents: 0 }];
///   const answered = poll(watched, -1);
///   if (answered < 0) throw new Error(lastOsError());
///   return { standardOutput: watched[0].revents !== 0, standardError: watched[1].revents !== 0 };
/// }
/// ```
pub fn wait_on_pipes(
    standard_output: Option<RawFd>,
    standard_error: Option<RawFd>,
) -> io::Result<Ready> {
    // What:     This array is the two entries `poll` reads: each descriptor it watches, the event it waits for
    // (`POLLIN`, bytes to read) and the events it answered into `revents`, which starts as zero.
    // Why:      An entry of `fd: -1` is one `poll` ignores, which is what a stream that ended contributes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watched = [{ fd: standardOutput ?? -1, events: POLLIN, revents: 0 }, { fd: standardError ?? -1, events: POLLIN, revents: 0 }];
    // ```
    let mut watched: [libc::pollfd; WATCHED] = [
        libc::pollfd {
            fd: standard_output.unwrap_or(NO_DESCRIPTOR),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: standard_error.unwrap_or(NO_DESCRIPTOR),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    // What:     `libc::poll(...)` blocks on the two entries with no deadline and answers how many of them have
    // something to say, which the two checks below read.
    // Why:      The call is `unsafe` because a wrong count would read past the array;
    // `WATCHED` is that array's own length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = poll(watched, -1);
    // ```
    let answered: libc::c_int =
        unsafe { libc::poll(watched.as_mut_ptr(), WATCHED as libc::nfds_t, NO_DEADLINE) };
    // What:     `answered < 0` is the system refusing to answer, and `io::Error::last_os_error()` is its own reason,
    // whose kind is `Interrupted` when a signal arrived.
    // Why:      The caller tells a signal apart from a broken pipe by that kind, so the reason must be the kernel's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answered < 0) throw new OsError(lastOsError());
    // ```
    if answered < 0 {
        return Err(io::Error::last_os_error());
    }
    // What:     `answered == 0` is a wait that found nothing with no deadline, which no pipe can produce:
    // it is the state the caller must not read as "nothing to read yet", because the loop would ask again forever.
    // Why:      An unreachable answer becomes an error rather than a silent spin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answered === 0) throw new Error('the wait answered without a deadline');
    // ```
    if answered == 0 {
        return Err(io::Error::other(
            "the wait on the tool's two pipes answered that neither has anything to say, and it was given no deadline",
        ));
    }
    // What:     `revents != 0` for an entry is that pipe having bytes, or having ended, or failing;
    // both are read by the step that follows, which reads zero bytes for an end.
    // Why:      Waiting for `POLLIN` alone would miss a pipe whose writing end closed with no byte left in it,
    // and the copy would never learn that the stream ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { standardOutput: watched[0].revents !== 0, standardError: watched[1].revents !== 0 };
    // ```
    return Ok(Ready {
        standard_output: watched[0].revents != 0,
        standard_error: watched[1].revents != 0,
    });
}

/// What:
/// `pub fn copy_until_a_cap_or_an_end(standard_output, standard_error, wait) -> Forwarding` runs the copy of both
/// streams to its end and flushes each caller's stream before it answers.
/// Why:
/// It is the one call the capped run makes for the whole copy,
/// and one place must own three things:
/// that both streams are copied while both are open,
/// that every path flushes what reached the caller,
/// and that the answer says which stream passed its cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyUntilACapOrAnEnd(standardOutput, standardError, wait): Forwarding {
///   const streams = [standardOutput, standardError];
///   const found = copyTheStreamsThatHaveBytes(streams, wait);
///   return handOverEveryStream(streams, found);
/// }
/// ```
pub fn copy_until_a_cap_or_an_end<'a>(
    standard_output: Option<&mut InFlight<'a>>,
    standard_error: Option<&mut InFlight<'a>>,
    wait: &dyn Fn(Option<RawFd>, Option<RawFd>) -> io::Result<Ready>,
) -> Forwarding {
    // What:     This array is one cell per stream, placed by `Stream::index`, so the wait and the steps read the same
    // record for a stream.
    // Why:      A stream that the decision did not cap is the absent case, and a stream that ended stays present
    // because it still owes its caller a flush.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const streams = [standardOutput, standardError];
    // ```
    let mut streams: [Option<&mut InFlight<'a>>; 2] = [standard_output, standard_error];
    // What:     `copy_the_streams_that_have_bytes(...)` is the loop itself, and its answer is kept so the flush can
    // replace it only when the flush fails.
    // Why:      The two steps are separate so the flush happens exactly once on every path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = copyTheStreamsThatHaveBytes(streams, wait);
    // ```
    let found: Forwarding = copy_the_streams_that_have_bytes(&mut streams, wait);
    // What:     This tail hands the answer to `hand_over_every_stream`, which flushes and answers.
    // Why:      A failed flush is a stream that did not arrive, and only the flush can see it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return handOverEveryStream(streams, found);
    // ```
    return hand_over_every_stream(&mut streams, found);
}

/// What:
/// `fn copy_the_streams_that_have_bytes(streams, wait) -> Forwarding` is the loop:
/// wait for the pipes that can be read,
/// step each of those streams once,
/// and answer as soon as a stream ends the run.
/// Why:
/// The wait decides which stream is stepped,
/// so no read can block on a stream the tool is not writing,
/// and a stream that passed its cap ends the run before the other stream is stepped again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyTheStreamsThatHaveBytes(streams, wait): Forwarding {
///   const buffer = new Uint8Array(READ_CHUNK);
///   while (true) {
///     const descriptors = streams.map((stream) => (stream === null || stream.ended ? undefined : stream.descriptor));
///     if (descriptors.every((descriptor) => descriptor === undefined)) return { kind: 'complete' };
///     const ready = wait(descriptors[0], descriptors[1]);
///     for (const stream of STREAMS) { ...step... }
///   }
/// }
/// ```
fn copy_the_streams_that_have_bytes<'a>(
    streams: &mut [Option<&mut InFlight<'a>>; 2],
    wait: &dyn Fn(Option<RawFd>, Option<RawFd>) -> io::Result<Ready>,
) -> Forwarding {
    // What:     `[0; READ_CHUNK]` is the 65,536-byte room both streams are read into, one turn at a time.
    // Why:      One buffer for both streams keeps the loop's stack small, and the chunk is the whole of a pipe
    // buffer, so one read is one write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array(READ_CHUNK);
    // ```
    let mut buffer: [u8; READ_CHUNK] = [0; READ_CHUNK];
    loop {
        // What:     This array is one watched descriptor per stream, and `None` is a stream that ended or that this
        // run did not cap.
        // Why:      The wait must be given only the pipes that can still have something to say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptors: Array<RawFd | undefined> = [undefined, undefined];
        // ```
        let mut descriptors: [Option<RawFd>; 2] = [None, None];
        // What:     `running` counts the streams still worth waiting on, and the block below fills it in.
        // Why:      Both streams ended is the one answer that needs no wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let running = 0;
        // ```
        let mut running: usize = 0;
        for stream in STREAMS {
            // What:         `streams[stream.index()].as_ref()` is this stream's cell borrowed for a look, and the
            // `let` chain enters only for a stream that is there and has not ended.
            // Why:          A stream that ended has no bytes left to wait for, and waiting on it would be a wait
            // nothing can end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (streams[stream.index()] !== null && !streams[stream.index()].ended) { descriptors[stream.index()] = streams[stream.index()].descriptor; running += 1; }
            // ```
            if let Some(in_flight) = streams[stream.index()].as_ref()
                && !in_flight.has_ended()
            {
                descriptors[stream.index()] = Some(in_flight.descriptor());
                running += 1;
            }
        }
        // What:     `running == 0` is both streams ended, which is the complete answer.
        // Why:      Asking the wait about no pipe at all would be the one state `wait_on_pipes` refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (running === 0) return { kind: 'complete' };
        // ```
        if running == 0 {
            return Forwarding::Complete;
        }
        // What:     `wait(...)` blocks until a pipe has something to say, and its answer names the streams that can
        // be read; an interrupted wait is the caller's signal, and any other error is a failed copy.
        // Why:      A signal must reach the tool through the caller, so the loop answers it rather than asking again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let ready: Ready;
        // try { ready = wait(descriptors[0], descriptors[1]); } catch (error) { return error.code === 'EINTR' ? { kind: 'interrupted' } : { kind: 'failed', error }; }
        // ```
        let ready: Ready = match wait(descriptors[0], descriptors[1]) {
            Ok(ready) => ready,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                return Forwarding::Interrupted;
            }
            Err(error) => return Forwarding::Failed(error),
        };
        for stream in STREAMS {
            // What:         This stream's cell borrowed for changes, or a skip when the decision did not cap it.
            // Why:          A stream this run does not copy has nothing to step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const inFlight = streams[stream.index()]; if (inFlight === null) continue;
            // ```
            let Some(in_flight) = streams[stream.index()].as_mut() else {
                continue;
            };
            // What:         `in_flight.has_ended()` skips a stream the wait did not watch.
            // Why:          A step on an ended stream would read a pipe that printed its last byte already.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (inFlight.ended) continue;
            // ```
            if in_flight.has_ended() {
                continue;
            }
            // What:         `can_be_read` is what the wait said about this stream, read from the answer by stream.
            // Why:          The loop steps only the streams the kernel named, which is what keeps every read from
            // blocking.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const canBeRead = stream === 'standard-output' ? ready.standardOutput : ready.standardError;
            // ```
            let can_be_read: bool = match stream {
                Stream::StandardOutput => ready.standard_output,
                Stream::StandardError => ready.standard_error,
            };
            if !can_be_read {
                continue;
            }
            // What:         `in_flight.step(&mut buffer)` is one read of this stream and the write of what it gave;
            // the `match` ends the copy on a cap, a signal or a failure, and goes on after a carried chunk or an end.
            // Why:          The answer is this stream's own, so a cap is reported with the stream that passed it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stepped = inFlight.step(buffer);
            // if (stepped.kind === 'passed-the-cap') return { kind: 'capped', stream };
            // if (stepped.kind === 'interrupted') return { kind: 'interrupted' };
            // if (stepped.kind === 'failed') return { kind: 'failed', error: stepped.error };
            // ```
            match in_flight.step(&mut buffer) {
                Stepping::Carried => {}
                Stepping::Ended => {}
                Stepping::PassedTheCap => return Forwarding::Capped(stream),
                Stepping::Interrupted => return Forwarding::Interrupted,
                Stepping::Failed(error) => return Forwarding::Failed(error),
            }
        }
    }
}

/// What:
/// `fn hand_over_every_stream(streams, found) -> Forwarding` flushes each caller's stream and answers `found`,
/// or the flush's failure.
/// Why:
/// Every path of the copy ends here,
/// so one place makes the promise that what the copy wrote reached the caller,
/// and a stream that ended keeps its own flush because a copy that ended still wrote to a buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverEveryStream(streams, found): Forwarding {
///   for (const stream of STREAMS) { const inFlight = streams[stream.index()]; if (inFlight === null) continue; const error = inFlight.handOver(); if (error !== undefined) return { kind: 'failed', error }; }
///   return found;
/// }
/// ```
fn hand_over_every_stream<'a>(
    streams: &mut [Option<&mut InFlight<'a>>; 2],
    found: Forwarding,
) -> Forwarding {
    for stream in STREAMS {
        // What:         This stream's cell borrowed for changes, or a skip when this run does not copy that stream.
        // Why:          A stream that was never piped has nothing this process wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inFlight = streams[stream.index()]; if (inFlight === null) continue;
        // ```
        let Some(in_flight) = streams[stream.index()].as_mut() else {
            continue;
        };
        // What:         `in_flight.hand_over()` answers the flush's failure, and the block below answers the copy with
        // it instead of `found`.
        // Why:          A flush that failed is a stream the caller did not get, whatever the copy read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = inFlight.handOver(); if (error !== undefined) return { kind: 'failed', error };
        // ```
        if let Some(error) = in_flight.hand_over() {
            return Forwarding::Failed(error);
        }
    }
    // What:     `found` is the answer the copy itself reached, and it is what this function answers when every flush
    // worked.
    // Why:      The copy's answer is the run's answer, and a flush is a step that can only take it away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    return found;
}

/// The unit tests of the loop,
/// the wait and the answer.
#[cfg(test)]
#[path = "the_loop_that_waits_on_both_pipes_tests.rs"]
mod tests;
