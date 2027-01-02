//! The Unix-socket control API.
//!
//! A dedicated thread owns the listening socket and does all blocking line I/O.
//!  For each request line it parses a `Command`,
//!  forwards it to the main (event-loop) thread over a calloop channel together with a one-shot reply channel,
//!  waits for the `Response`,
//!  and writes it back.
//!  Executing on the main thread is required because screenshot readback
//! and input injection must touch the GL context and seat,
//!  which live there.

/// What:
///      Grouped `use` of the blocking I/O traits,
///  the Unix socket types,
///  paths,
///  the one-shot reply channel,
///  and threads.
/// Why:
///       The control thread reads lines and writes responses;
///  the reply channel bridges back from the main thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from "node:net"; // and a promise to await the main thread's reply
/// ```
use std::{
    io::{
        BufRead,
        BufReader,
        ErrorKind,
        Write,
    },
    os::unix::net::{
        UnixListener,
        UnixStream,
    },
    path::Path,
    sync::mpsc::{
        SyncSender,
        sync_channel,
    },
    time::Duration,
};

/// What:
///      Grouped `use` of the calloop channel (cross-thread source) and loop handle.
/// Why:
///       Register the channel as an event source on the main loop.
use smithay::reexports::calloop::{
    LoopHandle,
    channel::{
        Event,
        Sender,
        channel,
    },
};

/// What:
///      `use anyhow::{Context, Result};`.
///  Error helpers.
/// Why:
///       Socket binding and thread spawning return `Result`.
use anyhow::{
    Context,
    Result,
};

/// What:
///      `use tracing::warn;`.
///  Structured log macro.
/// Why:
///       Report accept errors,
///  and connection errors.
use tracing::warn;

/// What:
///      Grouped `use` of the protocol,
///  input,
///  keymap,
///  screenshot,
///  and state items.
/// Why:
///       `execute` dispatches parsed commands into these subsystems.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCommand, formatResponse, Command, Response } from "./protocol"; ...
/// ```
use crate::{
    control_socket::bind_listener,
    lazy_error_text::failed_error,
    protocol::{
        Command,
        Response,
        format_response,
        parse_command,
    },
    state::Compositor,
};

/// Pause before retrying accept after a listener-level error.
///
/// What:
///      `const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(10);`.
///  A short pause between retries after a failed accept call.
/// Why:
///       A persistent shortage such as `EMFILE` would otherwise spin the thread;
///  a pause shorter than one 60 Hz frame (16.7 ms) delays acceptance by less than one frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCEPT_RETRY_PAUSE = 10; // ms
/// ```
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(10);

/// How many control conversations run at once.
///
/// What:
///      `pub const MAX_CONVERSATIONS: usize = 8;`.
///  A capped count of simultaneous control clients;
///  `usize` is the standard size for a count and index on this platform,
///  where `u32` would cap clients below any practical limit and `u64` would need casts for `Vec` lengths.
/// Why:
///       One client must not starve every other client,
///  while an unbounded number of clients would hold unbounded sockets and threads.
///  A client above this cap is told the session is busy and closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_CONVERSATIONS = 8;
/// ```
pub const MAX_CONVERSATIONS: usize = 8;

/// How long a control client may stay silent between bytes.
///
/// What:
///      `pub const CLIENT_IO_BOUND: Duration = Duration::from_secs(5);`.
///  The longest wait for one request line or one write to finish;
///  its sibling `Instant` is a moment on a clock,
///  and `Duration` states the unit in the type.
/// Why:
///       A client that says nothing or stops mid-line must not hold a conversation for good,
///  and five seconds matches the other bounded control and bus waits in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_IO_BOUND_MS = 5000;
/// ```
pub const CLIENT_IO_BOUND: Duration = Duration::from_secs(5);

/// How long a control conversation waits for the compositor event loop.
///
/// What:
///      `pub const EVENT_LOOP_WAIT_BOUND: Duration = Duration::from_secs(10);`.
///  The longest wait for the event loop to finish one client request;
///  its sibling `Instant` is a moment on a clock,
///  and `Duration` states the unit in the type.
/// Why:
///       The longest thing the event loop rightly does for one client is a bounded D-Bus or
///  accessibility step of five seconds (`BUS_STEP_BOUND` and `READ_BUDGET`),
///  so ten seconds leaves room for the work and still tells a client when the loop is stuck.
///  A timed sequence or speech read answers later from the loop's timer and is not this wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_LOOP_WAIT_BOUND_MS = 10000;
/// ```
pub const EVENT_LOOP_WAIT_BOUND: Duration = Duration::from_secs(10);

/// A command forwarded from the control thread to the main thread,
///  with a reply channel.
///
/// What:
///      `mod execute;`.
///  Declares the sibling module that runs each control command on the main thread.
/// Why:
///       Keeps this file within the code-line limit while callers still name `control::execute`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { execute } from './execute';
/// ```
mod execute;

/// Re-export the command executor at the path callers already import.
///
/// What:
///      `pub use execute::execute;`.
///  Exposes `execute` at `crate::control::execute`.
/// Why:
///       `control_run` imports `control::execute` and does not need to know the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { execute } from './execute';
/// ```
pub use execute::execute;

/// What:
///      `pub struct ControlRequest { pub command: Command, pub reply: SyncSender<Response> }`.
///  `SyncSender<Response>` is the sending half of a bounded one-shot channel the main thread answers on.
/// Why:
///       Carries both the work and the way to return its result across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlRequest = { command: Command; reply: (r: Response) => void };
/// ```
pub struct ControlRequest {
    /// The parsed command to execute on the main thread.
    pub command: Command,
    /// One-shot channel the main thread sends the response back on.
    pub reply: SyncSender<Response>,
}

/// The channel source's callback:
///  run each forwarded command on the main thread.
///
/// What:
///      `fn on_control_event(event: Event<ControlRequest>, _metadata: &mut (), state: &mut Compositor)`.
///  The channel yields `Event::Msg(request)` for each item (and `Event::Closed` at the end);
///  only messages are acted on.
///  The command runs against the live state,
///  and the timed commands (hold,
///  drag,
///  double click) answer later from the timeline.
///  The unit-typed `_metadata` is the channel source's metadata slot,
///  which it leaves empty.
/// Why:
///       Execute forwarded commands where the GL context and seat live.
///  A named function replaces the closure the channel source took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onControlEvent(event, _metadata, state) { if (event.kind === "msg") run(state, event.request); }
/// ```
fn on_control_event(
    event: Event<ControlRequest>,
    _metadata: &mut (),
    state: &mut Compositor,
) {
    if let Event::Msg(request) = event {
        crate::control_run::run(state, request.command, request.reply);
    }
}

/// Bind the control socket,
///  register the channel source,
///  and spawn the control thread.
///
/// What:
///      `pub fn start(loop_handle: &LoopHandle<Compositor>, socket_path: &Path) -> Result<()>`.
///  Borrows the loop handle (to insert the channel source) and the socket path.
///  The loop-handle lifetime is elided,
///  matching `child.rs`.
/// Why:
///       One call from `run` wires the whole control API when a socket is requested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(loopHandle, socketPath): void { ... }
/// ```
pub fn start(
    loop_handle: &LoopHandle<Compositor>,
    socket_path: &Path,
) -> Result<()> {
    // What:     `let listener = bind_listener(socket_path)?;`. Create the listening socket.
    // Why:      The control thread accepts connections on it.
    let listener = bind_listener(socket_path)?;

    // What:     `let (sender, channel) = channel::<ControlRequest>();`. Create a calloop
    //           cross-thread channel: `sender` (moved to the control thread) and `channel`
    //           (the event source registered on the loop).
    // Why:      The bridge from the control thread to the main thread.
    let (sender, channel) = channel::<ControlRequest>();

    // What:     `loop_handle.insert_source(channel, |event, _, state| { ... }).map_err(...)?;`.
    //           Register the channel; the callback runs on the main thread for each message.
    // Why:      Execute forwarded commands where the GL context and seat live.
    let inserted = loop_handle.insert_source(channel, on_control_event);
    failed_error(inserted, "registering the control channel source failed")?;

    // What:     `std::thread::Builder::new().name("nws-control".to_string()).spawn(move ||
    //           control_thread(listener, sender)).context(...)?;`. Spawn the named control
    //           thread, moving the listener and sender into it.
    // Why:      Keep blocking socket I/O off the event-loop thread.
    std::thread::Builder::new()
        .name("nws-control".to_string())
        .spawn(move || control_thread(listener, sender))
        .context("spawning the control thread")?;

    // What:     `Ok(())`. Success.
    // Why:      Signal the control API is up.
    return Ok(());
}

/// The control thread body:
///  accept connections and handle each in turn.
///
/// What:
///      `fn control_thread(listener: UnixListener, sender: Sender<ControlRequest>)`.
///           Owns the listener and the channel sender.
/// Why:
///       Serialises control clients (a test harness connects one at a time),
///  keeping the protocol simple.
fn control_thread(
    listener: UnixListener,
    sender: Sender<ControlRequest>,
) {
    // What:     `for incoming in listener.incoming() { ... }`. Iterate accepted connections;
    //           `incoming()` yields `Result<UnixStream>` blockingly.
    // Why:      Serve each control client.
    for incoming in listener.incoming() {
        // What:     `match incoming { Ok(stream) => ..., Err(err) => { warn!; retry; } }`.
        //           Handle a connection or log and retry on an accept error.
        // Why:      Accept errors such as an interrupted call or a temporary descriptor
        //           shortage are transient; ending the thread would lose the control API.
        match incoming {
            Ok(stream) => {
                // What:     `if let Err(err) = handle_connection(stream, &sender) { warn!(...);
                //           }`. Serve the connection, logging any per-connection error.
                // Why:      One client's I/O error should not kill the control thread.
                if let Err(err) = handle_connection(stream, &sender) {
                    warn!("control connection ended with error: {err}");
                }
            }
            Err(err) => {
                // What:     `warn!(...)`. Log the accept failure and say the thread keeps
                //           serving.
                // Why:      Make the transient failure visible without ending the API.
                warn!("control accept failed: {err}; retrying");
                // What:     `if err.kind() != ErrorKind::Interrupted { sleep(ACCEPT_RETRY_PAUSE); }`.
                //           An interrupted call retries at once; every other error pauses
                //           first so a persistent failure does not spin the thread.
                // Why:      Keep the thread alive without burning CPU on repeated errors.
                if err.kind() != ErrorKind::Interrupted {
                    std::thread::sleep(ACCEPT_RETRY_PAUSE);
                }
            }
        }
    }
}

/// Handle one control connection:
///  read request lines and write response lines.
///
/// What:
///      `fn handle_connection(stream: UnixStream, sender: &Sender<ControlRequest>) -> Result<()>`.
///  Reads until the client closes the connection.
/// Why:
///       Implements the line-per-request,
///  line-per-response loop for one client.
fn handle_connection(
    stream: UnixStream,
    sender: &Sender<ControlRequest>,
) -> Result<()> {
    // What:     `let reader_half = stream.try_clone().context(...)?;`. Duplicate the socket
    //           fd so one half reads while the other writes.
    // Why:      `BufReader` consumes its reader; we still need to write responses.
    let reader_half = stream.try_clone().context("cloning the control stream")?;

    // What:     `let mut writer = stream;`. Keep the original for writing.
    // Why:      Write responses on it.
    let mut writer = stream;

    // What:     `let reader = BufReader::new(reader_half);`. Buffered line reader over the
    //           read half.
    // Why:      `.lines()` needs a buffered reader.
    let reader = BufReader::new(reader_half);

    // What:     `for line in reader.lines() { ... }`. Iterate the connection's lines;
    //           `lines()` yields `Result<String>` per line, ending at EOF.
    // Why:      One request per line.
    for line_result in reader.lines() {
        // What:     context adds a diagnostic before ? unwraps the read result.
        // Why:      Keep the I/O result distinct from the decoded control line.
        let line = line_result.context("reading a control line")?;

        // What:     `let response = dispatch_line(&line, sender);`. Parse and execute the
        //           line (or produce an error response).
        // Why:      Turn a request line into a response.
        let response = dispatch_line(&line, sender);

        // What:     `let text = format_response(&response);`. Render the response to its wire
        //           form.
        // Why:      Prepare the bytes to write.
        let text = format_response(&response);

        // What:     `writer.write_all(text.as_bytes()).context(...)?;` then a newline, then
        //           `writer.flush()`. Write the response line and push it out.
        // Why:      Deliver the response promptly so the client can proceed.
        writer
            .write_all(text.as_bytes())
            .context("writing a control response")?;
        writer
            .write_all(b"\n")
            .context("writing a control newline")?;
        writer.flush().context("flushing a control response")?;
    }

    // What:     `Ok(())`. The client closed the connection normally.
    // Why:      Signal clean end-of-connection.
    return Ok(());
}

/// Parse one line and,
///  if valid,
///  run it on the main thread and await its response.
///
/// What:
///      `fn dispatch_line(line: &str, sender: &Sender<ControlRequest>) -> Response`.
///           Always returns a `Response` (parse errors become `Err` responses).
/// Why:
///       Bridge the control thread to the main thread for one command.
fn dispatch_line(
    line: &str,
    sender: &Sender<ControlRequest>,
) -> Response {
    // What:     `let command = match parse_command(line) { Ok(c) => c, Err(message) =>
    //           return Response::Err(message) };`. Parse; a parse error short-circuits to an
    //           error response.
    // Why:      Do not bother the main thread with malformed input.
    let command = match parse_command(line) {
        Ok(command) => command,
        Err(message) => return Response::Err(message),
    };

    // What:     `let (reply_tx, reply_rx) = sync_channel::<Response>(1);`. A bounded one-shot
    //           channel for this command's reply.
    // Why:      The main thread answers on `reply_tx`; we wait on `reply_rx`.
    let (reply_tx, reply_rx) = sync_channel::<Response>(1);

    // What:     `if sender.send(ControlRequest { command, reply: reply_tx }).is_err() {
    //           return Response::Err(...); }`. Forward the request; a send error means the
    //           loop is gone.
    // Why:      Hand the work to the main thread, or report shutdown.
    if sender
        .send(ControlRequest {
            command,
            reply: reply_tx,
        })
        .is_err()
    {
        return Response::Err("compositor is shutting down".to_string());
    }

    // What:     `match reply_rx.recv() { Ok(response) => response, Err(_) =>
    //           Response::Err(...) }`. Block until the main thread replies; a receive error
    //           means the reply sender was dropped.
    // Why:      Return the executed command's result.
    match reply_rx.recv() {
        Ok(response) => return response,
        Err(_) => return Response::Err("compositor dropped the request".to_string()),
    }
}

/// Unit tests for the control thread's acceptance loop.
#[cfg(test)]
#[path = "control_tests.rs"]
mod tests;
