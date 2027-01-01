//! What:
//! The hidden KWin session's clipboard is read through `ext_data_control_manager_v1`
//! as another client of the same display.
//! Why:
//! Text another client put on the clipboard must come back whole,
//! letters beyond ASCII and more than one pipe buffer included,
//! and an empty clipboard must answer nothing.
//! Run through `pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin`
//! on a machine with `kwin_wayland`.

/// Gives this test binary an empty home before main.
/// What:
///     `monochromatic_empty_home` is a crate whose `main` clears the test's folders.
/// Why:
///     The test starts KWin with a session home of its own and reads nothing of the user's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no module needed to set up a test process.
/// ```
use monochromatic_empty_home as _;
/// The hidden KWin session.
/// What:
///     `HiddenKwin` starts a compositor with a display,
/// folders and a session bus of its own,
///     and `STEP_LIMIT` is how long one step of a session may take.
/// Why:
///     The test puts text on its clipboard from a second client and reads it back through the session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin, STEP_LIMIT } from './kwin-for-a-test.ts';
/// ```
use monochromatic_hidden_kwin_session_starting_a_program_in_a_test::kwin_for_a_test::{
    HiddenKwin,
    STEP_LIMIT,
};
/// A flag that one thread sets and another reads.
/// What:
///     `AtomicBool` is a boolean shared between threads without a lock.
/// Why:
///     The test's writer thread stops when the main thread has read its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a `SharedArrayBuffer` holding one boolean.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Shared ownership of one value.
/// What:
///     `Arc` counts the owners of a value on the heap and frees it when the last one drops.
/// Why:
///     The writer thread and the test share the stop flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a closure can capture a variable directly.
/// ```
use std::sync::Arc;
/// A handle of a spawned thread.
/// What:
///     `JoinHandle` waits for the thread and answers its result.
/// Why:
///     The test makes sure the writer ended before it clears the selection of the next case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a `Promise` returned by a worker start.
/// ```
use std::thread::JoinHandle;
/// A file that owns one of its descriptors.
/// What:
///     `File` wraps an open file descriptor;
///     its sibling `&File` only borrows one.
/// Why:
///     The Wayland compositor passes the pipe's write end as a descriptor,
///     and `File` closes it when the write finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// Writing bytes into a file or pipe.
/// What:
///     `Write` is the trait whose `write_all` sends every byte of a slice.
/// Why:
///     A clipboard transfer writes the whole text into the pipe before closing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;
/// A connection to a local socket.
/// What:
///     `UnixStream` is one end of a Unix domain socket connection.
/// Why:
///     A Wayland compositor listens on a Unix socket.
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
///     The test passes the session's display socket path to the writer thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `string`.
/// ```
use std::path::Path;
/// A span of time.
/// What:
///     `Duration` holds a time with its unit in the type.
/// Why:
///     The writer waits between checks of its stop flag and the test waits for a clipboard change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// A connection to a Wayland compositor.
/// What:
///     `Connection` wraps a Wayland socket and its protocol backend.
/// Why:
///     The writer client puts text on the session's clipboard.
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
///     Every Wayland object the writer binds needs a handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: implementing an event listener interface.
/// ```
use wayland_client::Dispatch;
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
///     The seat,
/// manager and offer send events the writer does not need.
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
///     `ext_data_control_device_v1.data_offer` creates an offer object the writer must dispatch,
///     even though it ignores its events.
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
///     The writer finds the data-control manager and the seat in the list.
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
///     The writer's handler is declared for this type.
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
///     `ext_data_control_manager_v1.get_data_device` needs a seat to make a data device for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::protocol::wl_seat::WlSeat;
/// The ext data-control device.
/// What:
///     `ExtDataControlDeviceV1` is the seat's clipboard manager connection,
///     and `Event` is its events.
/// Why:
///     The writer sets the clipboard selection through it.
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
///     `ExtDataControlManagerV1` creates data devices and data sources.
/// Why:
///     The writer creates a source and a device from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_manager_v1::ExtDataControlManagerV1;
/// An offer of clipboard data.
/// What:
///     `ExtDataControlOfferV1` is what the reader receives;
///     the writer only has to declare a handler for its events.
/// Why:
///     The device's `data_offer` event creates one for the writer's device too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_offer_v1::ExtDataControlOfferV1;
/// The ext data-control source.
/// What:
///     `ExtDataControlSourceV1` is a source a client offers clipboard data from,
///     and `Event` is its `send` and `cancelled` events.
/// Why:
///     The writer offers its text through a source and answers the reader's `send` request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_protocols::ext::data_control::v1::client::ext_data_control_source_v1::{
    Event as SourceEvent,
    ExtDataControlSourceV1,
};

/// The MIME type both writer and reader use for plain UTF-8 text.
const TEXT_UTF8_MIME_TYPE: &str = "text/plain;charset=utf-8";

/// The default capacity of a Linux pipe,
/// in bytes:
/// sixteen pages of four kilobytes.
/// A clipboard transfer longer than this fills the pipe and needs the reader to drain it while the source writes.
const ONE_PIPE_BUFFER_BYTES: usize = 16 * 4 * 1024;

/// A text longer than one pipe buffer,
/// which also holds letters beyond ASCII.
const MORE_THAN_ONE_PIPE_BUFFER_BYTES: usize = ONE_PIPE_BUFFER_BYTES * 2;

/// Letters beyond ASCII,
/// including a combining accent and an emoji,
/// to prove the bytes are transferred and decoded without loss.
const NON_ASCII_TEXT: &str = "Quiet Tones: 猫, é, Ω, 🎵";

/// One line repeated to make the long text;
/// it holds ASCII and letters beyond it.
const LONG_TEXT_LINE: &str = "Quiet Tones: 猫, é, Ω, 🎵\n";

/// How long the test waits between two reads of the clipboard.
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// How long the writer waits between two roundtrips that check its stop flag.
const WRITER_POLL_INTERVAL: Duration = Duration::from_millis(5);

/// What:
///     Makes a string of text of at least `minimum_bytes` bytes by repeating [`LONG_TEXT_LINE`].
/// Why:
///     The transfer must be longer than one pipe buffer to show the reader drains it while the source writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longTextAtLeast(minimumBytes: number): string {
///   let text = '';
///   while (Buffer.byteLength(text) < minimumBytes) text += LONG_TEXT_LINE;
///   return text;
/// }
/// ```
fn long_text_at_least(minimum_bytes: usize) -> String {
    // What:     `String::new()` makes an empty, growable UTF-8 string; `push_str` appends a borrowed slice.
    // Why:      The loop grows the text until it passes the pipe buffer's size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = '';
    // ```
    let mut text = String::new();
    while text.len() < minimum_bytes {
        text.push_str(LONG_TEXT_LINE);
    }
    return text;
}

/// What:
///     What the writer client holds while it serves its text to a reader.
/// Why:
///     The source's `send` event arrives in a handler,
///     which needs the bytes to write into the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriterState = { text: Uint8Array };
/// ```
struct WriterState {
    /// The bytes to write when a reader asks for the clipboard text.
    text: Vec<u8>,
}

/// What:
///     The registry's events while the writer lists the compositor's services.
/// Why:
///     `registry_queue_init` requires this handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.addEventListener('global', () => {});
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for WriterState {
    /// Does nothing with a registry event.
    fn event(
        _state: &mut Self,
        _registry: &WlRegistry,
        _event: <WlRegistry as wayland_client::Proxy>::Event,
        _data: &GlobalListContents,
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
    }
}

// What:     The seat sends events the writer does not need.
// Why:      A handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(WriterState: ignore WlSeat);
// What:     The manager sends no events.
// Why:      A handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(WriterState: ignore ExtDataControlManagerV1);
// What:     The offer's events describe MIME types; the writer offers its own and ignores incoming ones.
// Why:      The device creates an offer object on `data_offer` and a handler must exist for it.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(WriterState: ignore ExtDataControlOfferV1);

/// What:
///     The device's events while the writer sets the selection.
/// Why:
///     The device is the object that sends `set_selection`,
///     and its `data_offer` event creates an offer object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// device.addEventListener('data_offer', () => {});
/// ```
impl Dispatch<ExtDataControlDeviceV1, ()> for WriterState {
    /// Ignores the device's events;
    /// the child object created by `data_offer` is still registered.
    fn event(
        _state: &mut Self,
        _device: &ExtDataControlDeviceV1,
        _event: DeviceEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
    }

    // What:     The device's `data_offer` event creates an `ExtDataControlOfferV1` whose events `WriterState` ignores.
    // Why:      Without this, `wayland-client` has no handler type for the new offer object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No 1:1 equivalent.
    // ```
    event_created_child!(WriterState, ExtDataControlDeviceV1, [
        EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, ()),
    ]);
}

/// What:
///     The source's events while the writer serves clipboard requests.
/// Why:
///     The compositor sends `send` when a reader asks for the text;
///     the writer answers by writing the bytes into the passed pipe and closing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// source.addEventListener('send', (event) => {
///   writeFileSync(event.fd, state.text);
/// });
/// ```
impl Dispatch<ExtDataControlSourceV1, ()> for WriterState {
    /// Writes the whole text into the pipe of a `send` event.
    fn event(
        state: &mut Self,
        _source: &ExtDataControlSourceV1,
        event: SourceEvent,
        _data: &(),
        _connection: &Connection,
        _handle: &QueueHandle<Self>,
    ) {
        // What:     `if let Pattern = value` runs the block when the event is `Send` and takes its fields.
        // Why:      Only `send` carries the pipe to write the text into.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (event.kind === 'send') { ... }
        // ```
        if let SourceEvent::Send {
            mime_type: _,
            fd,
        } = event
        {
            // What:     `File::from(fd)` takes ownership of the descriptor the compositor passed.
            // Why:      Dropping the file at the end of this block closes the pipe, which tells the reader the text ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pipe = fromFd(event.fd);
            // ```
            let mut pipe = File::from(fd);
            // What:     `.write_all(&state.text)` writes every byte, waiting when the pipe is full.
            //           `.expect(text)` stops the writer thread with that text on failure.
            // Why:      The reader must receive the whole text, also when it is longer than the pipe's buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(pipe, state.text); // throws on failure
            // ```
            pipe.write_all(&state.text)
                .expect("write the clipboard text into the reader's pipe");
        }
    }
}

/// What:
///     Starts a thread that connects to the session's display,
///     offers `text` as the clipboard's only text type,
///     serves every `send` request,
///     and clears the selection when `stop` becomes true.
///     The thread's join handle waits for that ending.
/// Why:
///     Clipboard text comes from another client of the same compositor;
///     a thread of its own gives the reader a second Wayland connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWriter(socket: string, text: string, stop: SharedArrayBuffer): Promise<void>;
/// ```
fn start_writer(
    socket: &Path,
    text: String,
    stop: Arc<AtomicBool>,
) -> JoinHandle<()> {
    // What:     `.to_path_buf()` copies the borrowed path into an owned `PathBuf` the new thread keeps.
    // Why:      The thread must outlive the call that started it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const socketPath = socket; // strings are copied by value
    // ```
    let socket_path = socket.to_path_buf();
    // What:     `std::thread::spawn(move || ...)` starts a thread and moves the captured values into it.
    // Why:      Wayland connections are blocking, so the writer needs its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Promise((resolve, reject) => { /* worker thread body */ });
    // ```
    return std::thread::spawn(move || {
        // What:     `UnixStream::connect` opens the connection; `.expect(text)` stops the thread with that text on failure.
        // Why:      The writer is a Wayland client on the session's own socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = createConnection(socketPath); // throws on failure
        // ```
        let stream = UnixStream::connect(&socket_path).expect("connect to the session display");
        // What:     `Connection::from_socket(stream)` wraps the connected socket as a Wayland connection.
        // Why:      Wayland requests and events travel over it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const connection = makeWaylandConnection(stream);
        // ```
        let connection = Connection::from_socket(stream).expect("make a Wayland connection");
        // What:     `registry_queue_init::<WriterState>` waits for the service list and makes a queue.
        // Why:      The data-control manager and the seat are bound from that list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { globals, queue } = await listServices(connection);
        // ```
        let (globals, mut queue) = registry_queue_init::<WriterState>(&connection)
            .expect("list the compositor's services");
        let handle = queue.handle();
        // What:     `globals.bind::<ExtDataControlManagerV1, _, _>(&handle, 1..=1, ())` asks for version 1 of
        //           the ext data-control manager.
        // Why:      KWin's ext data-control protocol version is 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const manager = globals.bind('ext_data_control_manager_v1', 1);
        // ```
        let manager = globals
            .bind::<ExtDataControlManagerV1, _, _>(&handle, 1..=1, ())
            .expect("find ext_data_control_manager_v1");
        // What:     `globals.bind::<WlSeat, _, _>(&handle, 1..=10, ())` binds the compositor's seat.
        // Why:      The data device is made for that seat.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seat = globals.bind('wl_seat', 1, 10);
        // ```
        let seat = globals
            .bind::<WlSeat, _, _>(&handle, 1..=10, ())
            .expect("find wl_seat");
        // What:     `manager.create_data_source(&handle, ())` makes the object that offers the clipboard text.
        // Why:      `set_selection` takes such a source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = manager.createDataSource();
        // ```
        let source = manager.create_data_source(&handle, ());
        // What:     `.offer(TEXT_UTF8_MIME_TYPE.to_owned())` adds one MIME type to the source;
        //           `.to_owned()` copies the borrowed text into an owned `String` the request needs.
        // Why:      The reader asks for the UTF-8 text type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source.offer('text/plain;charset=utf-8');
        // ```
        source.offer(TEXT_UTF8_MIME_TYPE.to_owned());
        // What:     `manager.get_data_device(&seat, &handle, ())` makes the device that sets the selection.
        // Why:      The selection is set on a seat's device.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const device = manager.getDataDevice(seat);
        // ```
        let device = manager.get_data_device(&seat, &handle, ());
        // What:     `.set_selection(Some(&source))` names the source as the seat's clipboard selection.
        //           `Some(...)` is the present variant of `Option`; `&source` lends it to the request.
        // Why:      Another client reading the clipboard then receives this source's offer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // device.setSelection(source);
        // ```
        device.set_selection(Some(&source));
        // What:     `.flush()` sends the queued requests to the compositor.
        // Why:      The selection is only there once the compositor received them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // connection.flush();
        // ```
        connection.flush().expect("flush the selection request");
        // What:     `WriterState { text: text.into_bytes() }` builds the handler's state;
        //           `.into_bytes()` takes the owned `String` apart into its UTF-8 bytes.
        // Why:      The `send` handler writes bytes into a pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = { text: Buffer.from(text, 'utf8') };
        // ```
        let mut state = WriterState {
            text: text.into_bytes(),
        };
        // What:     `queue.roundtrip(&mut state)` sends what is queued and dispatches events until the compositor answered.
        // Why:      KWin has then registered the selection before the test reads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await queue.roundtrip(state);
        // ```
        queue.roundtrip(&mut state).expect("roundtrip after setting the selection");
        // What:     `.load(Ordering::Relaxed)` reads the shared stop flag without a memory ordering stronger than needed.
        // Why:      The loop ends when the main thread has read the clipboard text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!Atomics.load(stop, 0)) { ... }
        // ```
        while !stop.load(Ordering::Relaxed) {
            // `roundtrip` dispatches pending `send` events; the pause keeps the loop from spinning.
            queue
                .roundtrip(&mut state)
                .expect("serve the clipboard's send requests");
            std::thread::sleep(WRITER_POLL_INTERVAL);
        }
        // What:     `.set_selection(None)` clears the seat's clipboard selection; `None` is the absent variant of `Option`.
        // Why:      The next case and the empty-clipboard check see an empty clipboard again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // device.setSelection(undefined);
        // ```
        device.set_selection(None);
        connection.flush().expect("flush clearing the selection");
        // `roundtrip` waits until KWin has processed the clearing request.
        queue
            .roundtrip(&mut state)
            .expect("roundtrip after clearing the selection");
        // Destroy the objects the thread created so the compositor frees them.
        source.destroy();
        device.destroy();
        manager.destroy();
        seat.destroy();
        connection.flush().expect("flush the destroyed objects");
    });
}

/// What:
///     Waits until the session's clipboard answers `expected` and answers the text read.
///     `expected` is `None` for an empty clipboard.
///     Fails with the last text read when it does not happen within [`STEP_LIMIT`].
/// Why:
///     A clipboard write and a reader's answer are two clients of the compositor;
///     the test waits for the writer's selection to arrive instead of sleeping a fixed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForClipboard(kwin: HiddenKwin, expected: string | undefined, what: string): string | undefined;
/// ```
fn wait_for_clipboard(
    kwin: &HiddenKwin,
    expected: Option<&str>,
    what: &str,
) -> Option<String> {
    // What:     `Instant::now()` takes a moment on a clock that only moves forward.
    // Why:      The wait has a deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began = Instant::now();
    loop {
        // What:     `kwin.clipboard_text()` reads the clipboard through the helper function this test covers.
        // Why:      Every round sees what another client of the compositor would read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = await readClipboard(kwin);
        // ```
        let read = kwin.clipboard_text();
        // What:     `read.as_deref()` turns `Option<String>` into `Option<&str>` for comparison;
        //           `== expected` is true when both are empty or both hold the same text.
        // Why:      The loop ends only when the read matches what the case expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (read === expected) return read;
        // ```
        if read.as_deref() == expected {
            return read;
        }
        // `assert!(condition, message)` stops the test with the message when the deadline passed.
        assert!(
            began.elapsed() < STEP_LIMIT,
            "{what}: the clipboard did not hold {expected:?} within {STEP_LIMIT:?}; the last read was {read:?}; KWin wrote:\n{}",
            kwin.log()
        );
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// What:
///     Reads the session's empty clipboard,
///     then two pieces of text another client put on it:
///     letters beyond ASCII,
///     and text longer than one pipe buffer.
///     After each writer clears its selection the clipboard answers nothing again.
/// Why:
///     A test's clipboard reader must return the whole text a listener would paste,
///     and must tell an empty clipboard from text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('the hidden KWin clipboard is read through ext data control', () => { ... });
/// ```
#[test]
#[ignore = "needs kwin_wayland; run via the test.kwin Pants target"]
fn the_hidden_kwin_s_clipboard_is_read_through_ext_data_control() {
    // `HiddenKwin::start` gives the compositor its own folders and display.
    let kwin = HiddenKwin::start(env!("CARGO_TARGET_TMPDIR"), "clipboard", "");
    // What:     `assert_eq!(a, b, message)` fails when the two differ, with the message.
    // Why:      A session with nothing copied must answer nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(kwin.clipboardText(), undefined);
    // ```
    assert_eq!(
        kwin.clipboard_text(),
        None,
        "a fresh hidden KWin session's clipboard is empty"
    );
    let socket = kwin.display_socket();
    // What:     An array of pairs `(what, text)` is walked by `for ... in [...]`;
    //           `long_text_at_least(...)` makes the text longer than the pipe buffer.
    // Why:      The same assertion covers both required texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [what, text] of [['letters beyond ASCII', NON_ASCII_TEXT], ['longer than one pipe buffer', longTextAtLeast(...)]]) { ... }
    // ```
    for (what, text) in [
        ("letters beyond ASCII", NON_ASCII_TEXT.to_owned()),
        (
            "longer than one pipe buffer",
            long_text_at_least(MORE_THAN_ONE_PIPE_BUFFER_BYTES),
        ),
    ] {
        // `Arc::new(AtomicBool::new(false))` makes a shared flag that starts false.
        let stop = Arc::new(AtomicBool::new(false));
        // `start_writer` starts a second Wayland client that offers `text` and serves send requests.
        let writer = start_writer(&socket, text.clone(), Arc::clone(&stop));
        // `Some(text.as_str())` expects the clipboard to hold this text.
        let read = wait_for_clipboard(&kwin, Some(text.as_str()), what);
        // What:     `.as_deref()` borrows the read text; `.as_str()` borrows the expected text.
        // Why:      The assertion compares the whole text, not only its length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.equal(read, text);
        // ```
        assert_eq!(
            read.as_deref(),
            Some(text.as_str()),
            "{what}: the text on the clipboard was not whole"
        );
        // What:     `.store(true, Ordering::Relaxed)` sets the shared flag the writer's loop reads.
        // Why:      The writer clears the selection and ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(stop, 0, 1);
        // ```
        stop.store(true, Ordering::Relaxed);
        // `.join()` waits for the writer thread; `.expect(text)` stops the test if it panicked.
        writer.join().expect("the clipboard writer ended cleanly");
        // `None` expects the cleared clipboard to answer nothing.
        wait_for_clipboard(
            &kwin,
            None,
            "the clipboard cleared after the writer ended",
        );
    }
}
