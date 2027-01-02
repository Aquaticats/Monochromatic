//! The Unix-socket control API.
//!
//! A dedicated thread owns the listening socket and only accepts connections.
//!  Each accepted client gets a bounded conversation thread,
//!  which parses each request line,
//!  forwards it to the main (event-loop) thread over a calloop channel together with
//!  a one-shot reply channel and a one-shot started channel,
//!  waits for the started signal within `EVENT_LOOP_WAIT_BOUND` and then for the `Response`,
//!  and writes it back.
//!  A client above the conversation cap,
//!  a client that says nothing,
//!  a client whose event loop does not answer,
//!  and a client meeting an ending session all hear a refusal or timeout line.
//!  Executing on the main thread is required because screenshot readback
//! and input injection must touch the GL context and seat,
//!  which live there.

/// What:
///      Grouped `use` of the socket path,
///  the one-shot channels,
///  and time.
/// Why:
///       The control start binds a path and wires the channel bridges whose senders cross threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from "node:net"; // and a promise to await the main thread's reply
/// ```
use std::{
    path::Path,
    sync::{
        Arc,
        atomic::AtomicBool,
        mpsc::SyncSender,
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
///      Grouped `use` of the protocol and state items.
/// Why:
///       The control request carries a parsed command and its response,
///  and the event-loop callback runs against the compositor state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, Response } from "./protocol"; ...
/// ```
use crate::{
    control_socket::bind_listener,
    lazy_error_text::failed_error,
    protocol::{
        Command,
        Response,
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
pub(crate) const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(10);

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

/// How long a control client may take for the rest of a line it has begun,
/// and how long it keeps its place when it only says nothing and another client needs it.
///
/// What:
///      `pub const CLIENT_IO_BOUND: Duration = Duration::from_secs(5);`.
///  The longest wait for one request line or one write to finish;
///  its sibling `Instant` is a moment on a clock,
///  and `Duration` states the unit in the type.
/// Why:
///       A client that stops mid-line must not hold a conversation for good,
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

/// What:
///      `mod answering_one_client;`.
///  Declares the sibling module that holds one client's conversation and the line a refused client gets.
/// Why:
///       Who gets a place and what is said to one client change for different reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { handleConnection } from './answering_one_client';
/// ```
mod answering_one_client;

/// What:
///      `mod serving_clients;`.
///  Declares the sibling module that accepts control clients and gives each a place.
/// Why:
///       Keeps accepting,
///  per-client bounds and refusals,
///  and request dispatch out of this file's interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { controlThread } from './serving_clients';
/// ```
mod serving_clients;

/// What:
///      `use serving_clients::control_thread;`.
///  Brings the accepting loop into this module for `start` and the unit tests.
/// Why:
///       `start` spawns it and the tests call it directly.
use serving_clients::control_thread;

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
///      `pub struct ControlRequest { pub command: Command, pub reply: SyncSender<Response>, pub started: SyncSender<()> }`.
///  `SyncSender<Response>` and `SyncSender<()>` are the sending halves of bounded one-shot channels
///  the main thread answers and signals on.
/// Why:
///       Carries both the work and the ways to say it was taken and to return its result across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlRequest = { command: Command; reply: (r: Response) => void; started: () => void };
/// ```
pub struct ControlRequest {
    /// The parsed command to execute on the main thread.
    pub command: Command,
    /// One-shot channel the main thread sends the response back on.
    pub reply: SyncSender<Response>,
    /// One-shot channel the main thread signals after it ran the request or scheduled its timed answer.
    pub started: SyncSender<()>,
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
        let _ = request.started.send(());
    }
}

/// What:
///      `pub fn start(loop_handle: &LoopHandle<Compositor>, socket_path: &Path) -> Result<()>`.
///  Borrows the loop handle (to insert the channel source) and the socket path.
///  The loop-handle lifetime is elided,
///  matching `child.rs`.
/// Why:
///       Keeps the released library entry point unchanged for callers outside this crate;
///  the session itself starts it with the shared ending flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(loopHandle, socketPath): void { return startWithEnding(loopHandle, socketPath, { value: false }); }
/// ```
pub fn start(
    loop_handle: &LoopHandle<Compositor>,
    socket_path: &Path,
) -> Result<()> {
    return start_with_ending(
        loop_handle,
        socket_path,
        Arc::new(AtomicBool::new(false)),
    );
}

/// Bind the control socket,
///  register the channel source,
///  and spawn the control thread with a shared session-ending flag.
///
/// What:
///      `pub(crate) fn start_with_ending(loop_handle: &LoopHandle<Compositor>, socket_path: &Path, ending: Arc<AtomicBool>) -> Result<()>`.
///  Same steps as `start`,
///  and the flag is shared with the Wayland display socket's accepting thread.
/// Why:
///       Both doors tell a new client the session is ending when a quit request has been taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithEnding(loopHandle, socketPath, ending): void { ... }
/// ```
pub(crate) fn start_with_ending(
    loop_handle: &LoopHandle<Compositor>,
    socket_path: &Path,
    ending: Arc<AtomicBool>,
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
    //           control_thread(listener, sender, ending)).context(...)?;`. Spawn the named control
    //           thread, moving the listener, sender and ending flag into it.
    // Why:      Keep blocking socket I/O off the event-loop thread.
    std::thread::Builder::new()
        .name("nws-control".to_string())
        .spawn(move || control_thread(listener, sender, ending))
        .context("spawning the control thread")?;

    // What:     `Ok(())`. Success.
    // Why:      Signal the control API is up.
    return Ok(());
}

/// Unit tests for the control thread's acceptance loop.
#[cfg(test)]
#[path = "control_tests.rs"]
mod tests;
