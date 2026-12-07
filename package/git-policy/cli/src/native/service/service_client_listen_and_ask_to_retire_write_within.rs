//! What:
//!  What became of writing one line into a connection of the commit service,
//!  and the write itself:
//!  every byte in,
//!  or the step that gave up and why.
//! Why:
//!   A write of a request waits in the kernel until the service reads it,
//!   and a service that stopped reading never does,
//!   so the write is bounded by a silence window and by a ceiling,
//!   and it says which of the two ends it reached.
//!   The reading half of the same connection is a file beside this one
//!   (`service_client_listen_and_ask_to_retire.rs`),
//!   which lends these two names through its own door.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const wrote = writeWithin(socket, bytes, silence, ceiling); // 'all' | 'nothing-taken' | 'too-slow' | 'ended'
//! ```

// What:    `AsRawFd` lends the number the kernel knows a connection by, and `UnixStream` is the connection.
// Why:     the write asks the kernel about the descriptor it holds and never about the stream's buffers.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Socket } from 'node:net';
// ```
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
// What:    `Duration` is a length of time and `Instant` a reading of the monotonic clock; their siblings are
//          `SystemTime`, which is wall clock, and a bare number of milliseconds.
// Why:     the two bounds are lengths of time and the write measures it by the clock that cannot go backwards.
//
// In TS you'd write (pseudocode):
// ```ts
// const began = performance.now(); const left = ceiling - (performance.now() - began);
// ```
use std::time::{
    Duration,
    Instant,
};

/// What became of writing one line into the connection:
/// every byte went in,
/// or the step gave up and why.
/// Why:
///   A write of a request waits for the service to read it,
/// and a service that stopped reading never takes a byte,
///  so the step that writes says which of the two ends it reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wrote = 'all' | 'nothing-taken' | 'too-slow' | 'ended'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Wrote {
    /// Every byte went into the connection.
    All,
    /// The service took no byte for the whole silence window:
    /// it stopped reading.
    NothingTaken,
    /// The service took bytes but the whole line did not go in within the ceiling.
    TooSlow,
    /// The connection ended before the whole line went in.
    Ended,
}

/// What:
///  Writes every byte of `bytes` into the connection,
/// giving up when the service takes nothing for `silence` or when the whole write outlasts `ceiling`.
/// Why:
///   One `write_all` of a request waits in the kernel until the other end reads it,
/// and a service that stopped
///   reading never does:
/// a request of one mebibyte fills both buffers of the connection (233,152 bytes measured here) and then
///  waits with no end,
/// so no bound of the client is ever looked at again
/// (`wait_ceilings.rs`,
///  `REQUEST_WRITE_SILENCE`).
/// The wait is on progress,
///  not on a clock:
///  a service that takes bytes is reading,
/// so the silence window starts
///  again with every byte the kernel accepts,
/// and only the whole write has a ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeWithin(socket, bytes, 5_000, 10_000) // 'all' | 'nothing-taken' | 'too-slow' | 'ended'
/// ```
pub(crate) fn write_within(
    stream: &UnixStream,
    bytes: &[u8],
    silence: Duration,
    ceiling: Duration,
) -> Wrote {
    let began: Instant = Instant::now();
    let mut written: usize = 0;
    let mut took_a_byte: Instant = began;
    while written < bytes.len() {
        let whole_left: Duration = ceiling.saturating_sub(began.elapsed());
        let silence_left: Duration = silence.saturating_sub(took_a_byte.elapsed());
        if whole_left.is_zero() {
            return Wrote::TooSlow;
        }
        if silence_left.is_zero() {
            return Wrote::NothingTaken;
        }
        let mut waiting: libc::pollfd = libc::pollfd {
            fd: stream.as_raw_fd(),
            events: libc::POLLOUT,
            revents: 0,
        };
        let millis: libc::c_int =
            libc::c_int::try_from(whole_left.min(silence_left).as_millis().max(1))
                .unwrap_or(libc::c_int::MAX);
        // SAFETY: `waiting` is one valid `pollfd` for the call, which reads and writes only that.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut waiting, 1, millis) };
        if ready < 0 {
            // A signal that came first is not the end of the write, so the loop looks at the clock again.
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Wrote::Ended;
        }
        // Nothing to write to a connection that reported a hang-up or an error; the send below would say the same.
        if ready == 0 {
            continue;
        }
        // One send at a time, and never waiting in the kernel: the room the poll just proved is what it takes, and a send
        //  that would wait returns instead, so this loop keeps the clock it reads.
        // SAFETY: the pointer and length are this function's own slice, and `MSG_DONTWAIT` and `MSG_NOSIGNAL` are flags the
        //  kernel takes for a send on a connected socket.
        let sent: isize = unsafe {
            libc::send(
                stream.as_raw_fd(),
                bytes[written..].as_ptr().cast(),
                bytes.len() - written,
                libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
            )
        };
        if sent < 0 {
            let failed: std::io::Error = std::io::Error::last_os_error();
            if failed.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            if failed.kind() == std::io::ErrorKind::WouldBlock {
                // The socket takes nothing yet: the loop waits for room again, under the two bounds.
                continue;
            }
            return Wrote::Ended;
        }
        if sent == 0 {
            return Wrote::Ended;
        }
        written += usize::try_from(sent).unwrap_or(usize::MAX);
        took_a_byte = Instant::now();
    }
    return Wrote::All;
}
