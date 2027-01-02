//! What:
//!  The Wayland display socket's accepting thread,
//!  the handoff of each accepted client to the event loop,
//!  and the protocol error a refused client hears.
//! Why:
//!  Accepting stays off the event loop,
//!  so a stuck loop does not leave a new Wayland client in front of a door nobody opens;
//!  the thread takes a connection,
//!  hands it to the loop within `EVENT_LOOP_WAIT_BOUND`,
//!  and refuses a client the loop cannot take in a Wayland protocol error.

/// What:
///  Grouped `use` of the file descriptor accessor,
///  writing,
///  the socket and file types,
///  shared flags and counters,
///  and time.
/// Why:
///  The thread polls the listener,
///  holds one spare descriptor for the file-full state,
///  and writes the Wayland wire error itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import { writeSync, openSync } from 'node:fs'; import { AtomicBool } from 'node:atomic';
/// ```
use std::{
    fs::File,
    io::ErrorKind,
    os::unix::{
        io::{
            AsRawFd,
            FromRawFd,
            RawFd,
        },
        net::UnixStream,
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
    time::{
        Duration,
        Instant,
    },
};

/// What:
///  `use anyhow::{Context, Result};`.
///  Error helpers.
/// Why:
///  Spawning the accepting thread returns `Result`.
use anyhow::{
    Context,
    Result,
};

/// What:
///  `use smithay::reexports::calloop::channel::Sender;`.
///  The sending half of the calloop cross-thread channel to the event loop.
/// Why:
///  Each accepted client is handed to the loop on it.
use smithay::reexports::calloop::channel::Sender;

/// What:
///  `use smithay::reexports::wayland_server::ListeningSocket;`.
///  The Wayland server library's listening socket,
///  which picks the `wayland-N` name and removes a stale path.
/// Why:
///  The accepting thread owns this socket in place of the event-loop source Smithay offered.
use smithay::reexports::wayland_server::ListeningSocket;

/// What:
///  `use tracing::warn;`.
///  Structured log macro.
/// Why:
///  Accept and refusal failures are logged without ending the session.
use tracing::warn;

/// What:
///  The control module's constants the thread reuses.
///  `ACCEPT_RETRY_PAUSE` is the pause after an accept error,
///  and `EVENT_LOOP_WAIT_BOUND` bounds the wait for the loop to take a client.
/// Why:
///  The compositor already states those bounds;
///  one set of values keeps the doors consistent.
use crate::control::{
    ACCEPT_RETRY_PAUSE,
    EVENT_LOOP_WAIT_BOUND,
};

/// What:
///  The per-client state the wayland-server library requires.
/// Why:
///  A handed-off stream is inserted into the display with this value.
use crate::state::wayland_clients::ClientState;

/// What:
///  The Wayland protocol refusal and the reserve helper from the sibling refusal module.
/// Why:
///  Accepting and registering log a refused client with this protocol error,
///  and a refused client's descriptor becomes another reserve.
use super::refusing_wayland_clients::{
    refuse_wayland_client,
    reserve_from_refused_client,
};

/// How long the accepting thread sleeps in poll while a handed-off client still waits for the loop.
///
/// What:
///  `const PENDING_POLL_PAUSE: Duration = Duration::from_millis(50);`.
/// Why:
///  The loop marks a client taken in shared state,
///  and this pause is how soon the thread notices and leaves the waiting list;
///  idle with no pending client the thread sleeps in poll with no timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PENDING_POLL_PAUSE_MS = 50;
/// ```
const PENDING_POLL_PAUSE: Duration = Duration::from_millis(50);

/// One accepted client's one socket and who owns it.
///
/// What:
///  `enum Handoff` has `Waiting(UnixStream)` while neither side took the socket,
///  `Taken` once the event loop owns it,
///  and `Refused` once the accepting thread is refusing it.
/// Why:
///  One descriptor has one owner at a time,
///  so accepting needs no second descriptor to refuse with,
///  and a client the loop took is never refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handoff = { kind: 'waiting'; stream: UnixStream } | { kind: 'taken' } | { kind: 'refused' };
/// ```
enum Handoff {
    /// The socket is still waiting for either side to take it.
    Waiting(
        /// The connected client socket whose owner is not decided yet.
        UnixStream,
    ),
    /// The event loop took the socket to insert into the display.
    Taken,
    /// The accepting thread took the socket to refuse it.
    Refused,
}

/// One accepted client waiting for the event loop to take it.
///
/// What:
///  `struct WaitingClient { socket: Arc<Mutex<Handoff>>, deadline: Instant }`.
///  The shared state holds the one client socket until either side takes it,
///  and `deadline` is when the thread stops waiting and refuses.
/// Why:
///  The accepting thread keeps the one socket until the loop takes it,
///  so it can write a refusal if the loop is stuck without using a second descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingClient = { socket: { state: Handoff }; deadline: number };
/// ```
struct WaitingClient {
    /// Where the one client socket is and who took it.
    socket: Arc<Mutex<Handoff>>,
    /// The instant after which the thread refuses the client.
    deadline: Instant,
}

/// The Wayland door's listener descriptor and reserved descriptors,
///  shared by the accepting thread and the event loop.
///
/// What:
///  `struct WaylandDoor { listener_fd: RawFd, reserves: Mutex<Vec<File>> }`.
///  `listener_fd` duplicates the always-open listener over a refused client's number to keep a spare descriptor,
///  and the lock serializes descriptor use between accepting and inserting a client.
/// Why:
///  Both threads open descriptors near the open-file limit,
///  and a spare kept for every refused client keeps the door able to answer without ending a connection slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaylandDoor = { listenerFd: number; reserves: File[] };
/// ```
struct WaylandDoor {
    /// The listening socket's descriptor,
    /// kept open for the whole session.
    listener_fd: RawFd,
    /// Spare descriptors kept open so the session can answer when no file is left.
    reserves: Mutex<Vec<File>>,
}

/// Locks the shared door state,
/// recovering it if a thread panicked while holding it.
///
/// What:
///  `impl WaylandDoor { fn lock(&self) -> MutexGuard<'_, Vec<File>> }`.
/// Why:
///  Accept,
///  refusal and registration touch the reserves and descriptor table in one serial order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// door.lock();
/// ```
impl WaylandDoor {
    /// Takes the shared lock around the reserve descriptors.
    fn lock(&self) -> MutexGuard<'_, Vec<File>> {
        return self.reserves.lock().unwrap_or_else(PoisonError::into_inner);
    }
}

/// One client handed across the channel to the event loop.
///
/// What:
///  `struct HandedOffClient { socket: Arc<Mutex<Handoff>>, door: Arc<WaylandDoor> }`.
///  The shared state holds the one client socket until the loop takes it or the accepting thread marks it refused,
///  and the door holds the shared reserve and lock.
/// Why:
///  The loop inserts the client into the display on its own thread,
///  where the display's state lives,
///  and needs the same reserve the accepting thread uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HandedOffClient = { socket: { state: Handoff }; door: WaylandDoor };
/// ```
pub(super) struct HandedOffClient {
    /// Where the one client socket is and who took it.
    socket: Arc<Mutex<Handoff>>,
    /// The shared listener descriptor and spare descriptor of the display door.
    door: Arc<WaylandDoor>,
}

/// Takes the waiting client's socket when neither side took it yet,
///  storing `outcome` in its place.
///
/// What:
///  `fn take_waiting_client(socket, outcome) -> Option<UnixStream>` locks the shared
///  state and returns the socket only while it is still `Waiting`.
/// Why:
///  One owner takes the socket under the lock,
///  so the loop never inserts a refused client and the accepting thread never refuses a taken one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeWaitingClient(socket, outcome): UnixStream | undefined {
///   if (socket.state.kind !== 'waiting') return undefined;
///   const stream = socket.state.stream; socket.state = outcome; return stream;
/// }
/// ```
fn take_waiting_client(
    socket: &Mutex<Handoff>,
    outcome: Handoff,
) -> Option<UnixStream> {
    let mut held: MutexGuard<'_, Handoff> = socket.lock().unwrap_or_else(PoisonError::into_inner);
    if !matches!(&*held, Handoff::Waiting(_)) {
        return None;
    }
    let Handoff::Waiting(stream) = std::mem::replace(&mut *held, outcome) else {
        return None;
    };
    return Some(stream);
}

/// Says whether the client is still waiting for either side to take its socket.
///
/// What:
///  `fn still_waiting(socket) -> bool` locks the shared state and checks for `Waiting`.
/// Why:
///  A client the loop took or the accepting thread refused leaves the waiting list.
fn still_waiting(socket: &Mutex<Handoff>) -> bool {
    let held: MutexGuard<'_, Handoff> = socket.lock().unwrap_or_else(PoisonError::into_inner);
    return matches!(&*held, Handoff::Waiting(_));
}

/// The channel event source's callback:
///  insert each handed-off client into the display and mark it taken.
///
/// What:
///  `fn take_handed_off_client(event: Event<HandedOffClient>, _metadata: &mut (), state: &mut Compositor)`.
///  A failure registering the client is logged and the client is refused with a Wayland error,
///  so an error about one client leaves the session running.
/// Why:
///  The display's handle is reached through the compositor state on the loop thread,
///  and the client still holds its socket when registration fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeHandedOffClient(event, _metadata, state) {
///   if (event.kind === 'msg') {
///     state.displayHandle.insertClient(event.client.stream, new ClientState());
///     event.client.taken.value = true;
///   }
/// }
/// ```
pub(super) fn take_handed_off_client(
    event: smithay::reexports::calloop::channel::Event<HandedOffClient>,
    _metadata: &mut (),
    state: &mut crate::state::Compositor,
) {
    if let smithay::reexports::calloop::channel::Event::Msg(client) = event {
        let Some(stream) = take_waiting_client(&client.socket, Handoff::Taken) else {
            return;
        };
        insert_or_refuse_wayland_client(&mut state.display_handle, stream, &client.door);
    }
}

/// Registers one handed-off client,
///  refusing it in the Wayland protocol and restoring the reserve when registration fails.
///
/// What:
///  `fn insert_or_refuse_wayland_client(display_handle, stream, door)`.
///  Holds the door lock while `insert_client` runs;
///  on failure it writes `wl_display.error`,
///  and turns the client's descriptor into another reserve.
/// Why:
///  An error of one client never ends the session,
///  and the refused client's place stays taken so the full door answers the next client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertOrRefuse(display, stream, door) {
///   door.lock(() => {
///     try { display.insertClient(stream); }
///     catch (error) { refuse(stream, error); door.reserves.push(keepPlace(stream)); }
///   });
/// }
/// ```
fn insert_or_refuse_wayland_client(
    display_handle: &mut smithay::reexports::wayland_server::DisplayHandle,
    stream: UnixStream,
    door: &WaylandDoor,
) {
    // What:     Hold the shared door lock while the display takes the client.
    // Why:      The accepting thread and the display share one descriptor table and one list of reserves.
    let mut held: MutexGuard<'_, Vec<File>> = door.lock();
    // What:     Keep the client's descriptor number before `insert_client` consumes the stream.
    // Why:      If registration fails, that descriptor is still the open client socket.
    let raw_fd: RawFd = stream.as_raw_fd();
    let inserted = display_handle.insert_client(stream, Arc::new(ClientState::default()));
    if let Err(error) = inserted {
        // What:     Log and refuse the one client instead of ending the session.
        // Why:      A client Wayland cannot take must hear a Wayland error while others go on.
        warn!(
            "registering a connecting Wayland client with the nested display failed: {error}; refusing it"
        );
        // What:     `UnixStream::from_raw_fd(raw_fd)` takes the descriptor back into a stream we own.
        // Why:      libwayland's `wl_client_create` returns NULL without closing the descriptor it was
        //           given (its own caller closes it), so this is still the open client socket.
        // SAFETY:   `raw_fd` was open and owned by `stream`; `insert_client` failed after consuming it
        //           and left it open, and nothing else owns that number.
        let taken_back = unsafe { UnixStream::from_raw_fd(raw_fd) };
        refuse_wayland_client(
            &taken_back,
            &format!("the nested compositor could not take this Wayland client: {error}"),
        );
        // What:     Turn the refused client's descriptor into another reserve.
        // Why:      The client socket closes after the refusal while its place stays taken,
        //           so the next connection meets the full door instead of a fresh free place.
        if let Some(reserve) = reserve_from_refused_client(taken_back, door.listener_fd) {
            held.push(reserve);
        }
    }
}

/// Start the named accepting thread for the Wayland display socket.
///
/// What:
///  `pub(super) fn start_accepting_wayland_clients(listener, sender, ending) -> Result<()>`.
///  Spawns one thread that owns `listener`,
///  hands accepted clients to `sender`,
///  and reads `ending` to tell a new client the session is ending.
/// Why:
///  The listener must answer a new client whatever the event loop is doing,
///  and the thread is started once at session start so the thread limit never stops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAcceptingWaylandClients(listener, sender, ending) {
///   new Thread(() => acceptingLoop(listener, sender, ending)).start();
/// }
/// ```
pub(super) fn start_accepting_wayland_clients(
    listener: ListeningSocket,
    sender: Sender<HandedOffClient>,
    ending: Arc<AtomicBool>,
) -> Result<()> {
    std::thread::Builder::new()
        .name("nws-wayland-accept".to_string())
        .spawn(move || accepting_loop(listener, sender, ending))
        .context("spawning the Wayland accept thread")?;
    return Ok(());
}

/// The accepting thread's loop:
///  wait for a connection,
///  take it,
///  and hand it to the event loop or refuse it when the loop cannot take it.
///
/// What:
///  `fn accepting_loop(listener, sender, ending)`.
///  Holds the shared door for the file-full state and a list of clients still waiting for the loop.
/// Why:
///  It is the one place that owns the listening socket after startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptingLoop(listener, sender) {
///   const door = { reserve: open('/dev/null', 'r') };
///   const waiting = [];
///   while (true) { poll(...); acceptAll(...); }
/// }
/// ```
fn accepting_loop(
    listener: ListeningSocket,
    sender: Sender<HandedOffClient>,
    ending: Arc<AtomicBool>,
) {
    // What:     One shared door holds the listener descriptor and the spare descriptors.
    // Why:      The event loop and this thread must share both to keep the door able to refuse.
    let door: Arc<WaylandDoor> = Arc::new(WaylandDoor {
        listener_fd: listener.as_raw_fd(),
        reserves: Mutex::new(File::open("/dev/null").ok().into_iter().collect()),
    });
    let mut waiting: Vec<WaitingClient> = Vec::new();
    let listener_fd: RawFd = listener.as_raw_fd();
    loop {
        drop_waiting_clients_that_were_taken_or_expired(&mut waiting);
        let timeout_ms: libc::c_int = poll_timeout_of(&waiting);
        let mut watched = libc::pollfd {
            fd: listener_fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `poll` reads the one local `pollfd` and writes only into its `revents`.
        let polled = unsafe { libc::poll(&raw mut watched, 1, timeout_ms) };
        if polled < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == ErrorKind::Interrupted {
                continue;
            }
            warn!("Wayland accept poll failed: {error}; retrying");
            std::thread::sleep(ACCEPT_RETRY_PAUSE);
            continue;
        }
        drop_waiting_clients_that_were_taken_or_expired(&mut waiting);
        if polled == 0 {
            continue;
        }
        accept_what_is_ready(&listener, &door, &mut waiting, &sender, &ending);
    }
}

/// Accepts every connection the listener holds now and answers or hands each one on.
///
/// What:
///  `fn accept_what_is_ready(&listener, door, waiting, sender, ending)`.
///  Stops when the nonblocking listener says no connection is waiting.
/// Why:
///  One readiness wake can bring several connections.
fn accept_what_is_ready(
    listener: &ListeningSocket,
    door: &Arc<WaylandDoor>,
    waiting: &mut Vec<WaitingClient>,
    sender: &Sender<HandedOffClient>,
    ending: &Arc<AtomicBool>,
) {
    loop {
        let accepted = {
            // What:     Hold the door lock while the listener takes a client.
            // Why:      The event loop cannot take a free slot while an accept needs it.
            let mut held: MutexGuard<'_, Vec<File>> = door.lock();
            let accepted = listener.accept();
            if let Ok(Some(_)) = &accepted {
                // What:     Keep only one spare once a fresh client found a place.
                // Why:      Extra spares are for a full door and would waste places after a slot frees.
                held.truncate(1);
            }
            accepted
        };
        match accepted {
            Ok(Some(stream)) => {
                hand_off_client(stream, waiting, sender, ending, door);
            }
            Ok(None) => return,
            Err(error) if error.raw_os_error() == Some(libc::EMFILE) => {
                refuse_when_no_file_is_left(listener, door);
                return;
            }
            Err(error) => {
                warn!("Wayland accept failed: {error}; retrying");
                if error.kind() != ErrorKind::Interrupted {
                    std::thread::sleep(ACCEPT_RETRY_PAUSE);
                }
                return;
            }
        }
    }
}

/// Hands one fresh client to the event loop,
///  or refuses it when the loop is already gone.
///
/// What:
///  `fn hand_off_client(stream, waiting, sender, ending)`.
/// Why:
///  A client arriving after a quit request hears the session is ending,
///  a client whose handoff cannot be sent hears the compositor is shutting down,
///  and a sent one waits for the loop on the waiting list.
fn hand_off_client(
    stream: UnixStream,
    waiting: &mut Vec<WaitingClient>,
    sender: &Sender<HandedOffClient>,
    ending: &Arc<AtomicBool>,
    door: &Arc<WaylandDoor>,
) {
    if ending.load(Ordering::Relaxed) {
        refuse_wayland_client(&stream, "the nested compositor is ending");
        return;
    }
    let socket: Arc<Mutex<Handoff>> = Arc::new(Mutex::new(Handoff::Waiting(stream)));
    let handed = HandedOffClient {
        socket: Arc::clone(&socket),
        door: Arc::clone(door),
    };
    if sender.send(handed).is_err() {
        if let Some(untaken) = take_waiting_client(&socket, Handoff::Refused) {
            refuse_wayland_client(&untaken, "the nested compositor is shutting down");
        }
        return;
    }
    waiting.push(WaitingClient {
        socket,
        deadline: Instant::now() + EVENT_LOOP_WAIT_BOUND,
    });
}

/// Removes clients the loop took and refuses clients whose wait ran out.
///
/// What:
///  `fn drop_waiting_clients_that_were_taken_or_expired(waiting)`.
/// Why:
///  A taken client's copy is dropped so the display owns the only socket,
///  and an unexpired waiting client stays until its bound.
fn drop_waiting_clients_that_were_taken_or_expired(waiting: &mut Vec<WaitingClient>) {
    let now: Instant = Instant::now();
    let mut index: usize = 0;
    while index < waiting.len() {
        if !still_waiting(&waiting[index].socket) {
            let _dropped: WaitingClient = waiting.swap_remove(index);
            continue;
        }
        if now >= waiting[index].deadline {
            let expired: WaitingClient = waiting.swap_remove(index);
            let Some(stream) = take_waiting_client(&expired.socket, Handoff::Refused) else {
                continue;
            };
            refuse_wayland_client(
                &stream,
                &format!(
                    "the nested compositor did not take the connection within {EVENT_LOOP_WAIT_BOUND:?}; its event loop is busy or ending"
                ),
            );
            continue;
        }
        index += 1;
    }
}

/// How long the poll may wait before the next waiting client's deadline must be checked.
///
/// What:
///  `fn poll_timeout_of(waiting) -> c_int`.
///  `-1` with nothing waiting,
///  otherwise the shortest of the nearest deadline and `PENDING_POLL_PAUSE`,
///  in whole milliseconds rounded up.
/// Why:
///  `poll` takes a timeout in milliseconds,
///  and it must wake in time to drop a client the loop took.
fn poll_timeout_of(waiting: &[WaitingClient]) -> libc::c_int {
    if waiting.is_empty() {
        return -1;
    }
    let now: Instant = Instant::now();
    let mut shortest: Duration = PENDING_POLL_PAUSE;
    for client in waiting {
        let left: Duration = client.deadline.saturating_duration_since(now);
        if left < shortest {
            shortest = left;
        }
    }
    if shortest.subsec_nanos() % 1_000_000 != 0 || shortest.as_millis() == 0 {
        let rounded_up: u128 = shortest.as_millis().saturating_add(1);
        return libc::c_int::try_from(rounded_up).unwrap_or(libc::c_int::MAX);
    }
    return libc::c_int::try_from(shortest.as_millis()).unwrap_or(libc::c_int::MAX);
}

/// Frees the reserved descriptor to accept one client and tell it no descriptor is left.
///
/// What:
///  `fn refuse_when_no_file_is_left(listener, door)`.
///  Drops one reserve,
///  accepts one waiting client,
///  writes the refusal,
///  and turns that client's descriptor into another reserve.
/// Why:
///  At the open-file limit accept fails;
///  freeing one descriptor is the smallest way to say something to the client,
///  and the refused client's own descriptor becomes a reserve before it closes.
fn refuse_when_no_file_is_left(
    listener: &ListeningSocket,
    door: &WaylandDoor,
) {
    // What:     Hold the door lock across dropping one reserve and accepting the waiting client.
    // Why:      The event loop must not take the freed descriptor before this accept does.
    let mut held: MutexGuard<'_, Vec<File>> = door.lock();
    // What:     Drop one reserved descriptor now.
    // Why:      `accept` needs that one free descriptor number before it can take the client.
    drop(held.pop());
    match listener.accept() {
        Ok(Some(stream)) => {
            refuse_wayland_client(
                &stream,
                "the nested compositor has no file descriptor left for a Wayland client",
            );
            if let Some(reserve) = reserve_from_refused_client(stream, door.listener_fd) {
                held.push(reserve);
            }
        }
        Ok(None) => {}
        Err(error) => {
            warn!("Wayland accept failed while no file descriptor was left: {error}");
        }
    }
    if held.is_empty()
        && let Ok(reserve) = File::open("/dev/null")
    {
        held.push(reserve);
    }
    if held.is_empty() {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
    }
}

/// Unit tests for the accept thread and the refusal bytes.
#[cfg(test)]
#[path = "accepting_wayland_clients_tests.rs"]
mod tests;
