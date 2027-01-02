//! What:
//!  The control socket's accepting thread:
//!  who gets a place,
//!  who waits for none,
//!  and who is refused.
//! Why:
//!  It only hands a connection to a bounded conversation or tells the client it is refused,
//!  so one client's silence or a stuck event loop cannot hold another client without an end.

/// What:
///      Grouped `use` of the descriptor accessor,
///      the error kind,
///      socket types,
///      shared state,
///      and time.
/// Why:
///       The accept loop checks whether a client waits,
///      hands each connection to a conversation thread,
///  and remembers since when each client says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import { AtomicBool, AtomicNumber } from 'node:atomic';
/// ```
use std::{
    io::ErrorKind,
    net::Shutdown,
    os::unix::{
        io::AsRawFd,
        net::{
            UnixListener,
            UnixStream,
        },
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
    },
    time::Instant,
};

/// What:
///      `use smithay::reexports::calloop::channel::Sender;`.
///  The sending half of the calloop cross-thread channel to the event loop.
/// Why:
///       Each conversation gets its own copy to forward commands on.
use smithay::reexports::calloop::channel::Sender;

/// What:
///  One open file kept in reserve for a full descriptor table.
/// Why:
///  The accept loop gives the reserved place up only for a waiting client
///  and keeps the refused client's number as the next reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::{
    OpenFileInReserve,
    no_open_file_is_left,
};

/// What:
///      `use tracing::warn;`.
///  Structured log macro.
/// Why:
///       Report accept failures and per-connection failures without ending the control API.
use tracing::warn;

/// What:
///      Grouped `use` of one client's conversation,
///      the control request type,
///      the bounds,
///      and the accept pause.
/// Why:
///       The accepting thread starts conversations and needs the bounds the control module owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleConnection, tellClient } from './answering_one_client';
/// ```
use super::{
    ACCEPT_RETRY_PAUSE,
    CLIENT_IO_BOUND,
    ControlRequest,
    MAX_CONVERSATIONS,
    answering_one_client::{
        handle_connection,
        tell_client,
    },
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
            // A conversation that is silent already keeps its first moment: it is silent since it was accepted, however
            // late its own thread came to run.
            conversation.silent_since = match since {
                Some(moment) => conversation.silent_since.or(Some(moment)),
                None => None,
            };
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
///      `pub(super) fn control_thread(listener: UnixListener, sender: Sender<ControlRequest>, ending: Arc<AtomicBool>)`.
///  Owns the listening socket,
///  accepts every connection,
///  and hands it to a bounded conversation thread or answers a refusal line itself.
///  Reads the shared ending flag so a new client hears the session is ending.
/// Why:
///       Accepting stays separate from serving,
///  so a silent client or a stuck event loop never stops the door being opened or the refusal being said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function controlThread(listener: UnixListener, sender: Sender<ControlRequest>, ending: { value: boolean }): void
/// ```
pub(super) fn control_thread(
    listener: UnixListener,
    sender: Sender<ControlRequest>,
    ending: Arc<AtomicBool>,
) {
    // What:     The conversations running now, shared with their threads.
    // Why:      Bounds the work done at once to `MAX_CONVERSATIONS`.
    let conversations: Arc<Conversations> = Arc::new(Mutex::new(Vec::new()));
    let mut next_number: u64 = 0;
    // What:     One open file kept in reserve for the session's control door.
    // Why:      When the process reaches its open-file limit the door still has one place
    //           to accept a client and tell it the session is busy.
    let reserve: Option<OpenFileInReserve> = OpenFileInReserve::open().ok();
    loop {
        // What:     Wait in `poll` until a client is in the listener's queue.
        // Why:      An `accept` that waited for a client reserves a descriptor number in the process's
        //           table that `/proc` does not show, so a full door waits here with its reserve held.
        if let Err(error) = wait_for_a_client(&listener) {
            warn!("control accept poll failed: {error}; retrying");
            std::thread::sleep(ACCEPT_RETRY_PAUSE);
            continue;
        }
        // What:     `listener.accept()` returns the next connection.
        // Why:      Every control client arrives through the listening socket.
        let stream = match listener.accept() {
            Ok((stream, _address)) => stream,
            Err(error) if no_open_file_is_left(&error) => {
                refuse_when_no_file_is_left(&listener, reserve.as_ref());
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

/// How long `poll` waits for a client on the control socket without a bound.
///
/// What:
///  `const NO_DEADLINE: libc::c_int = -1;`.
///  The negative timeout `poll` reads as waiting until a descriptor is ready.
/// Why:
///  A full control door with no client waiting sits in `poll` with its reserve held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_DEADLINE = -1;
/// ```
const NO_DEADLINE: libc::c_int = -1;

/// Waits until a client is in the listener's queue.
///
/// What:
///      `fn wait_for_a_client(listener: &UnixListener) -> std::io::Result<()>`.
///  Polls the listening descriptor without a deadline until it is readable,
///  retrying when a signal interrupts the wait,
///  and answers a poll failure that is nothing else.
/// Why:
///       Linux reserves a descriptor number when `accept` starts waiting before a client arrives,
///  so waiting in `poll` keeps every place the process holds visible and the reserve held.
fn wait_for_a_client(listener: &UnixListener) -> std::io::Result<()> {
    loop {
        let mut watched = libc::pollfd {
            fd: listener.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `poll` reads the one local `pollfd` and writes only into its `revents`.
        let polled = unsafe { libc::poll(&raw mut watched, 1, NO_DEADLINE) };
        if polled >= 0 {
            return Ok(());
        }
        // What: `std::io::Error::last_os_error()` reads the kernel's failure for this thread.
        // Why:  only a signal that interrupted the wait is asked again.
        let error = std::io::Error::last_os_error();
        if error.kind() != ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// Says whether a client already waits in the listener's queue.
///
/// What:
///      `fn a_client_is_waiting(listener: &UnixListener) -> bool`.
///  Polls the listening descriptor with no wait and answers whether it is readable.
/// Why:
///       Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///  so the door asks first and keeps its reserve when nobody is there.
fn a_client_is_waiting(listener: &UnixListener) -> bool {
    let mut watched = libc::pollfd {
        fd: listener.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: `poll` reads the one local `pollfd` and writes only into its `revents`.
    let polled = unsafe { libc::poll(&raw mut watched, 1, 0) };
    return polled > 0 && watched.revents & libc::POLLIN != 0;
}

/// Takes the control reserve back while one place is free and logs a failure.
///
/// What:
///      `fn take_the_reserve_back(reserve: &OpenFileInReserve) -> bool`.
///  Duplicates the standing file into the held place and logs when no place is free.
/// Why:
///       A refuse pass that found nobody waiting restores its reserve at once.
fn take_the_reserve_back(reserve: &OpenFileInReserve) -> bool {
    return match reserve.take_back() {
        Ok(true) => true,
        Ok(false) => {
            warn!("the control reserve could not be taken back: no file descriptor is free");
            false
        }
        Err(error) => {
            warn!("the control reserve could not be taken back: {error}");
            false
        }
    };
}

/// Frees the reserved descriptor to accept one client and tell it no descriptor is left.
///
/// What:
///      `fn refuse_when_no_file_is_left(listener: &UnixListener, reserve: Option<&OpenFileInReserve>)`.
///  Gives one waiting client the reserved place,
///  writes the busy refusal,
///  and keeps that client's descriptor number as the next reserve.
/// Why:
///       At the open-file limit the listening socket's accept fails;
///  freeing one descriptor is the smallest way to say something to the client instead of leaving it silent,
///  and the refused client's own descriptor becomes the reserve before it closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhenNoFileIsLeft(listener: UnixListener, reserve: Option<OpenFileInReserve>): void
/// ```
fn refuse_when_no_file_is_left(
    listener: &UnixListener,
    reserve: Option<&OpenFileInReserve>,
) {
    let Some(kept_file) = reserve else {
        warn!("control accept failed while no file descriptor was left and no reserve is held");
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    };
    if !kept_file.is_held() && !take_the_reserve_back(kept_file) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    }
    if !a_client_is_waiting(listener) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    }
    kept_file.give_up();
    match listener.accept() {
        Ok((stream, _address)) => {
            tell_client(&stream, "err session busy: no file descriptor available");
            if let Err(error) = kept_file.keep_number_of(stream) {
                warn!("keeping a reserve descriptor after a control refusal failed: {error}");
            }
        }
        Err(error) => {
            warn!("control accept failed while no file descriptor was left: {error}");
        }
    }
    if !kept_file.is_held() && !take_the_reserve_back(kept_file) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
    }
}
