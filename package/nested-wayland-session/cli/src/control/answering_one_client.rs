//! What:
//!  The bounded conversation one accepted control client runs in,
//!  and the one line a refused client gets.
//! Why:
//!  Who gets a place is decided in `serving_clients`;
//!  what is said to one client is decided here.

/// What:
///      Grouped `use` of the buffered line reader,
///      writes,
///      the socket type,
///      the shared flag,
///      channels,
///      and time.
/// Why:
///       A conversation reads lines,
///      bounds each wait,
///      and hands a command to the event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import { createInterface } from 'node:readline';
/// ```
use std::{
    io::{
        BufRead,
        BufReader,
        ErrorKind,
        Write,
    },
    os::unix::net::UnixStream,
    sync::{
        Arc,
        atomic::{
            AtomicBool,
            Ordering,
        },
        mpsc::{
            RecvTimeoutError,
            TryRecvError,
            sync_channel,
        },
    },
    time::Instant,
};

/// What:
///      `use smithay::reexports::calloop::channel::Sender;`.
///  The sending half of the calloop cross-thread channel to the event loop.
/// Why:
///       Each conversation forwards parsed commands on it.
use smithay::reexports::calloop::channel::Sender;

/// What:
///      `use anyhow::{Context, Result};`.
///  Error helpers.
/// Why:
///       Reading,
///      writing,
///      and bounding a socket return `Result`.
use anyhow::{
    Context,
    Result,
};

/// What:
///      `use tracing::warn;`.
///  Structured log macro.
/// Why:
///       A client that cannot even be refused is reported and holds up nobody.
use tracing::warn;

/// What:
///      Grouped `use` of the control request type and the bounds of one conversation.
/// Why:
///       The control module owns them for both of its files.
use super::{
    CLIENT_IO_BOUND,
    ControlRequest,
    EVENT_LOOP_WAIT_BOUND,
};
/// What:
///      Grouped `use` of the command,
///      response,
///      formatter,
///      and parser.
/// Why:
///       A conversation turns one request line into one response line.
use crate::protocol::{
    Command,
    Response,
    format_response,
    parse_command,
};

/// Handles one control conversation:
///  read request lines and write response lines within a bound.
///
/// What:
///      `fn handle_connection(stream: Arc<UnixStream>, sender: &Sender<ControlRequest>, ending: &AtomicBool, note_silence: impl Fn(Option<Instant>)) -> Result<()>`.
///  Reads lines until the client closes,
///  the silence bound passes,
///  or the session ends.
/// Why:
///       Implements the line-per-request protocol for one client without blocking another client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleConnection(stream: UnixStream, sender: Sender, ending: AtomicBool): void
/// ```
pub(super) fn handle_connection(
    stream: Arc<UnixStream>,
    sender: &Sender<ControlRequest>,
    ending: &AtomicBool,
    note_silence: impl Fn(Option<Instant>),
) -> Result<()> {
    let socket: &UnixStream = stream.as_ref();
    socket
        .set_write_timeout(Some(CLIENT_IO_BOUND))
        .context("bounding the control client write")?;
    let mut reader = BufReader::new(socket);
    let mut line: String = String::new();
    loop {
        if ending.load(Ordering::Relaxed) {
            let _ = write_line(socket, "err session is ending");
            return Ok(());
        }
        // What:     `line.clear()` empties the previous request before reading the next.
        // Why:      Each line is parsed and answered on its own.
        line.clear();
        // What:     Waits for the first byte of the next request without a bound.
        // Why:      Somebody who types requests by hand thinks longer than any bound;
        //           `a_place_is_free` ends a silent conversation when its place is needed.
        socket
            .set_read_timeout(None)
            .context("waiting for the next request")?;
        note_silence(Some(Instant::now()));
        match reader.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(_begun) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => {
                return Err(anyhow::Error::new(error).context("waiting for a control line"));
            }
        }
        note_silence(None);
        socket
            .set_read_timeout(Some(CLIENT_IO_BOUND))
            .context("bounding the control client read")?;
        match reader.read_line(&mut line) {
            Ok(0) => return Ok(()),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                // What:     A client that stopped in the middle of a line hears why it is closed.
                // Why:      The decision record asks the door to say something before closing.
                let _ = write_line(
                    socket,
                    &format!("err incomplete request line within {CLIENT_IO_BOUND:?}; closing"),
                );
                return Ok(());
            }
            Err(error) => {
                return Err(anyhow::Error::new(error).context("reading a control line"));
            }
        }
        if !line.ends_with('\n') {
            let _ = write_line(socket, "err incomplete request line; closing");
            return Ok(());
        }
        let response = dispatch_line(&line, sender, ending);
        let text = format_response(&response);
        write_line(socket, &text).context("writing a control response")?;
        if ending.load(Ordering::Relaxed) {
            return Ok(());
        }
    }
}

/// Parses one line and,
///  if valid,
///  runs it on the event loop within `EVENT_LOOP_WAIT_BOUND`.
///
/// What:
///      `fn dispatch_line(line: &str, sender: &Sender<ControlRequest>, ending: &AtomicBool) -> Response`.
///  Always returns a `Response`;
///  parse errors become `Err` responses.
///  A `quit` command sets `ending` before it is forwarded.
/// Why:
///       Bridges one conversation to the event loop and tells the client what it waited for when the loop
///  does not finish the request in time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatchLine(line: string, sender: Sender, ending: AtomicBool): Response
/// ```
fn dispatch_line(
    line: &str,
    sender: &Sender<ControlRequest>,
    ending: &AtomicBool,
) -> Response {
    let command = match parse_command(line) {
        Ok(command) => command,
        Err(message) => return Response::Err(message),
    };
    let command_name: &str = line.split_whitespace().next().unwrap_or("request");
    // What:     `matches!(&command, Command::Quit)` borrows the command to test whether it is
    //           the quitting request.
    // Why:      A quitting session tells new clients it is ending even while the event loop
    //           is still stuck on earlier work.
    if matches!(&command, Command::Quit) {
        ending.store(true, Ordering::Relaxed);
    }
    let (reply_tx, reply_rx) = sync_channel::<Response>(1);
    // What:     `let (started_tx, started_rx) = sync_channel::<()>(1);`. A second one-shot
    //           channel the event loop signals when it has finished or scheduled the request.
    // Why:      Waiting on that signal bounds the event loop's own work without timing out a
    //           timed sequence or speech read that answers later from a loop timer.
    let (started_tx, started_rx) = sync_channel::<()>(1);
    if sender
        .send(ControlRequest {
            command,
            reply: reply_tx,
            started: started_tx,
        })
        .is_err()
    {
        return Response::Err("compositor is shutting down".to_string());
    }
    match started_rx.recv_timeout(EVENT_LOOP_WAIT_BOUND) {
        Ok(()) => {}
        Err(RecvTimeoutError::Timeout) => {
            return Response::Err(format!(
                "the compositor did not answer {command_name} within {EVENT_LOOP_WAIT_BOUND:?}; waited for the event loop"
            ));
        }
        Err(RecvTimeoutError::Disconnected) => {
            return Response::Err("compositor dropped the request before answering".to_string());
        }
    }
    match reply_rx.try_recv() {
        Ok(response) => return response,
        Err(TryRecvError::Empty) => {}
        Err(TryRecvError::Disconnected) => {
            return Response::Err("compositor dropped the request".to_string());
        }
    }
    match reply_rx.recv() {
        Ok(response) => return response,
        Err(_) => return Response::Err("compositor dropped the request".to_string()),
    }
}

/// Writes a refusal line on the accepting thread and logs a write failure.
///
/// What:
///      `fn tell_client(stream: &UnixStream, line: &str)`.
///  Writes `line` and a newline with the socket's write bound,
///  ignoring the connection's own closing error after logging it.
/// Why:
///       A client refused before a conversation starts still hears a word.
pub(super) fn tell_client(
    stream: &UnixStream,
    line: &str,
) {
    if let Err(error) = write_line(stream, line) {
        warn!("telling a refused control client failed: {error}");
    }
}

/// Writes one newline-terminated line within `CLIENT_IO_BOUND`.
///
/// What:
///      `fn write_line(stream: &UnixStream, line: &str) -> std::io::Result<()>`.
///  Bounds the write,
///  writes the bytes,
///  and appends a newline.
/// Why:
///       Every answer and refusal uses the same one-line wire form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLine(stream: UnixStream, line: string): void { stream.write(line + '\n'); }
/// ```
fn write_line(
    stream: &UnixStream,
    line: &str,
) -> std::io::Result<()> {
    let _ = stream.set_write_timeout(Some(CLIENT_IO_BOUND));
    let mut writer: &UnixStream = stream;
    writer.write_all(line.as_bytes())?;
    writer.write_all(b"\n")?;
    return Ok(());
}
