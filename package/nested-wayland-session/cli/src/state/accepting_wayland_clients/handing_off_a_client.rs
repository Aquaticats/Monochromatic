//! The accepted clients a Wayland door hands to the event loop.
//!
//! What:
//!  The state of one accepted client while the event loop has not taken it,
//!  the shared lock and reserve of the door,
//!  and the two answers about whether the client still waits.
//! Why:
//!  Accepting and registering touch the same client socket and reserve,
//!  so one owner takes each socket under the shared lock.

/// What:
///  The socket type.
///  The shared lock and its guard and poisoning answer.
///  The atomic reference count.
///  The two time types of a waiting client.
/// Why:
///  One accepted client socket is shared through a mutex and carries a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a socket, a lock and two numbers.
/// ```
use std::{
    os::unix::net::UnixStream,
    sync::{
        Arc,
        Mutex,
        MutexGuard,
        PoisonError,
    },
    time::{
        Duration,
        Instant,
    },
};

/// What:
///  One open file kept in reserve for a full descriptor table.
/// Why:
///  The display door holds it in its shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::OpenFileInReserve;

/// How long the accepting thread sleeps in poll while a handed-off client still waits for the loop.
///
/// What:
///  `pub(super) const PENDING_POLL_PAUSE: Duration = Duration::from_millis(50);`.
/// Why:
///  The loop marks a client taken in shared state,
///  and this pause is how soon the thread notices and leaves the waiting list;
///  idle with no pending client the thread sleeps in poll with no timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PENDING_POLL_PAUSE_MS = 50;
/// ```
pub(super) const PENDING_POLL_PAUSE: Duration = Duration::from_millis(50);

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
pub(super) enum Handoff {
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
///  `pub(super) struct WaitingClient { socket: Arc<Mutex<Handoff>>, deadline: Instant }`.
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
pub(super) struct WaitingClient {
    /// Where the one client socket is and who took it.
    pub(super) socket: Arc<Mutex<Handoff>>,
    /// The instant after which the thread refuses the client.
    pub(super) deadline: Instant,
}

/// The Wayland door's lock and one open file kept in reserve,
///  shared by the accepting thread and the event loop.
///
/// What:
///  `pub(super) struct WaylandDoor { lock: Mutex<()>, reserve: Option<OpenFileInReserve> }`.
///  The lock serializes descriptor use between accepting and inserting a client,
///  and the reserve keeps the door able to answer when no file is left.
/// Why:
///  Both threads open descriptors near the open-file limit,
///  so one reserve shared between them keeps the door able to answer without ending a connection slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaylandDoor = { lock: Mutex<void>; reserve: OpenFileInReserve | undefined };
/// ```
pub(super) struct WaylandDoor {
    /// The lock that serializes accept,
    ///  refusal and registration.
    pub(super) lock: Mutex<()>,
    /// The one open file kept in reserve so the session can answer when no file is left.
    pub(super) reserve: Option<OpenFileInReserve>,
}

/// Locks the shared door state,
/// recovering it if a thread panicked while holding it.
///
/// What:
///  `impl WaylandDoor { fn lock(&self) -> MutexGuard<'_, ()> }`.
/// Why:
///  Accept,
///  refusal and registration touch the reserve and descriptor table in one serial order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// door.lock();
/// ```
impl WaylandDoor {
    /// Takes the shared lock around descriptor use and the reserve.
    pub(super) fn lock(&self) -> MutexGuard<'_, ()> {
        return self.lock.lock().unwrap_or_else(PoisonError::into_inner);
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
pub(in crate::state) struct HandedOffClient {
    /// Where the one client socket is and who took it.
    pub(super) socket: Arc<Mutex<Handoff>>,
    /// The shared listener descriptor and spare descriptor of the display door.
    pub(super) door: Arc<WaylandDoor>,
}

/// Takes the waiting client's socket when neither side took it yet,
///  storing `outcome` in its place.
///
/// What:
///  `pub(super) fn take_waiting_client(socket, outcome) -> Option<UnixStream>` locks the shared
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
pub(super) fn take_waiting_client(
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
///  `pub(super) fn still_waiting(socket) -> bool` locks the shared state and checks for `Waiting`.
/// Why:
///  A client the loop took or the accepting thread refused leaves the waiting list.
pub(super) fn still_waiting(socket: &Mutex<Handoff>) -> bool {
    let held: MutexGuard<'_, Handoff> = socket.lock().unwrap_or_else(PoisonError::into_inner);
    return matches!(&*held, Handoff::Waiting(_));
}
