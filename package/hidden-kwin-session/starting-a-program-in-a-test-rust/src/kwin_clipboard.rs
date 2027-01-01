//! The hidden KWin session's clipboard,
//! read as a Wayland client of `ext_data_control_manager_v1`
//! over the session's own socket.
//!
//! `ext_data_control_manager_v1` is version 1 in the `wayland-protocols` staging protocols
//! ([`wayland_protocols::ext::data_control::v1`]).
//! A reader binds its manager for a seat and asks the compositor's device for the selection,
//! without a window or a keyboard focus,
//! which is what a compositor with `FocusStealingPreventionLevel=4` denies to `wl_data_device` clients.

/// Signal failure or completion on a channel.
/// What:
///     `Sender` is the sending half of a channel.
/// Why:
///     A worker thread sends its answer back to the waiting caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: `MessagePort`.
/// ```
use std::sync::mpsc::Sender;
/// The receiving half of a channel.
/// What:
///     `Receiver` receives what a `Sender` sent.
/// Why:
///     The caller waits for the worker's answer with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: `MessagePort`.
/// ```
use std::sync::mpsc::Receiver;
/// Create a channel.
/// What:
///     `channel` makes one connected sender and receiver pair.
/// Why:
///     The worker and the waiting caller share its two ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: `MessageChannel`.
/// ```
use std::sync::mpsc::channel;
/// Why a wait on a channel ended.
/// What:
///     `RecvTimeoutError` is either `Timeout` or `Disconnected`.
/// Why:
///     A timeout and a worker that ended without an answer need different messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecvTimeoutError = 'timeout' | 'disconnected';
/// ```
use std::sync::mpsc::RecvTimeoutError;
/// A file descriptor borrow.
/// What:
///     `AsFd` gives a borrowed descriptor from a type that owns one.
/// Why:
///     The read end of the data pipe is passed to `ext_data_control_offer_v1.receive`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a file descriptor number.
/// ```
use std::os::fd::AsFd;
/// One end of a pipe for clipboard data.
/// What:
///     `PipeReader` reads the bytes the source client writes and ends at end of file.
/// Why:
///     A Wayland clipboard transfer happens through a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createReadStream } from 'node:fs';
/// ```
use std::io::PipeReader;
/// One end of a pipe for clipboard data.
/// What:
///     `PipeWriter` is the write end passed to the source client.
/// Why:
///     The source client writes its text into it and closes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a writable file descriptor.
/// ```
use std::io::PipeWriter;
/// Make a pipe.
/// What:
///     `pipe` makes a connected read end and write end.
/// Why:
///     A clipboard transfer uses a pipe between the source client and this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `child_process` pipes or `fs` descriptors.
/// ```
use std::io::pipe;
/// Reading bytes from a pipe.
/// What:
///     `Read` is the trait whose `read_to_end` reads until end of file.
/// Why:
///     The whole clipboard text can be longer than one pipe buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::Read;
/// A connection to a local socket.
/// What:
///     `UnixStream` is one end of a Unix domain socket connection.
/// Why:
///     The compositor listens on a Unix socket named in the session's runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The caller names the compositor's socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `string`.
/// ```
use std::path::Path;
/// How long one step of a session may take.
/// What:
///     `STEP_LIMIT` is that package's wait limit.
/// Why:
///     A clipboard that never answers must end the wait with a clear message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STEP_LIMIT } from './kwin-for-a-test.ts';
/// ```
use crate::kwin_for_a_test::STEP_LIMIT;
/// The hidden KWin session.
/// What:
///     `HiddenKwin` owns the display socket of a session.
/// Why:
///     `HiddenKwin::clipboard_text` reads the clipboard of that session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin } from './kwin-for-a-test.ts';
/// ```
use crate::kwin_for_a_test::HiddenKwin;
/// A connection to a Wayland compositor.
/// What:
///     `Connection` wraps a Wayland socket and its protocol backend.
/// Why:
///     The clipboard is read over a second connection to the session's display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use wayland_client::Connection;
/// What a handler of events has to provide.
/// What:
///     `Dispatch` is the trait that names what happens to events of one interface.
/// Why:
///     The registry,
/// seat,
/// manager,
/// device and offer each need a handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: implementing an event listener interface.
/// ```
use wayland_client::Dispatch;
/// What a Wayland proxy is.
/// What:
///     `Proxy` is the trait every generated Wayland object implements.
/// Why:
///     The offer handler compares object numbers to find the selection's MIME types,
///     and the registry handler names the registry's event type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a typed remote object interface.
/// ```
use wayland_client::Proxy;
/// Names a queue that new objects' events go to.
/// What:
///     `QueueHandle` is that name.
/// Why:
///     Binding and creating objects needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::QueueHandle;
/// An event handler that ignores its interface's events.
/// What:
///     `delegate_noop!` writes a `Dispatch` implementation whose `event` does nothing.
/// Why:
///     The seat and the manager send events the reader does not need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an event without a listener is ignored.
/// ```
use wayland_client::delegate_noop;
/// Declares which handler type receives a child object's events.
/// What:
///     `event_created_child!` tells `wayland-client` that one new-id event creates an object
///     whose events go to the named handler type.
/// Why:
///     `ext_data_control_device_v1.data_offer` creates an offer object whose MIME types are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: the runtime needs the handler type for the new object.
/// ```
use wayland_client::event_created_child;
/// What the registry says it holds.
/// What:
///     `GlobalListContents` is the list of the compositor's services.
/// Why:
///     The registry handler's signature names this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::GlobalListContents;
/// Connect and list the compositor's services in one step.
/// What:
///     `registry_queue_init` hides a roundtrip and answers the list and an event queue.
/// Why:
///     The data-control manager and the seat are found in the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::registry_queue_init;
/// The registry's object.
/// What:
///     `WlRegistry` is the protocol's list of services.
/// Why:
///     Its handler is declared for this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::protocol::wl_registry::WlRegistry;
/// The seat's object.
/// What:
///     `WlSeat` is one group of input devices;
///     its sibling is another seat a compositor may offer.
/// Why:
///     `ext_data_control_manager_v1.get_data_device` makes a data device for a seat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::protocol::wl_seat::WlSeat;
/// The ext data-control device.
/// What:
///     `ExtDataControlDeviceV1` is the seat's clipboard reader connection,
///     and `Event` is its events.
/// Why:
///     Its `data_offer`,
/// `selection` and `primary_selection` events say what the clipboard holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_device_v1::{
    EVT_DATA_OFFER_OPCODE,
    Event as DeviceEvent,
    ExtDataControlDeviceV1,
};
/// The ext data-control manager.
/// What:
///     `ExtDataControlManagerV1` makes a data device for a seat.
/// Why:
///     The reader makes its device from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_manager_v1::ExtDataControlManagerV1;
/// An offer of clipboard data.
/// What:
///     `ExtDataControlOfferV1` is the selection's offered MIME types and the way to receive one,
///     and `Event` is its `offer` event.
/// Why:
///     The reader reads which text type is offered and asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_offer_v1::{
    Event as OfferEvent,
    ExtDataControlOfferV1,
};

/// The first MIME type the reader asks for when it is offered:
/// plain text encoded as UTF-8.
const TEXT_UTF8_MIME_TYPE: &str = "text/plain;charset=utf-8";

/// The second MIME type the reader asks for when it is offered:
/// the X11 name for UTF-8 text,
/// which Wayland clients also offer.
const UTF8_STRING_MIME_TYPE: &str = "UTF8_STRING";

/// The third MIME type the reader asks for when it is offered:
/// plain text with an unspecified encoding.
const TEXT_PLAIN_MIME_TYPE: &str = "text/plain";

/// The prefix every plain-text MIME type starts with.
const TEXT_MIME_TYPE_PREFIX: &str = "text/";

/// What:
///     One offer object the device announced and the MIME types it advertises.
/// Why:
///     The selection event names the offer's object number,
///     and the offer's own events must be collected before the reader chooses a type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OfferedData = { offer: ExtDataControlOfferV1; mimeTypes: string[] };
/// ```
struct OfferedData {
    /// The offer object the compositor created.
    offer: ExtDataControlOfferV1,
    /// The MIME types the offer announced so far.
    mime_types: Vec<String>,
}

/// What:
///     What the handlers fill in while the reader asks the compositor for the selection.
/// Why:
///     The events arrive in handlers of several object types and share this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReaderState = {
///   offers: OfferedData[];
///   selection: ExtDataControlOfferV1 | undefined;
///   selectionReceived: boolean;
/// };
/// ```
struct ReaderState {
    /// Every offer the device introduced on this connection.
    offers: Vec<OfferedData>,
    /// The offer that is the regular clipboard selection,
    /// or nothing when it is empty.
    selection: Option<ExtDataControlOfferV1>,
    /// Whether a `selection` event arrived at all.
    selection_received: bool,
}

/// What:
///     The registry's events while the reader lists the compositor's services.
/// Why:
///     `registry_queue_init` requires this handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.addEventListener('global', () => {});
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for ReaderState {
    /// Does nothing with a registry event.
    fn event(
        _state: &mut Self,
        _registry: &WlRegistry,
        _event: <WlRegistry as Proxy>::Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
    }
}

// What:     The seat sends name and capability events the reader does not need.
// Why:      A handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(ReaderState: ignore WlSeat);
// What:     The manager sends no events.
// Why:      A handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(ReaderState: ignore ExtDataControlManagerV1);

/// What:
///     The device's events that announce offers and selections.
/// Why:
///     The selection event names the offer whose MIME types the reader then reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// device.addEventListener('data_offer', (event) => { ... });
/// device.addEventListener('selection', (event) => { ... });
/// ```
impl Dispatch<ExtDataControlDeviceV1, ()> for ReaderState {
    /// Records an offer or this connection's selection.
    fn event(
        state: &mut Self,
        _device: &ExtDataControlDeviceV1,
        event: DeviceEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        // What:     `match event { ... }` runs the arm whose pattern the event matches.
        // Why:      The data offer, selection and primary selection events each mean something different.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (event.kind) { ... }
        // ```
        match event {
            // What:     `DeviceEvent::DataOffer { id }` carries the new offer object.
            // Why:      Its own events announce the MIME types and are collected under this object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'data_offer': state.offers.push({ offer: event.id, mimeTypes: [] }); break;
            // ```
            DeviceEvent::DataOffer {
                id,
            } => {
                state.offers.push(OfferedData {
                    offer: id,
                    mime_types: Vec::new(),
                });
            }
            // What:     `DeviceEvent::Selection { id }` carries the selection's offer, or `None` for an empty clipboard.
            // Why:      This is the answer the reader waits for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'selection': state.selection = event.id ?? undefined; state.selectionReceived = true; break;
            // ```
            DeviceEvent::Selection {
                id,
            } => {
                // What:     `.take()` moves the old selection out and leaves `None`; `if let Some(previous)` runs when there was one.
                // Why:      The protocol asks the client to destroy an offer that a new selection replaces.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const previous = state.selection; state.selection = undefined;
                // if (previous) previous.destroy();
                // ```
                if let Some(previous) = state.selection.take() {
                    previous.destroy();
                }
                state.selection = id;
                state.selection_received = true;
            }
            // What:     `DeviceEvent::PrimarySelection { .. }` names the primary selection, which this reader ignores;
            //           `..` ignores every field it carries.
            // Why:      The song menu copies to the ordinary clipboard.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'primary_selection': break;
            // ```
            DeviceEvent::PrimarySelection {
                ..
            } => {
            }
            // What:     `DeviceEvent::Finished` says the device is no longer valid.
            // Why:      A fresh connection receives one after the compositor is done with it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'finished': break;
            // ```
            DeviceEvent::Finished => {
            }
            // `_` matches any event added later.
            _ => {
            }
        }
    }

    // What:     The device's `data_offer` event creates an `ExtDataControlOfferV1` whose events `ReaderState` handles.
    // Why:      Without this, `wayland-client` has no handler type for the new offer object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No 1:1 equivalent.
    // ```
    event_created_child!(ReaderState, ExtDataControlDeviceV1, [
        EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, ()),
    ]);
}

/// What:
///     The offer's events that list its MIME types.
/// Why:
///     The reader chooses a text type from this list before asking for the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// offer.addEventListener('offer', (event) => { ... });
/// ```
impl Dispatch<ExtDataControlOfferV1, ()> for ReaderState {
    /// Adds an advertised MIME type to the offer with the same object number.
    fn event(
        state: &mut Self,
        proxy: &ExtDataControlOfferV1,
        event: OfferEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        // What:     `OfferEvent::Offer { mime_type }` carries one MIME type as owned text.
        // Why:      Only an offer event adds a type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind !== 'offer') return;
        // ```
        let OfferEvent::Offer {
            mime_type,
        } = event
        else {
            return;
        };
        // What:     `.iter_mut()` lets `.find(...)` change the matching record;
        //           `.id()` is the proxy's stable object number, and `&proxy` borrows the handler's object.
        // Why:      The event names its offer only through the object it arrived on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = state.offers.find((record) => record.offer === proxy);
        // if (record) record.mimeTypes.push(event.mimeType);
        // ```
        if let Some(record) = state
            .offers
            .iter_mut()
            .find(|record| return record.offer.id() == proxy.id())
        {
            record.mime_types.push(mime_type);
        }
    }
}

/// What:
///     Chooses the text MIME type to ask for from the offered `mime_types`,
///     preferring UTF-8 plain text and then any text type,
///     or nothing when the offer has no text type.
/// Why:
///     A clipboard can hold an image or another non-text type;
///     a listener pasting text needs one of the text types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textMimeType(mimeTypes: string[]): string | undefined;
/// ```
fn text_mime_type(mime_types: &[String]) -> Option<String> {
    // What:     An array of the three preferred types is walked by `for ... in [...]`;
    //           `mime_types.iter().any(|offered| return offered == preferred)` is "some offered type equals preferred".
    // Why:      The preferred order matches `wl-clipboard-rs` and `wl-paste`:
    //           UTF-8 plain text first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const preferred of [TEXT_UTF8_MIME_TYPE, UTF8_STRING_MIME_TYPE, TEXT_PLAIN_MIME_TYPE]) {
    //   if (mimeTypes.includes(preferred)) return preferred;
    // }
    // ```
    for preferred in [
        TEXT_UTF8_MIME_TYPE,
        UTF8_STRING_MIME_TYPE,
        TEXT_PLAIN_MIME_TYPE,
    ] {
        if mime_types.iter().any(|offered| return offered == preferred) {
            // `.to_owned()` copies the borrowed constant into the owned `String` the request takes.
            return Some(preferred.to_owned());
        }
    }
    // What:     `.iter().find(|offered| return offered.starts_with(TEXT_MIME_TYPE_PREFIX))` finds the first type
    //           whose name starts with `text/`; `.cloned()` copies the found `String`.
    // Why:      Other text types such as `text/html` are still text the reader can return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mimeTypes.find((type) => type.startsWith('text/'));
    // ```
    return mime_types
        .iter()
        .find(|offered| return offered.starts_with(TEXT_MIME_TYPE_PREFIX))
        .cloned();
}

/// What:
///     Reads the clipboard of the compositor listening at `socket`
///     through `ext_data_control_manager_v1`,
///     and answers its text,
///     or nothing when the clipboard is empty or offers no text type.
///     Stops the test with a clear message when no answer arrives within [`STEP_LIMIT`]
///     or the connection or protocol fails.
/// Why:
///     A test checks what a listener pasting on a hidden KWin would receive
///     without a window or keyboard focus and without touching the owner's clipboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read_text(socket: string): string | undefined; // throws with a clear message on timeout or failure
/// ```
pub fn read_text(socket: &Path) -> Option<String> {
    // What:     `.to_path_buf()` copies the borrowed path into an owned `PathBuf` the worker thread keeps.
    // Why:      The worker outlives this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socketPath = socket;
    // ```
    let socket_path = socket.to_path_buf();
    // What:     `channel::<Result<Option<String>, String>>()` makes a channel whose messages are
    //           "the text or nothing, or the reason it failed".
    // Why:      The worker sends one answer and the caller can wait for it with a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = makeChannel<Result<string | undefined, string>>();
    // ```
    let (sender, receiver): (
        Sender<Result<Option<String>, String>>,
        Receiver<Result<Option<String>, String>>,
    ) = channel();
    // What:     `std::thread::spawn(move || ...)` runs the blocking Wayland work on a thread of its own; `move` hands it
    //           the sender and the socket path.
    // Why:      A blocking Wayland read must not wait without the deadline the caller checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startWorker(() => sender.send(read(socketPath)));
    // ```
    std::thread::spawn(move || {
        // `sender.send(...)` hands the worker's answer to the waiting caller; the result is ignored because a
        // caller that timed out is gone.
        let _ = sender.send(read_text_from_socket(&socket_path));
    });
    // What:     `receiver.recv_timeout(STEP_LIMIT)` waits for the worker's answer at most `STEP_LIMIT`.
    // Why:      Nothing may wait forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await receiveWithTimeout(receiver, STEP_LIMIT);
    // ```
    match receiver.recv_timeout(STEP_LIMIT) {
        // What:     `Ok(Ok(text))` is an answer that succeeded and holds the text or nothing.
        // Why:      Hand the text back to the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'ok': return answer.value;
        // ```
        Ok(Ok(text)) => {
            return text;
        }
        // What:     `Ok(Err(reason))` is an answer that failed, with the reason in owned text.
        // Why:      The test must stop with a message that names the socket and the reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'failed': throw new Error(`... ${reason}`);
        // ```
        Ok(Err(reason)) => {
            panic!(
                "the clipboard on the hidden session's display socket {} could not be read: {reason}",
                socket.display()
            );
        }
        // What:     `Err(RecvTimeoutError::Timeout)` says no answer came within `STEP_LIMIT`.
        // Why:      The test needs a clear message that names the limit and the socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'timeout': throw new Error(`... within ${STEP_LIMIT}`);
        // ```
        Err(RecvTimeoutError::Timeout) => {
            panic!(
                "the clipboard on the hidden session's display socket {} did not answer within {STEP_LIMIT:?}",
                socket.display()
            );
        }
        // What:     `Err(RecvTimeoutError::Disconnected)` says the worker ended without sending anything.
        // Why:      A quiet worker that never answered must still stop the test with a clear message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'disconnected': throw new Error(`... ended without an answer`);
        // ```
        Err(RecvTimeoutError::Disconnected) => {
            panic!(
                "the clipboard reader on the hidden session's display socket {} ended without an answer",
                socket.display()
            );
        }
    }
}

/// What:
///     The worker's side of [`read_text`]:
///     connects to `socket`,
///     binds `ext_data_control_manager_v1` version 1,
///     asks the seat's device for the selection,
///     receives the chosen text type through a pipe,
///     and answers the whole UTF-8 text or nothing.
/// Why:
///     The caller can put a deadline around this blocking exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTextFromSocket(socket: string): Result<string | undefined, string>;
/// ```
fn read_text_from_socket(socket: &Path) -> Result<Option<String>, String> {
    // What:     `UnixStream::connect(socket).map_err(no_connection)?` opens the socket and, on failure,
    //           turns the error into text and leaves this function with it.
    // Why:      A compositor that is gone has no clipboard to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = connect(socket); // throws a message on failure
    // ```
    let stream = UnixStream::connect(socket)
        .map_err(|error| return format!("cannot connect to {}: {error}", socket.display()))?;
    // What:     `Connection::from_socket(stream)` wraps the connected socket as a Wayland connection.
    // Why:      Protocol requests and events travel over it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const connection = makeWaylandConnection(stream);
    // ```
    let connection = Connection::from_socket(stream)
        .map_err(|error| return format!("cannot make a Wayland connection: {error}"))?;
    // What:     `registry_queue_init::<ReaderState>` waits for the service list and makes a queue.
    // Why:      The data-control manager and the seat are bound from that list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { globals, queue } = await listServices(connection);
    // ```
    let (globals, mut queue) = registry_queue_init::<ReaderState>(&connection)
        .map_err(|error| return format!("cannot list the compositor's services: {error}"))?;
    let handle = queue.handle();
    // What:     `globals.bind::<ExtDataControlManagerV1, _, _>(&handle, 1..=1, ())` asks for version 1 of
    //           the ext data-control manager.
    // Why:      `ext_data_control_manager_v1` is version 1 in the protocol and in KWin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = globals.bind('ext_data_control_manager_v1', 1);
    // ```
    let manager = globals
        .bind::<ExtDataControlManagerV1, _, _>(&handle, 1..=1, ())
        .map_err(|error| {
            return format!("the compositor offers no ext_data_control_manager_v1: {error}");
        })?;
    // What:     `globals.bind::<WlSeat, _, _>(&handle, 1..=10, ())` binds the compositor's seat.
    // Why:      The clipboard device belongs to a seat.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seat = globals.bind('wl_seat', 1, 10);
    // ```
    let seat = globals
        .bind::<WlSeat, _, _>(&handle, 1..=10, ())
        .map_err(|error| return format!("the compositor offers no wl_seat: {error}"))?;
    // What:     `manager.get_data_device(&seat, &handle, ())` makes the device for that seat.
    // Why:      The selection arrives on this device without a window or keyboard focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const device = manager.getDataDevice(seat);
    // ```
    // `_device` keeps the device proxy alive while its events arrive.
    let _device = manager.get_data_device(&seat, &handle, ());
    // What:     `ReaderState { offers: Vec::new(), selection: None, selection_received: false }` starts with
    //           no offers, an empty selection and no selection event seen yet.
    // Why:      The handlers fill these fields while the roundtrip runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = { offers: [], selection: undefined, selectionReceived: false };
    // ```
    let mut state = ReaderState {
        offers: Vec::new(),
        selection: None,
        selection_received: false,
    };
    // What:     `queue.roundtrip(&mut state)` sends what is queued and dispatches events until the compositor answered.
    // Why:      The first `selection` event is sent when the device is bound, so it arrives in this roundtrip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await queue.roundtrip(state);
    // ```
    queue
        .roundtrip(&mut state)
        .map_err(|error| return format!("the clipboard selection did not arrive: {error}"))?;
    // `assert!`-free error: a compositor that sent no selection event is a protocol failure.
    if !state.selection_received {
        return Err("the compositor sent no selection event".to_owned());
    }
    // What:     `let Some(offer) = state.selection.clone() else { ... }` clones the offer proxy when there is one,
    //           and runs the `else` block when the clipboard is empty.
    // Why:      An empty selection answers nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offer = state.selection;
    // if (offer === undefined) return undefined;
    // ```
    let Some(offer) = state.selection.clone() else {
        return Ok(None);
    };
    // What:     `.iter().find(|record| return record.offer.id() == offer.id())` finds the offer's record;
    //           `.map(|record| return record.mime_types.clone())` copies its types; `.unwrap_or_default()` gives
    //           an empty list when none was recorded.
    // Why:      The offer's own events carried the MIME types before the selection event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mimeTypes = state.offers.find((record) => record.offer === offer)?.mimeTypes ?? [];
    // ```
    let mime_types: Vec<String> = state
        .offers
        .iter()
        .find(|record| return record.offer.id() == offer.id())
        .map(|record| return record.mime_types.clone())
        .unwrap_or_default();
    // What:     `let Some(mime_type) = text_mime_type(&mime_types) else { ... }` chooses a text type,
    //           or runs the `else` block when none is offered.
    // Why:      A listener pasting text can ask only for a type the source offers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mimeType = text_mime_type(mimeTypes);
    // if (mimeType === undefined) return undefined;
    // ```
    let Some(mime_type) = text_mime_type(&mime_types) else {
        return Ok(None);
    };
    // What:     `pipe()` makes a `(PipeReader, PipeWriter)` pair, and `?` leaves this function with the error text.
    // Why:      The source writes the clipboard bytes into the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [reader, writer] = makePipe();
    // ```
    let (mut pipe_reader, pipe_writer): (PipeReader, PipeWriter) = pipe()
        .map_err(|error| return format!("cannot make the clipboard pipe: {error}"))?;
    // What:     `offer.receive(mime_type, pipe_writer.as_fd())` asks the source client to write its text into the
    //           pipe's write end; `.as_fd()` borrows that descriptor.
    // Why:      This is the clipboard transfer itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // offer.receive(mimeType, writer.fd);
    // ```
    offer.receive(mime_type, pipe_writer.as_fd());
    // What:     `drop(pipe_writer)` closes this side's copy of the write end.
    // Why:      The reader sees end of file only after the source closes its copy and this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.close();
    // ```
    drop(pipe_writer);
    // What:     `queue.roundtrip(&mut state)` sends the receive request and dispatches events until KWin answered.
    // Why:      A flush alone can race with the connection closing; the roundtrip makes the source receive the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await queue.roundtrip(state);
    // ```
    queue
        .roundtrip(&mut state)
        .map_err(|error| return format!("the clipboard receive request failed: {error}"))?;
    // What:     `Vec::new()` makes an empty byte list; `pipe_reader.read_to_end(&mut bytes)` reads until end of file.
    // Why:      The text may be longer than one pipe buffer, so all bytes must be read before decoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readAll(pipeReader);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    pipe_reader
        .read_to_end(&mut bytes)
        .map_err(|error| return format!("cannot read the clipboard text: {error}"))?;
    // What:     `String::from_utf8(bytes).map_err(...)?` decodes the UTF-8 text or leaves with the reason it was not UTF-8.
    // Why:      The answer is text; a clipboard holding invalid UTF-8 has no text answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    // ```
    let text = String::from_utf8(bytes)
        .map_err(|error| return format!("the clipboard text was not UTF-8: {error}"))?;
    // What:     `Ok(Some(text))` is the success variant holding the text; no trailing `;` returns it.
    // Why:      The caller receives the whole clipboard text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Ok(Some(text));
}

/// What:
///     Reading a hidden KWin session's clipboard.
/// Why:
///     A test asks the session record rather than joining its folders and display name itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HiddenKwin { clipboardText(): string | undefined; }
/// ```
impl HiddenKwin {
    /// What:
    ///     Answers the text on this hidden KWin session's clipboard,
    ///     or nothing when it is empty.
    ///     Stops the test with a clear message when it does not answer within [`STEP_LIMIT`].
    /// Why:
    ///     A test checks what a listener pasting on that display would receive
    ///     through the compositor's own data-control service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clipboardText(): string | undefined
    /// ```
    pub fn clipboard_text(&self) -> Option<String> {
        // What:     `self.display_socket()` is the session's Wayland socket; `&` lends it to `read_text`.
        // Why:      The reader connects to the same display as every program of the session.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readText(this.displaySocket());
        // ```
        return read_text(&self.display_socket());
    }
}
