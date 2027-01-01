//! What:
//!  Starts the selected child under the shared supervisor library,
//!  tees both output streams to the caller's streams as chunks arrive,
//!  filters not-run control lines in real time,
//!  waits for the child,
//!  and prints the distinct not-run summary after the child's own output.
//! Why:
//!  The TypeScript wrapper runs a command with piped standard output and error,
//!  forwards every chunk unchanged while scanning lines for `CONTROL NOT RUN`,
//!  and answers the child's exit code or one when a signal ended it.
//!  Program start and wait come only from `starting-and-watching-programs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = spawn(program, args, { stdio: ['ignore', 'pipe', 'pipe'] });
//! await Promise.all([tee(stdout), tee(stderr), once(child, 'close')]);
//! if (summary.length > 0) process.stderr.write(summary.join('\n') + '\n');
//! return child.exitCode ?? 1;
//! ```

/// Import the wrapper refusal channels.
///
/// What:
///  `BtrfsHostCommandError` is the error type and `start_failure` maps a
///  refused start to Node's `spawn <program> <code>` sentence;
///  the sibling `String` would lose the start channel.
/// Why:
///  this module returns one typed error for start,
///  pipe,
///  write and wait failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw caught;
/// ```
use crate::btrfs_host_command_error::{
    BtrfsHostCommandError,
    start_failure,
};
/// Import the real-time line filter for one output stream.
///
/// What:
///  `BtrfsHostCommandNotRunFilter` holds one stream's pending line and returns complete marker lines;
///  the sibling re-parsing whole output after it ends would lose the live filter.
/// Why:
///  each stream feeds its filter as chunks arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filter = new NotRunFilter();
/// ```
use crate::btrfs_host_command_not_run_filter::BtrfsHostCommandNotRunFilter;
/// Import the shared not-run summary builder.
///
/// What:
///  `not_run_control_lines_from_lines_of` deduplicates marker and control names
///  and appends the count sentence;
///  the sibling reimplementation here would duplicate another module.
/// Why:
///  the summary shape stays identical to the rented gate verdict reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notRunControlLinesFromLinesOf } from './native-rented-gate-summary.ts';
/// ```
use crate::rented_options_not_run_controls::not_run_control_lines_from_lines_of;
/// Import the shared supervisor's retrying nonblocking start.
///
/// What:
///  `spawn_retrying_without_blocking` starts the standard-library child and
///  retries a transient process shortage on the runtime;
///  the sibling `Command::spawn` has no retry budget.
/// Why:
///  every child start of this package goes through the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// Import the owned child that awaits its end through a pidfd.
///
/// What:
///  `OwnedChild` owns the started child and ends and reaps it if a later step fails;
///  the sibling raw `Child` would leave a child running on an early return.
/// Why:
///  cleanup on write,
///  read or wait errors relies on the owned child's drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(...);
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Import the shared bound on draining a stream after the child ended.
///
/// What:
///  `OUTPUT_DRAIN_AFTER_EXIT` is the supervisor's one-second bound;
///  the sibling local duration would duplicate the shared library's rule.
/// Why:
///  a program the child started can hold a pipe open after the child ends,
///  and the wrapper must not wait for that program forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drainAfterExit = 1000;
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::OUTPUT_DRAIN_AFTER_EXIT;
/// Import the standard process types and pipe ownership trait.
///
/// What:
///  `Command` builds the child without a shell,
///  `ExitStatus` holds the wait answer,
///  `Stdio` attaches null input and our pipe ends,
///  and `OwnedFd` transfers the pipe read ends to the runtime;
///  the sibling `Stdio::piped` would hide the write ends after the start.
/// Why:
///  pipes are created before the start so a start refusal leaves no child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::io::Write as BlockingWrite;
/// Import the owned file descriptor type.
///
/// What:
///  `OwnedFd` is a file descriptor that closes itself when dropped;
///  its sibling `RawFd` is a bare number that does not.
/// Why:
///  the pipe read ends are handed over to the runtime pipe reader,
///  which owns them and closes them when the stream ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reader = stream.getReader();
/// ```
use std::os::fd::OwnedFd;
/// Import the pinned reference type.
///
/// What:
///  `Pin` guarantees a value stays at one address while a reference to it exists;
///  its sibling `Box` may move its contents freely.
/// Why:
///  the timeout sleep is held as a pinned box across loop turns,
///  and the manual async write methods take a pinned reference to the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no move semantics; addresses are stable
/// ```
use std::pin::Pin;
/// Import the standard child process types.
///
/// What:
///  `Command` builds the child without a shell,
///  `ExitStatus` holds the wait answer,
///  and `Stdio` attaches either null input or a pipe end;
///  the sibling `Stdio::piped` would create and hide the pipe ends after the start.
/// Why:
///  the pipes are made before the start,
///  so a refused start leaves no child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};
/// Import the task context and poll answer.
///
/// What:
///  `Context` carries the waker a poll registers to be called again,
///  and `Poll` is one poll step's answer (`Ready` or `Pending`);
///  their sibling plain function returns carry neither.
/// Why:
///  the manual `AsyncWrite` implementation here answers in `Poll` and polls the blocking stream once per step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.resolve(result)
/// ```
use std::task::{
    Context,
    Poll,
};
/// Import async read and write traits for tokio streams.
///
/// What:
///  `AsyncReadExt::read` reads one chunk,
///  `AsyncWriteExt::write_all` and `flush` tee that chunk and push it out;
///  the sibling standard `Read` and `Write` would block the runtime worker.
/// Why:
///  both streams are read beside the child wait on the multithreaded runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { once } from 'node:events';
/// ```
use tokio::io::{
    AsyncReadExt,
    AsyncWrite,
    AsyncWriteExt,
};
/// Import the runtime pipe reader for one child stream.
///
/// What:
///  `Receiver` is the read end registered with the tokio reactor;
///  the sibling standard pipe reader would block a thread.
/// Why:
///  chunks must arrive while the child wait is pending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.stdout;
/// ```
use tokio::net::unix::pipe::Receiver;
/// Import the sleep future type used for the drain bound.
///
/// What:
///  `Sleep` is pinned in an `Option` when the child ends;
///  the sibling duration alone has no deadline anchored to the end moment.
/// Why:
///  the drain bound starts when the child ended,
///  not when the wrapper started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(stopReading, drainAfterExit);
/// ```
use tokio::time::Sleep;

/// The most bytes one pipe read takes when forwarding a chunk.
///
/// What:
///  `READ_CHUNK_BYTES` is the default Linux pipe capacity that the shared supervisor's drain constant comment names;
///  the sibling a smaller number would split more chunks and a larger one would wait for more bytes before forwarding.
/// Why:
///  reading one pipe capacity moves what is available without buffering more
///  than the kernel holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHUNK_BYTES = 64 * 1024;
/// ```
const READ_CHUNK_BYTES: usize = 64 * 1024;

/// A standard output stream adapted to the async write trait without an extra crate feature.
///
/// What:
///  `BlockingStreamWriter` wraps one `std::io::Write` stream and completes each poll write or flush immediately;
///  the sibling `tokio::io::stdout` needs a tokio feature this crate does not enable.
/// Why:
///  the CLI writes only a chunk already read from a pipe and flushed before the next read,
///  while tests use the same async writer interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(chunk);
/// ```
pub struct BlockingStreamWriter<Stream> {
    /// The wrapped standard stream.
    stream: Stream,
}

/// Methods that wrap and poll one blocking stream.
///
/// What:
///  `new` takes ownership of the stream,
///  and the `AsyncWrite` impl delegates `write`,
///  `flush` and shutdown to it;
///  the sibling implementing `AsyncWrite` directly on `std::io::Stdout` is forbidden because the type is foreign.
/// Why:
///  the CLI uses the process streams while integration tests can hand in another writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writer = new BlockingStreamWriter(process.stdout);
/// ```
impl<Stream> BlockingStreamWriter<Stream> {
    /// Wrap one blocking stream.
    ///
    /// What:
    ///  `stream` is moved in because the adapter owns it;
    ///  the sibling borrowing it would tie every call to a shorter lifetime.
    /// Why:
    ///  the CLI keeps the stream for the whole wrapper run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new BlockingStreamWriter(stream);
    /// ```
    pub fn new(stream: Stream) -> Self {
        // What: store the wrapped stream.
        // Why:  each poll delegates to this value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stream = stream;
        // ```
        return Self {
            stream,
        };
    }
}

/// Implement the async write methods over one blocking writer.
///
/// What:
///  each poll performs the blocking write,
///  flush or shutdown and returns ready;
///  the sibling returning pending would need a thread pool this crate lacks.
/// Why:
///  the wrapper drains child pipes on the runtime and writes to the process streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writer.write(chunk); writer.flush();
/// ```
impl<Stream> tokio::io::AsyncWrite for BlockingStreamWriter<Stream>
where
    Stream: BlockingWrite + Unpin,
{
    /// Write one buffer to the wrapped stream.
    ///
    /// What:
    ///  `self` is pinned but the stream is `Unpin`,
    ///  so `get_mut` reaches it;
    ///  the sibling taking `&mut self` cannot implement a foreign trait method.
    /// Why:
    ///  `AsyncWriteExt::write_all` calls this for every chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream.write(buf);
    /// ```
    fn poll_write(
        self: Pin<&mut Self>,
        _context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        // What: reach the stream through the pin because it is Unpin.
        // Why:  the wrapper writes directly on the runtime thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = this.stream;
        // ```
        let this: &mut Self = self.get_mut();
        // What: perform one blocking write and return its result ready.
        // Why:  the standard streams expose no async readiness primitive here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream.write(buffer);
        // ```
        return Poll::Ready(this.stream.write(buffer));
    }

    /// Flush the wrapped stream.
    ///
    /// What:
    ///  completes the blocking flush immediately;
    ///  the sibling skipping flush could hold the live tee in a buffer.
    /// Why:
    ///  each chunk must be visible before the next child sleep ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream.flush();
    /// ```
    fn poll_flush(
        self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        // What: reach the wrapped stream.
        // Why:  the flush call takes a mutable reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = this.stream;
        // ```
        let this: &mut Self = self.get_mut();
        // What: flush and answer ready with its result.
        // Why:  the process stream has no pending future.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream.flush();
        // ```
        return Poll::Ready(this.stream.flush());
    }

    /// Finish writes to the wrapped stream.
    ///
    /// What:
    ///  flushes the stream and answers ready;
    ///  the sibling closing the descriptor would break later summary writes.
    /// Why:
    ///  the wrapper writes its summary to standard error after the child ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream.flush();
    /// ```
    fn poll_shutdown(
        self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<std::io::Result<()>> {
        // What: reach the wrapped stream.
        // Why:  shutdown delegates to flush.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = this.stream;
        // ```
        let this: &mut Self = self.get_mut();
        // What: flush and answer ready.
        // Why:  the standard stream stays open for the process lifetime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream.flush();
        // ```
        return Poll::Ready(this.stream.flush());
    }
}

/// What one run's stream state holds while the select loop drives both pipes.
///
/// What:
///  `StreamsLeft` tracks whether each pipe is still open and the shared not-run line list in arrival order;
///  the sibling separate booleans and vectors would be passed one by one.
/// Why:
///  the loop needs both filters and the collected lines together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { outOpen: true, errOpen: true, outFilter: new NotRunFilter(), errFilter: new NotRunFilter(), notRunLines: [] };
/// ```
struct StreamsLeft {
    /// Whether the child's standard output pipe is still open.
    output_open: bool,
    /// Whether the child's standard error pipe is still open.
    error_open: bool,
    /// Real-time filter for complete not-run lines on standard output.
    output_filter: BtrfsHostCommandNotRunFilter,
    /// Real-time filter for complete not-run lines on standard error.
    error_filter: BtrfsHostCommandNotRunFilter,
    /// Every marker line kept from either stream in the order processed.
    not_run_lines: Vec<String>,
}

/// Close one stream's filter and keep its unfinished tail when it names a control.
///
/// What:
///  `stream` is borrowed mutably to read `finish` and push one tail;
///  the sibling returning the line would make the caller handle order.
/// Why:
///  both EOF and the drain bound end a stream the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (buffer.pending.includes(CONTROL_NOT_RUN_MARK)) notRunLines.push(buffer.pending);
/// ```
fn finish_stream(
    stream: &mut BtrfsHostCommandNotRunFilter,
    not_run_lines: &mut Vec<String>,
) {
    // What: read and clear the unfinished tail of this stream.
    // Why:  a child can end without a newline after a marker line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = stream.finish();
    // ```
    let tail: Option<String> = stream.finish();
    // What: keep the tail when it contains the not-run marker.
    // Why:  the summary must include a marker line with no trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tail !== undefined) notRunLines.push(tail);
    // ```
    if let Some(line) = tail {
        not_run_lines.push(line);
    }
}

/// Forward one read chunk to the caller's stream and feed the filter.
///
/// What:
///  `bytes` borrows the chunk read from the pipe so the same slice is written
///  and scanned;
///  the sibling owning it would copy every chunk.
/// Why:
///  the TypeScript writes the raw chunk and scans its text in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// target.write(chunk);
/// for (const line of filter.pushChunk(chunk)) notRunLines.push(line);
/// ```
async fn tee_chunk<Writer>(
    bytes: &[u8],
    target: &mut Writer,
    filter: &mut BtrfsHostCommandNotRunFilter,
    not_run_lines: &mut Vec<String>,
) -> Result<(), BtrfsHostCommandError>
where
    Writer: AsyncWrite + Unpin,
{
    // What: write the unchanged bytes to the caller's stream.
    // Why:  the wrapper must preserve the child's bytes exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target.write(chunk);
    // ```
    target
        .write_all(bytes)
        .await
        .map_err(BtrfsHostCommandError::from_io)?;
    // What: flush after each chunk so the caller sees output while the child runs.
    // Why:  the wrapper's purpose is live output rather than a final buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await new Promise((resolve) => target.write(chunk, resolve));
    // ```
    target
        .flush()
        .await
        .map_err(BtrfsHostCommandError::from_io)?;
    // What: feed the same chunk's text into the real-time marker filter.
    // Why:  complete marker lines are kept as soon as their newline arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of filter.pushChunk(chunk)) notRunLines.push(line);
    // ```
    let lines: Vec<String> = filter.push_chunk(bytes);
    // What: append every completed marker line in stream order.
    // Why:  the summary deduplicates these lines later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // notRunLines.push(...lines);
    // ```
    for line in lines {
        not_run_lines.push(line);
    }
    return Ok(());
}

/// Run one child and tee its output while summarizing controls that did not run.
///
/// What:
///  `program` and `argument_words` are borrowed because the child command owns its copies;
///  the two writers are borrowed mutably because output arrives through them
///  before,
///  during and after the wait;
///  the sibling returning captured `String`s would lose live output.
/// Why:
///  this is the asynchronous body of `native-test-host-btrfs.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runAndSummarize({ program, args }, stdout, stderr): Promise<number> { ... }
/// ```
pub async fn run_and_summarize_awaiting<OutputWriter, ErrorWriter>(
    program: &str,
    argument_words: &[String],
    standard_output: &mut OutputWriter,
    standard_error: &mut ErrorWriter,
) -> Result<i32, BtrfsHostCommandError>
where
    OutputWriter: AsyncWrite + Unpin,
    ErrorWriter: AsyncWrite + Unpin,
{
    // What: build the child command without a shell and with ignored input.
    // Why:  the TypeScript passes one program word and its argument array with
    //       `stdio: ['ignore', 'pipe', 'pipe']`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, [...args], { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut command: Command = Command::new(program);
    command.args(argument_words);
    command.stdin(Stdio::null());
    // What: create both pipes before the start and hand their write ends to the command.
    // Why:  a start refusal leaves no child and no reader waiting on an unowned end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [outRead, outWrite] = mkpipe();
    // const [errRead, errWrite] = mkpipe();
    // ```
    let (output_reader, output_writer) = std::io::pipe().map_err(BtrfsHostCommandError::from_io)?;
    let (error_reader, error_writer) = std::io::pipe().map_err(BtrfsHostCommandError::from_io)?;
    command
        .stdout(Stdio::from(output_writer))
        .stderr(Stdio::from(error_writer));
    // What: register the two read ends with the tokio reactor.
    // Why:  each pipe becomes an async stream beside the child wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = new AsyncStream(outRead);
    // const err = new AsyncStream(errRead);
    // ```
    let mut output_stream: Receiver = Receiver::from_owned_fd(OwnedFd::from(output_reader))
        .map_err(BtrfsHostCommandError::from_io)?;
    let mut error_stream: Receiver = Receiver::from_owned_fd(OwnedFd::from(error_reader))
        .map_err(BtrfsHostCommandError::from_io)?;
    // What: start the child through the shared supervisor and release command pipe ends.
    // Why:  replacing the command's streams drops the write ends this process holds,
    //       so the readers see EOF when the child closes its copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let child;
    // try { child = spawn(program, args, ...); } catch (error) { return startFailure(program, error); }
    // ```
    let started: std::io::Result<std::process::Child> =
        spawn_retrying_without_blocking(&mut command).await;
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let child: std::process::Child = match started {
        Ok(child) => child,
        Err(error) => return Err(start_failure(program, &error)),
    };
    // What: adopt the child so an early error ends and reaps it.
    // Why:  cleanup after a broken output stream or wait failure must kill the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned = adopt(child);
    // ```
    let mut owned: OwnedChild = adopt(child);
    // What: initialize both stream filters and the shared not-run line list.
    // Why:  chunks arrive concurrently from two pipes and share one summary order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notRunLines: string[] = [];
    // ```
    let mut streams: StreamsLeft = StreamsLeft {
        output_open: true,
        error_open: true,
        output_filter: BtrfsHostCommandNotRunFilter::new(),
        error_filter: BtrfsHostCommandNotRunFilter::new(),
        not_run_lines: Vec::new(),
    };
    // What: allocate one read buffer per stream for the select loop.
    // Why:  reusing each buffer avoids allocating on every chunk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outBuffer = Buffer.alloc(READ_CHUNK_BYTES);
    // const errBuffer = Buffer.alloc(READ_CHUNK_BYTES);
    // ```
    let mut output_buffer: Vec<u8> = vec![0; READ_CHUNK_BYTES];
    let mut error_buffer: Vec<u8> = vec![0; READ_CHUNK_BYTES];
    // What: hold the wait answer and the drain deadline after the child ends.
    // Why:  the loop must keep draining pipes while the child runs and bound that
    //       drain after its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status: number | null = null;
    // let drain: ReturnType<typeof setTimeout> | undefined;
    // ```
    let mut status: Option<ExitStatus> = None;
    let mut drain: Option<Pin<Box<Sleep>>> = None;
    // What: drive both pipe reads and the child wait until all three finish.
    // Why:  a child that fills a pipe must be read while it runs, and a child
    //       that ends while a helper holds a pipe stops at the shared drain bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (status === null || outputOpen || errorOpen) { await Promise.race([readOut, readErr, closed, drain]); }
    // ```
    loop {
        // What: stop when the child ended and both streams reached their ends.
        // Why:  nothing remains to read or wait for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (status !== null && !outputOpen && !errorOpen) break;
        // ```
        if status.is_some() && !streams.output_open && !streams.error_open {
            break;
        }
        // What: await whichever of the two reads, the child end or drain bound is ready.
        // Why:  one task loop keeps stream arrival order deterministic without a lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.race([...]);
        // ```
        tokio::select! {
            read = output_stream.read(output_buffer.as_mut_slice()), if streams.output_open => {
                let count: usize = read.map_err(BtrfsHostCommandError::from_io)?;
                if count == 0 {
                    streams.output_open = false;
                    finish_stream(&mut streams.output_filter, &mut streams.not_run_lines);
                } else {
                    let bytes: &[u8] = &output_buffer[..count];
                    tee_chunk(bytes, standard_output, &mut streams.output_filter, &mut streams.not_run_lines).await?;
                }
            }
            read = error_stream.read(error_buffer.as_mut_slice()), if streams.error_open => {
                let count: usize = read.map_err(BtrfsHostCommandError::from_io)?;
                if count == 0 {
                    streams.error_open = false;
                    finish_stream(&mut streams.error_filter, &mut streams.not_run_lines);
                } else {
                    let bytes: &[u8] = &error_buffer[..count];
                    tee_chunk(bytes, standard_error, &mut streams.error_filter, &mut streams.not_run_lines).await?;
                }
            }
            waited = owned.wait(), if status.is_none() => {
                let finished: ExitStatus = waited.map_err(BtrfsHostCommandError::from_io)?;
                status = Some(finished);
                drain = Some(Box::pin(tokio::time::sleep_until(tokio::time::Instant::from_std(
                    std::time::Instant::now() + OUTPUT_DRAIN_AFTER_EXIT,
                ))));
            }
            () = async {
                match drain.as_mut() {
                    Some(sleep) => sleep.as_mut().await,
                    None => std::future::pending::<()>().await,
                }
            }, if status.is_some() && (streams.output_open || streams.error_open) => {
                // What: stop reading after the shared drain bound and finish both filters.
                // Why:  a program the child started holds an inherited pipe open, and the
                //       wrapper must not wait as long as that program lives.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stopReadingBothStreams();
                // ```
                tracing::warn!(tag = "btrfsHostCommand", message = "the child ended while a program it started still held its output open; stopping the read after the shared drain bound");
                if streams.output_open {
                    streams.output_open = false;
                    finish_stream(&mut streams.output_filter, &mut streams.not_run_lines);
                }
                if streams.error_open {
                    streams.error_open = false;
                    finish_stream(&mut streams.error_filter, &mut streams.not_run_lines);
                }
            }
        }
    }
    // What: build the distinct not-run summary lines from the collected lines.
    // Why:  the TypeScript prints them after the child's own last line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = notRunControlLinesFromLinesOf({ lines: notRunLines });
    // ```
    let summary: Vec<String> =
        not_run_control_lines_from_lines_of(streams.not_run_lines.as_slice());
    // What: print the summary to standard error when it has any line.
    // Why:  the TypeScript writes the joined lines plus one newline to stderr only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (summary.length > 0) process.stderr.write(summary.join('\n') + '\n');
    // ```
    if !summary.is_empty() {
        let text: String = format!("{}\n", summary.join("\n"));
        standard_error
            .write_all(text.as_bytes())
            .await
            .map_err(BtrfsHostCommandError::from_io)?;
        standard_error
            .flush()
            .await
            .map_err(BtrfsHostCommandError::from_io)?;
    }
    // What: answer the child's exit code, or one when a signal ended it.
    // Why:  Node's `child.exitCode` is null for a signaled child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return child.exitCode !== null ? child.exitCode : 1;
    // ```
    let Some(finished) = status else {
        return Err(BtrfsHostCommandError::Io {
            message: String::from("the child wait ended without an exit status"),
        });
    };
    // What: read the numeric code when the child exited normally.
    // Why:  a signal-ended child has no code and answers one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finished.code ?? 1;
    // ```
    return match finished.code() {
        Some(code) => Ok(code),
        None => Ok(1),
    };
}
