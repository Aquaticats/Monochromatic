//! What:
//!  Tests for the Wayland display socket's accepting thread and its protocol refusal bytes.
//! Why:
//!  They prove the refusal is a real `wl_display.error` event and that a client hears it when
//!  no event loop receiver is left.

/// What:
///  Grouped `use` of the socket reading and writing,
///  the Unix stream,
///  the runtime path,
///  and time.
/// Why:
///  The test binds a real listening socket,
///  connects a client,
///  and reads the refusal bytes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net';
/// ```
use std::{
    io::{
        Read,
        Write,
    },
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::{
        Arc,
        atomic::AtomicBool,
    },
    time::Duration,
};

/// What:
///  `use smithay::reexports::calloop::channel::channel;`.
///  The calloop cross-thread channel constructor.
/// Why:
///  The accept thread needs a real sender to hand clients to.
use smithay::reexports::calloop::channel::channel;

/// What:
///  `use smithay::reexports::wayland_server::ListeningSocket;`.
///  The Wayland server library's listening socket.
/// Why:
///  The test binds the same socket type the session uses.
use smithay::reexports::wayland_server::ListeningSocket;

/// What:
///  Items of the accepting module under test.
///  `start_accepting_wayland_clients` starts the thread,
///  `HandedOffClient` is the channel item type,
///  and `WAYLAND_ERROR_IMPLEMENTATION` is the refusal code.
/// Why:
///  The tests use the production thread and its constants.
use super::super::refusing_wayland_clients::WAYLAND_ERROR_IMPLEMENTATION;
use super::{
    HandedOffClient,
    start_accepting_wayland_clients,
};

/// How long the test waits for the refusal bytes.
///
/// What:
///  `const REPLY_LIMIT: Duration = Duration::from_secs(5);`.
/// Why:
///  The accepting thread refuses at once when no receiver is left,
///  and this bound keeps a failure from hanging.
const REPLY_LIMIT: Duration = Duration::from_secs(5);

/// The Wayland wire format's alignment in bytes.
///
/// What:
///  `const WIRE_ALIGNMENT: usize = 4;`.
/// Why:
///  The test checks the event's size covers the aligned message string.
const WIRE_ALIGNMENT: usize = 4;

/// The header size of one Wayland message.
///
/// What:
///  `const MESSAGE_HEADER_BYTES: usize = 8;`.
/// Why:
///  The size field counts the header and the arguments.
const MESSAGE_HEADER_BYTES: usize = 8;

/// The fixed arguments of `wl_display.error` before its message string,
///  the object id and the code,
///  each four bytes.
///
/// What:
///  `const ERROR_FIXED_ARGUMENTS_BYTES: usize = 8;`.
/// Why:
///  The test reads the string length after those arguments.
const ERROR_FIXED_ARGUMENTS_BYTES: usize = 8;

/// A client whose event loop receiver is gone hears the refusal in the Wayland protocol.
///
/// What:
///  Starts the real accept thread with a dropped channel receiver,
///  connects one client,
///  and reads the bytes as a `wl_display.error` event with the implementation code.
/// Why:
///  The protocol error is what a client program parses when the compositor cannot take it.
#[test]
fn a_client_hears_the_refusal_when_no_event_loop_takes_it() {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .expect("XDG_RUNTIME_DIR holds the short socket directory");
    let listener = ListeningSocket::bind_auto("wayland", 1..33).expect("binding a Wayland socket");
    let socket_name = listener
        .socket_name()
        .expect("the bound socket has a name")
        .to_os_string();
    let socket_path = PathBuf::from(runtime).join(socket_name);
    let (sender, receiver) = channel::<HandedOffClient>();
    drop(receiver);
    start_accepting_wayland_clients(listener, sender, Arc::new(AtomicBool::new(false)))
        .expect("starting the accept thread");

    let mut client = UnixStream::connect(&socket_path).expect("connecting the test client");
    client
        .set_read_timeout(Some(REPLY_LIMIT))
        .expect("bounding the test client read");
    client
        .write_all(&[0u8; MESSAGE_HEADER_BYTES])
        .expect("sending a first request");
    let mut bytes: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 256];
    loop {
        let read = client.read(&mut chunk).expect("reading the refusal event");
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        if bytes.len() >= MESSAGE_HEADER_BYTES {
            let size = u32::from_ne_bytes(bytes[4..8].try_into().expect("header word"));
            let total = (size >> 16) as usize;
            if bytes.len() >= total {
                break;
            }
        }
    }
    assert!(
        bytes.len() >= MESSAGE_HEADER_BYTES,
        "no refusal event arrived"
    );
    let object = u32::from_ne_bytes(bytes[0..4].try_into().expect("object word"));
    let header = u32::from_ne_bytes(bytes[4..8].try_into().expect("header word"));
    assert_eq!(
        object, 1,
        "the error is sent on the new client's wl_display"
    );
    assert_eq!(header & 0xffff, 0, "wl_display.error opcode");
    let total = (header >> 16) as usize;
    assert_eq!(bytes.len(), total, "one complete error event arrived");
    let occurred_on = u32::from_ne_bytes(bytes[8..12].try_into().expect("object id argument"));
    let code = u32::from_ne_bytes(bytes[12..16].try_into().expect("code argument"));
    assert_eq!(occurred_on, 1, "the error names the display object one");
    assert_eq!(code, WAYLAND_ERROR_IMPLEMENTATION, "refusal code");
    let string_start = MESSAGE_HEADER_BYTES + ERROR_FIXED_ARGUMENTS_BYTES;
    let string_length = u32::from_ne_bytes(
        bytes[string_start..string_start + 4]
            .try_into()
            .expect("string length"),
    ) as usize;
    let aligned: usize = (string_length + WIRE_ALIGNMENT - 1) / WIRE_ALIGNMENT * WIRE_ALIGNMENT;
    assert_eq!(
        total,
        string_start + 4 + aligned,
        "the event size covers the aligned message string"
    );
    let text = String::from_utf8_lossy(&bytes[string_start + 4..string_start + 4 + string_length]);
    assert!(
        text.contains("shutting down"),
        "the refusal message says why: {text:?}"
    );
}
