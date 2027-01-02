//! What:
//!  The control socket's accepting thread and the bounded conversation each accepted client runs in.
//! Why:
//!  The accepting thread only hands a connection to a bounded conversation or tells the client it is refused,
//!  so one client's silence or a stuck event loop cannot hold another client without an end.

/// What:
///  Grouped `use` of the files,
///  buffered line reader,
///  writes,
///  socket types,
///  shared flags and counters,
///  channels,
///  and time.
/// Why:
///  The accept loop reserves one descriptor,
///  hands each connection to a conversation thread,
///  and bounds each wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import { AtomicBool, AtomicNumber } from 'node:atomic';
/// ```
use std::{
    fs::File,
    io::{
        BufRead,
        BufReader,
        ErrorKind,
        Write,
    },
    net::Shutdown,
    os::unix::net::{
        UnixListener,
        UnixStream,
    },
    sync::{
        Arc,
        Mutex,
        MutexGuard,
        PoisonError,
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
///  writing,
///  and bounding a socket return `Result`.
use anyhow::{
    Context,
    Result,
};

/// What:
///      `use tracing::warn;`.
///  Structured log macro.
/// Why:
///       Report accept failures and per-connection failures without ending the control API.
use tracing::warn;

/// What:
///      Grouped `use` of the control request type,
///  the wire protocol,
///  the bounds,
///  and the accept pause.
/// Why:
///       The conversations need the protocol and the bounds the control module owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ControlRequest, CLIENT_IO_BOUND, EVENT_LOOP_WAIT_BOUND, MAX_CONVERSATIONS } from './control';
/// ```
use super::{
    ACCEPT_RETRY_PAUSE,
    CLIENT_IO_BOUND,
    ControlRequest,
    EVENT_LOOP_WAIT_BOUND,
    MAX_CONVERSATIONS,
};
/// What:
///      Grouped `use` of the command,
///  response,
///  formatter,
///  and parser.
/// Why:
///       A conversation turns one request line into one response line.
use crate::protocol::{
    Command,
    Response,
    format_response,
    parse_command,
};

/// What:
///      One conversation that runs now:
///  its number,
///  its socket,
///  and since when its client says nothing.
/// Why:
///       A client that only says nothing keeps its connection until somebody else needs the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Conversation = { number: number; stream: Socket; silentSince: number | undefined };
/// ```
struct Conversation {
    /// The number this conversation is found by.
    number: u64,
    /// Its client's socket.
    stream: Arc<UnixStream>,
    /// Since when its client says nothing,
    /// and nothing while a request is read or answered.
    silent_since: Option<Instant>,
}

/// What:
///      The conversations that run now,
///  shared by the accepting thread and each conversation.
/// Why:
///       The accepting thread counts them and may end a silent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Conversations = Conversation[];
/// ```
type Conversations = Mutex<Vec<Conversation>>;

/// What:
///      Takes the lock of the conversations.
/// Why:
///       A conversation that panicked must not stop the door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = (conversations) => conversations;
/// ```
fn held(conversations: &Conversations) -> MutexGuard<'_, Vec<Conversation>> {
    return conversations.lock().unwrap_or_else(PoisonError::into_inner);
}

/// What:
///      Says whether a place is free,
///  after ending the conversation that is silent longest when none is.
/// Why:
///       Somebody who types requests by hand thinks longer than any bound,
///  so silence alone closes nothing;
///  but silent clients must not keep everybody else out.
///  A client that has been silent for less than `CLIENT_IO_BOUND` keeps its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPlaceIsFree(conversations: Conversation[]): boolean
/// ```
fn a_place_is_free(conversations: &Conversations) -> bool {
    let mut running = held(conversations);
    if running.len() < MAX_CONVERSATIONS {
        return true;
    }
    let longest: Option<usize> = running
        .iter()
        .enumerate()
        .filter_map(|(at, conversation)| {
            return conversation.silent_since.map(|since| return (since, at));
        })
        .filter(|(since, _at)| return since.elapsed() >= CLIENT_IO_BOUND)
        .min()
        .map(|(_since, at)| return at);
    let Some(at) = longest else {
        return false;
    };
    let silent: Conversation = running.swap_remove(at);
    drop(running);
    tell_client(
        &silent.stream,
        "err session busy: another client needs the place of this silent one; closing",
    );
    let _ = silent.stream.shutdown(Shutdown::Both);
    return true;
}

/// What:
///      Notes since when a client says nothing,
///  or that it speaks.
/// Why:
///       Only a silent conversation may be ended for somebody else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteSilence(conversations: Conversation[], number: number, since: number | undefined): void
/// ```
fn note_silence(
    conversations: &Conversations,
    number: u64,
    since: Option<Instant>,
) {
    for conversation in held(conversations).iter_mut() {
        if conversation.number == number {
            conversation.silent_since = since;
        }
    }
}

/// What:
///      Takes a conversation that has ended out of the running ones.
/// Why:
///       Its place is free again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forget(conversations: Conversation[], number: number): void
/// ```
fn forget(
    conversations: &Conversations,
    number: u64,
) {
    held(conversations).retain(|conversation| return conversation.number != number);
}

/// What:
///      `pub(super) fn control_thread(listener: UnixListener, sender: Sender<ControlRequest>)`.
///  Owns the listening socket,
///  accepts every connection,
///  and hands it to a bounded conversation thread or answers a refusal line itself.
/// Why:
///       Accepting stays separate from serving,
///  so a silent client or a stuck event loop never stops the door being opened or the refusal being said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlThread(listener: UnixListener, sender: Sender<ControlRequest>): void
/// ```
pub(super) fn control_thread(
    listener: UnixListener,
    sender: Sender<ControlRequest>,
) {
    // What:     The conversations running now, shared with their threads.
    // Why:      Bounds the work done at once to `MAX_CONVERSATIONS`.
    let conversations: Arc<Conversations> = Arc::new(Mutex::new(Vec::new()));
    let mut next_number: u64 = 0;
    // What:     `let ending = Arc::new(AtomicBool::new(false));`. Whether a quit request has
    //           begun ending the session, shared with every conversation.
    // Why:      New clients are told the session is ending instead of sitting unanswered.
    let ending: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What:     `let mut reserve = File::open("/dev/null").ok();`. One spare descriptor kept
    //           open, or nothing when it could not be opened.
    // Why:      When the process reaches its open-file limit an accept fails; closing this
    //           descriptor frees room to accept one client and tell it the session is busy.
    let mut reserve: Option<File> = File::open("/dev/null").ok();
    loop {
        // What:     `listener.accept()` blockingly returns the next connection.
        // Why:      Every control client arrives through the listening socket.
        let stream = match listener.accept() {
            Ok((stream, _address)) => stream,
            Err(error) if error.raw_os_error() == Some(libc::EMFILE) => {
                refuse_when_no_file_is_left(&listener, &mut reserve);
                continue;
            }
            Err(error) => {
                // What:     Log the accept failure and say the thread keeps serving.
                // Why:      Make the transient failure visible without ending the API.
                warn!("control accept failed: {error}; retrying");
                // What:     Pause before the next accept unless the call was interrupted.
                // Why:      Keep a persistent shortage from spinning the processor.
                if error.kind() != ErrorKind::Interrupted {
                    std::thread::sleep(ACCEPT_RETRY_PAUSE);
                }
                continue;
            }
        };
        if ending.load(Ordering::Relaxed) {
            tell_client(&stream, "err session is ending");
            continue;
        }
        if !a_place_is_free(&conversations) {
            tell_client(
                &stream,
                &format!("err session busy: {MAX_CONVERSATIONS} conversations are already running"),
            );
            continue;
        }
        // What:     `Arc::new(stream)` shares one socket descriptor between this thread's
        //           fallback and the conversation thread without duplicating the descriptor.
        // Why:      A refused thread still has the stream to write its refusal line.
        let shared_stream = Arc::new(stream);
        let thread_stream = Arc::clone(&shared_stream);
        let thread_sender = sender.clone();
        let thread_ending = Arc::clone(&ending);
        let thread_conversations = Arc::clone(&conversations);
        next_number += 1;
        let number: u64 = next_number;
        held(&conversations).push(Conversation {
            number,
            stream: Arc::clone(&shared_stream),
            silent_since: Some(Instant::now()),
        });
        // What:     Spawn one named thread for the conversation.
        // Why:      Reading a line and waiting for the event loop stay off the accepting
        //           thread and off every other client.
        let spawned = std::thread::Builder::new()
            .name("nws-control-client".to_string())
            .spawn(move || {
                let ended =
                    handle_connection(thread_stream, &thread_sender, &thread_ending, |since| {
                        return note_silence(&thread_conversations, number, since);
                    });
                if let Err(error) = ended {
                    warn!("control connection ended with error: {error}");
                }
                forget(&thread_conversations, number);
            });
        if let Err(error) = spawned {
            forget(&conversations, number);
            warn!("spawning a control conversation thread failed: {error}");
            tell_client(
                shared_stream.as_ref(),
                "err session busy: the system gave no further thread",
            );
        }
    }
}

/// Frees the reserved descriptor to accept one client and tell it no descriptor is left.
///
/// What:
///      `fn refuse_when_no_file_is_left(listener: &UnixListener, reserve: &mut Option<File>)`.
///  Closes the reserve,
///  accepts one waiting client,
///  writes the busy refusal,
///  closes that client,
///  and opens the reserve again.
/// Why:
///       At the open-file limit the listening socket's accept fails;
///  freeing one descriptor is the smallest way to say something to the client instead of leaving it silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhenNoFileIsLeft(listener: UnixListener, reserve: Option<File>): void
/// ```
fn refuse_when_no_file_is_left(
    listener: &UnixListener,
    reserve: &mut Option<File>,
) {
    // What:     `reserve.take()` moves the file out and drops it at the end of this statement,
    //           closing its descriptor.
    // Why:      Frees one descriptor for `accept` below.
    let _removed: Option<File> = reserve.take();
    match listener.accept() {
        Ok((stream, _address)) => {
            tell_client(&stream, "err session busy: no file descriptor available");
        }
        Err(error) => {
            warn!("control accept failed while no file descriptor was left: {error}");
        }
    }
    // What:     Open `/dev/null` again to restore the reserve for the next shortage.
    // Why:      Each shortage needs one descriptor to free.
    *reserve = File::open("/dev/null").ok();
    if reserve.is_none() {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
    }
}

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
fn handle_connection(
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
fn tell_client(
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
