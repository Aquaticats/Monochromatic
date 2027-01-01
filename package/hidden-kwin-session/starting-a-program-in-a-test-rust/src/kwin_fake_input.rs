//! Keys sent into a hidden KWin through the `org_kde_kwin_fake_input` Wayland protocol.
//!
//! KWin's fake input backend gives a way to a test without a screen or a user's permission
//! (`FakeInputBackendPrivate::org_kde_kwin_fake_input_authenticate` in
//! `src/backends/fakeinput/fakeinputbackend.cpp` of KWin 6.8.4).
//! The protocol's requests and interface description are in `fake_input_wayland_protocol.rs`,
//! its proxy object in `fake_input_wayland_proxy.rs`,
//! and this file sends keysyms through them.

/// A Wayland connection to a compositor.
/// What:
///     `Connection` wraps a Unix socket to the compositor.
/// Why:
///     Keys go over such a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use wayland_client::Connection;
/// What an event handler provides.
/// What:
///     `Dispatch` is the trait that names what happens to events of one interface.
/// Why:
///     The registry and fake input objects need handlers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: an event listener interface.
/// ```
use wayland_client::Dispatch;
/// What a Wayland proxy is.
/// What:
///     `Proxy` is the trait every generated object implements.
/// Why:
///     The fake input object is described by hand because its XML is not in the catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a typed remote object interface.
/// ```
use wayland_client::Proxy;
/// A queue of events and the objects on it.
/// What:
///     `QueueHandle` names the queue a new object's events go to.
/// Why:
///     Binding the fake input global creates an object on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::QueueHandle;
/// An ignore handler for an interface with no events of interest.
/// What:
///     `delegate_noop!` writes an event handler that does nothing.
/// Why:
///     The fake input interface has no events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an event without a listener is ignored.
/// ```
use wayland_client::delegate_noop;
/// What the registry says it holds.
/// What:
///     `GlobalListContents` is the list of the compositor's services that `wayland-client` keeps.
/// Why:
///     The registry's handler names this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use wayland_client::globals::GlobalListContents;
/// Connect and list the compositor's services in one step.
/// What:
///     `registry_queue_init` answers the list and a queue of events.
/// Why:
///     The fake input service is found in it.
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

/// The fake input protocol's event type.
pub use crate::fake_input_wayland_protocol::Event;
/// The interface description of the fake input protocol.
pub use crate::fake_input_wayland_protocol::ORG_KDE_KWIN_FAKE_INPUT_INTERFACE;
/// The requests of the fake input protocol.
pub use crate::fake_input_wayland_protocol::Request;
/// The fake input protocol's proxy object.
pub use crate::fake_input_wayland_proxy::FakeInput;

/// A mouse button sent through the fake input protocol.
/// What:
///     `PointerButton` names the two buttons the hidden-KWin tests press;
///     its siblings are the middle,
/// side and extra buttons of a mouse,
/// which no test needs.
/// Why:
///     A test says `PointerButton::Right` rather than a Linux input event code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PointerButton = 'left' | 'right';
/// ```
#[derive(Clone, Copy, Debug)]
pub enum PointerButton {
    /// The left mouse button (`BTN_LEFT`).
    Left,
    /// The right mouse button (`BTN_RIGHT`).
    Right,
}

/// What:
///     `impl PointerButton` turns a button name into the Linux input event code the protocol carries.
/// Why:
///     The wire and the fake input service know mouse buttons by their Linux codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linuxCode(button: PointerButton): number;
/// ```
impl PointerButton {
    /// The Linux input event code the protocol carries for this button.
    fn linux_code(self) -> u32 {
        return match self {
            // Linux's `BTN_LEFT` from `linux/input-event-codes.h`.
            PointerButton::Left => 0x110,
            // Linux's `BTN_RIGHT` from `linux/input-event-codes.h`.
            PointerButton::Right => 0x111,
        };
    }
}

/// What:
///     `Asking` holds no state because the fake input interface has no events.
/// Why:
///     `registry_queue_init` needs a handler type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Asking = {};
/// ```
struct Asking;

/// The registry's events while binding.
/// What:
///     `impl Dispatch<WlRegistry, GlobalListContents> for Asking` ignores new globals.
/// Why:
///     The list is read once at the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.addEventListener('global', () => {});
/// ```
impl Dispatch<WlRegistry, GlobalListContents> for Asking {
    /// Ignore a registry event.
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

// What:     The fake input interface has no events.
// Why:      An event handler is still required by `Dispatch`.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing to write
// ```
delegate_noop!(Asking: ignore FakeInput);

/// What:
///     Sends `requests` through an authenticated fake input object on the compositor at `socket`,
///     flushing each and pausing so the compositor and the focused program handle it before the next.
/// Why:
///     Keys,
///     chords,
///     pointer moves and button presses all travel the same fake input connection;
///     one sender keeps the authentication and pacing in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendRequests(socket: string, requests: Request[]): void;
/// ```
fn send_requests(
    socket: &std::path::Path,
    requests: Vec<Request<'static>>,
) {
    // What:     `UnixStream::connect` connects to the compositor's socket; `.expect(text)` stops the test with the
    //           text on failure.
    // Why:      Fake input travels over an ordinary Wayland client connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = createConnection(socket); // throws on failure
    // ```
    let stream =
        std::os::unix::net::UnixStream::connect(socket).expect("connect to the session display");
    let connection = Connection::from_socket(stream).expect("make a Wayland connection");
    let (globals, mut queue) =
        registry_queue_init::<Asking>(&connection).expect("list the compositor's services");
    let handle = queue.handle();
    // What:     `globals.bind::<FakeInput, _, _>` asks for version 6 of the fake input service, falling back when
    //           the compositor offers less.
    // Why:      `keyboard_keysym` arrived in version 6; KWin 6.8.4 offers it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fake = globals.bind('org_kde_kwin_fake_input', 1, 6);
    // ```
    let fake = globals
        .bind::<FakeInput, _, _>(&handle, 1..=6, ())
        .expect("find org_kde_kwin_fake_input");
    fake.send_request(Request::Authenticate {
        application: "monochromatic-hidden-kwin-test".to_owned(),
        reason: "type into an input method in a test".to_owned(),
    })
    .expect("ask KWin for fake input");
    // Flush the far end's connection and give KWin time to mark the device authenticated.
    queue
        .roundtrip(&mut Asking)
        .expect("wait for KWin to accept fake input");
    for request in requests {
        let _ = fake.send_request(request);
        let _ = connection.flush();
        // A short pause lets KWin, fcitx and the focused program process one request before the next.
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
    let _ = fake.send_request(Request::Destroy);
    let _ = connection.flush();
}

/// What:
///     Sends `keysyms` into the compositor listening at `socket`,
///     each as a press then a release,
///     with a short pause so the input method can answer each one.
/// Why:
///     A test types text through the compositor's input method without a screen or a real keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendKeysyms(socket: string, keysyms: number[]): void;
/// ```
pub fn send_keysyms(
    socket: &std::path::Path,
    keysyms: &[u32],
) {
    let mut requests: Vec<Request<'static>> = Vec::new();
    for keysym in keysyms {
        requests.push(Request::KeyboardKeysym {
            keysym: *keysym,
            state: 1,
        });
        requests.push(Request::KeyboardKeysym {
            keysym: *keysym,
            state: 0,
        });
    }
    send_requests(socket, requests);
}

/// What:
///     Presses the modifier keysyms in `held` down in order,
///     taps `keysym` once,
///     and releases the modifiers in reverse order.
/// Why:
///     A shortcut such as Shift+F10 needs the modifier held while the key is pressed and released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendKeysymChord(socket: string, held: number[], keysym: number): void;
/// ```
pub fn send_keysym_chord(
    socket: &std::path::Path,
    held: &[u32],
    keysym: u32,
) {
    let mut requests: Vec<Request<'static>> = Vec::new();
    for modifier in held {
        requests.push(Request::KeyboardKeysym {
            keysym: *modifier,
            state: 1,
        });
    }
    requests.push(Request::KeyboardKeysym {
        keysym,
        state: 1,
    });
    requests.push(Request::KeyboardKeysym {
        keysym,
        state: 0,
    });
    for modifier in held.iter().rev() {
        requests.push(Request::KeyboardKeysym {
            keysym: *modifier,
            state: 0,
        });
    }
    send_requests(socket, requests);
}

/// What:
///     Moves the pointer to `(x, y)` in the compositor's logical pixels and clicks `button` there.
/// Why:
///     A test opens the track menu with a right click and closes it with a left click outside,
///     which no keyboard can do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendClick(socket: string, x: number, y: number, button: PointerButton): void;
/// ```
pub fn send_click(
    socket: &std::path::Path,
    x: f64,
    y: f64,
    button: PointerButton,
) {
    let code = button.linux_code();
    let requests: Vec<Request<'static>> = vec![
        Request::PointerMotionAbsolute {
            x,
            y,
        },
        Request::Button {
            button: code,
            state: 1,
        },
        Request::Button {
            button: code,
            state: 0,
        },
    ];
    send_requests(socket, requests);
}
