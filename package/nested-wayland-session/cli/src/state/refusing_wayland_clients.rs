//! What:
//!  The Wayland protocol error a refused client hears,
//!  the reserve kept in place of a refused client's descriptor,
//!  and the wire bytes of `wl_display.error`.
//! Why:
//!  A client the compositor cannot take must hear why in Wayland's own words,
//!  and its descriptor number stays taken so the door can go on answering.

/// What:
///  Grouped `use` of the file descriptor accessor,
///  writing,
///  the socket and file types,
///  and the bound on one write.
/// Why:
///  This module writes the refusal event itself,
///  drains the client's first request,
///  and turns a refused client's descriptor into a reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net'; import { writeSync, openSync } from 'node:fs';
/// ```
use std::{
    fs::File,
    io::Write,
    os::unix::{
        io::{
            AsRawFd,
            FromRawFd,
            IntoRawFd,
            RawFd,
        },
        net::UnixStream,
    },
};

/// What:
///  `use tracing::warn;`.
///  Structured log macro.
/// Why:
///  A failed reserve or refusal write is logged without ending the session.
use tracing::warn;

/// What:
///  `CLIENT_IO_BOUND` bounds one write to a client.
/// Why:
///  A refused client that stops reading must not hold the accepting thread.
use crate::control::CLIENT_IO_BOUND;

/// The Wayland protocol error code a server sends when it refuses a request or connection:
/// 0 is invalid object,
/// 1 is invalid method,
/// 2 is no memory,
/// and 3 is an implementation failure.
///
/// What:
///  `const WAYLAND_ERROR_IMPLEMENTATION: u32 = 3;`.
/// Why:
///  A refused connection or an ending session is told in the protocol's own words with this code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAYLAND_ERROR_IMPLEMENTATION = 3;
/// ```
pub(super) const WAYLAND_ERROR_IMPLEMENTATION: u32 = 3;

/// The Wayland wire format's alignment in bytes.
///
/// What:
///  `const WAYLAND_WIRE_ALIGNMENT: usize = 4;`.
/// Why:
///  Every wire argument is padded to this boundary.
const WAYLAND_WIRE_ALIGNMENT: usize = 4;

/// The byte length of a Wayland message header
///  (object id and size-and-opcode word).
///
/// What:
///  `const WAYLAND_MESSAGE_HEADER_BYTES: usize = 8;`.
/// Why:
///  The event size field counts the header and its arguments.
const WAYLAND_MESSAGE_HEADER_BYTES: usize = 8;

/// The object id every new Wayland client knows as its display.
///
/// What:
///  `const WL_DISPLAY_OBJECT_ID: u32 = 1;`.
/// Why:
///  The refusal event is sent on that object before the client bound anything.
const WL_DISPLAY_OBJECT_ID: u32 = 1;

/// The opcode of `wl_display.error` in the `wl_display` interface.
///
/// What:
///  `const WL_DISPLAY_ERROR_OPCODE: u32 = 0;`.
/// Why:
///  The event header names it in its low sixteen bits.
const WL_DISPLAY_ERROR_OPCODE: u32 = 0;

/// How many bytes of a client's first request the thread reads before writing a refusal.
///
/// What:
///  `const DRAIN_BYTES: usize = 65536;`.
/// Why:
///  A refusal written to a client whose request still lies unread can be lost,
///  so the thread takes the request first,
///  and this cap keeps a flooding client from holding the accepting thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRAIN_BYTES = 65536;
/// ```
const DRAIN_BYTES: usize = 65536;

/// The buffer size of one nonblocking read while draining a request.
///
/// What:
///  `const DRAIN_CHUNK_BYTES: usize = 4096;`.
/// Why:
///  One stack buffer holds a typical first request in a single read.
const DRAIN_CHUNK_BYTES: usize = 4096;

/// Turns a refused client's descriptor into the next reserve without freeing its number.
///
/// What:
///  `fn reserve_from_refused_client(stream, source_fd) -> Option<File>`.
///  Duplicates the always-open source descriptor over the client's descriptor with `dup2`,
///  so the client socket closes and its number stays occupied as the reserve.
/// Why:
///  Another thread cannot take the number between closing the client and opening a reserve,
///  because the number is never free.
pub(super) fn reserve_from_refused_client(
    stream: UnixStream,
    source_fd: RawFd,
) -> Option<File> {
    let client_fd: RawFd = stream.as_raw_fd();
    // SAFETY: both descriptors are open in this process and `dup2` replaces only `client_fd`.
    let replaced = unsafe { libc::dup2(source_fd, client_fd) };
    if replaced < 0 {
        let error = std::io::Error::last_os_error();
        warn!("keeping a reserve descriptor after a Wayland refusal failed: {error}");
        drop(stream);
        return File::open("/dev/null").ok();
    }
    let kept_fd: RawFd = stream.into_raw_fd();
    // SAFETY: `kept_fd` is the number `dup2` just filled with the source descriptor.
    return Some(unsafe { File::from_raw_fd(kept_fd) });
}

/// Reads the client's first request and writes a Wayland protocol error on its display.
///
/// What:
///  `fn refuse_wayland_client(stream, message)`.
///  Drains the first unread request with nonblocking reads,
///  writes `wl_display.error` with code 3 and `message`,
///  and logs a write failure.
/// Why:
///  A refusal written to a client whose request still lies unread can be lost,
///  and the Wayland protocol has this error event for a refusal.
pub(super) fn refuse_wayland_client(
    stream: &UnixStream,
    message: &str,
) {
    drain_first_request(stream.as_raw_fd());
    if let Err(error) = stream.set_write_timeout(Some(CLIENT_IO_BOUND)) {
        warn!("bounding the Wayland refusal write failed: {error}");
    }
    let mut writer: &UnixStream = stream;
    if let Err(error) = writer.write_all(&display_error_bytes(message)) {
        warn!("telling a refused Wayland client failed: {error}");
    }
}

/// Takes the first request bytes already in the socket without blocking.
///
/// What:
///  `fn drain_first_request(descriptor)`.
///  Calls `recv` with `MSG_DONTWAIT` until the socket has no more bytes or `DRAIN_BYTES` were taken.
/// Why:
///  The accepting thread takes the client's request before writing a refusal,
///  without changing the socket's blocking mode.
fn drain_first_request(descriptor: RawFd) {
    let mut buffer = [0u8; DRAIN_CHUNK_BYTES];
    let mut total: usize = 0;
    while total < DRAIN_BYTES {
        let wanted: usize = buffer.len().min(DRAIN_BYTES - total);
        // SAFETY: `recv` writes at most `wanted` bytes into the local buffer.
        let got = unsafe {
            libc::recv(
                descriptor,
                buffer.as_mut_ptr().cast(),
                wanted,
                libc::MSG_DONTWAIT,
            )
        };
        let taken: usize = match usize::try_from(got) {
            Ok(count) if count > 0 => count,
            _ => return,
        };
        total += taken;
    }
}

/// Builds the wire bytes of one `wl_display.error` event on object 1.
///
/// What:
///  `fn display_error_bytes(message) -> Vec<u8>`.
///  Object 1 is always `wl_display` on a new connection;
///  the event names the display as the object where the error occurred,
///  carries code 3 and the message as a NUL-terminated string padded to four bytes.
/// Why:
///  A refused client hears the refusal in the Wayland protocol's own error event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayErrorBytes(message: string): Uint8Array { ... }
/// ```
fn display_error_bytes(message: &str) -> Vec<u8> {
    let mut text: Vec<u8> = message.as_bytes().to_vec();
    text.push(0);
    while text.len() % WAYLAND_WIRE_ALIGNMENT != 0 {
        text.push(0);
    }
    let mut payload: Vec<u8> = Vec::new();
    payload.extend_from_slice(&WL_DISPLAY_OBJECT_ID.to_ne_bytes());
    payload.extend_from_slice(&WAYLAND_ERROR_IMPLEMENTATION.to_ne_bytes());
    payload.extend_from_slice(&((message.len() + 1) as u32).to_ne_bytes());
    payload.extend_from_slice(&text);
    let size: usize = WAYLAND_MESSAGE_HEADER_BYTES + payload.len();
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&WL_DISPLAY_OBJECT_ID.to_ne_bytes());
    bytes.extend_from_slice(&(((size as u32) << 16) | WL_DISPLAY_ERROR_OPCODE).to_ne_bytes());
    bytes.extend_from_slice(&payload);
    return bytes;
}
