//! Connecting to a server within the caller's bound on Unix:
//! a non-blocking connect,
//! a wait that ends at the bound,
//! and a peer proved before the connection is handed on.

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Connecting and waiting can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// One end of a connection.
/// What:
///     `UnixStream` is a connection over a socket on this machine.
/// Why:
///     The bounded connect answers one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The caller bounds how long a connect may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;
/// A moment on the clock.
/// What:
///     `Instant` is a moment the clock can subtract another from.
/// Why:
///     The bound is measured from the moment the connect starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     The address and its inside,
///     from the address file beside this one.
/// Why:
///     Either address shape becomes a kernel socket address here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Address, Bind } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::{
    Address,
    Bind,
};

/// What:
///     The name a failure about `address` uses.
/// Why:
///     A refused or timed-out connect says which socket it looked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addressName = (address: Address) => address.kind === 'path' ? address.path : `${address.name} (kernel name)`;
/// ```
fn address_name(address: &Address) -> String {
    return match &address.0 {
        #[cfg(target_os = "linux")]
        // `format!` builds the text with the name and says it is not a file.
        Bind::Abstract(name) => format!("{name}, a name the kernel holds rather than a file"),
        // `.display()` writes the path for people; `.to_string()` owns the text.
        #[cfg(any(target_os = "macos", test))]
        Bind::Path(path) => path.display().to_string(),
    };
}

/// What:
///     The kernel's address for `address`.
/// Why:
///     The bounded connect builds one address structure for either shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unixAddress = (address: Address) => makeSockaddr(address);
/// ```
fn unix_address(address: &Address) -> io::Result<rustix::net::SocketAddrUnix> {
    return match &address.0 {
        #[cfg(target_os = "linux")]
        // `new_abstract_name` turns the name into the kernel's abstract address; `?` returns a name too long.
        Bind::Abstract(name) => Ok(rustix::net::SocketAddrUnix::new_abstract_name(
            name.as_bytes(),
        )?),
        // `new` turns the path into the kernel's socket-file address; `?` returns its refusal.
        #[cfg(any(target_os = "macos", test))]
        Bind::Path(path) => Ok(rustix::net::SocketAddrUnix::new(path.as_path())?),
    };
}

/// What:
///     The failure that names the address a connect tried.
/// Why:
///     A refused connect says where it looked,
///     as a plain connect's own error does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = (named: string, error: Error) => new Error(`the socket at ${named} refused the connection: ${error.message}`);
/// ```
fn refused(
    named: &str,
    error: io::Error,
) -> io::Error {
    // `io::Error::new` keeps the kind and builds words naming the address.
    return io::Error::new(
        error.kind(),
        format!("the socket at {named} refused the connection: {error}"),
    );
}

/// What:
///     The failure of a connect that the bound ended.
/// Why:
///     The caller tells a full queue from a refused connection by its kind and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timedOut = (named: string, within: number) => new Error(`the socket at ${named} took no connection within ${within} ms`);
/// ```
fn timed_out(
    named: &str,
    within: Duration,
) -> io::Error {
    // `io::Error::new` builds the failure with `TimedOut` as its kind.
    return io::Error::new(
        io::ErrorKind::TimedOut,
        format!(
            "the socket at {named} took no connection within {} ms, so nothing there is accepting connections",
            within.as_millis()
        ),
    );
}

/// What:
///     Says that `socket` has a peer,
///     or fails naming the address.
/// Why:
///     A socket that was bound and never connected has no peer,
///     and handing one on would make every later step fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proved = (socket: Socket, named: string) => getpeername(socket) ? ok() : throw refused(named);
/// ```
fn proved(
    socket: &impl std::os::fd::AsFd,
    named: &str,
) -> io::Result<()> {
    // The answer's `Ok(Some(_))` has a peer; `Err(error)` is the operating system's refusal.
    return match rustix::net::getpeername(socket) {
        // `Ok(Some(_peer))` means a peer is there, so the connection is real.
        Ok(Some(_peer)) => Ok(()),
        // `Ok(None)` is a socket with no peer, which is not a connection.
        Ok(None) => Err(refused(
            named,
            io::Error::new(
                io::ErrorKind::NotConnected,
                format!("the socket at {named} has no peer"),
            ),
        )),
        // `.into()` turns the kernel's error into the standard error.
        Err(error) => Err(refused(named, error.into())),
    };
}

/// What:
///     Connects to `address` within `within`,
///     retrying while the queue is full and proving a connection with `getpeername`.
/// Why:
///     A connect that waits in the kernel on a full queue has no end,
///     and a non-blocking connect into a full queue returns `EAGAIN` without connecting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectWithin = (address: Address, within: number) => nonBlockingConnectUntil(address, Date.now() + within);
/// ```
pub(crate) fn connect_within(
    address: &Address,
    within: Duration,
) -> io::Result<UnixStream> {
    // `address_name` names the address in failures.
    let named: String = address_name(address);
    // `socket_with` makes a non-blocking stream socket that closes at exec; `?` returns its failure.
    let socket = rustix::net::socket_with(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        rustix::net::SocketFlags::NONBLOCK | rustix::net::SocketFlags::CLOEXEC,
        None,
    )?;
    // `unix_address` turns either address shape into the kernel's structure.
    let socket_address = unix_address(address)?;
    // `.max(Duration::from_millis(1))` gives a zero bound a wait long enough for one attempt.
    let until: Instant = Instant::now() + within.max(Duration::from_millis(1));
    // `loop` repeats until `break`, or `return`s a failure.
    loop {
        // `connect` asks for the connection; its answer is either made, under way, or refused.
        match rustix::net::connect(&socket, &socket_address) {
            // `Ok(())` means the kernel connected the socket; the next step proves the peer.
            Ok(()) => {
                proved(&socket, named.as_str())?;
                break;
            }
            // `ISCONN` is a second connect of an already connected socket.
            Err(rustix::io::Errno::ISCONN) => {
                proved(&socket, named.as_str())?;
                break;
            }
            // A zero budget is a single attempt, whose refusal names the address.
            Err(error) if within.is_zero() => {
                return Err(refused(named.as_str(), error.into()));
            }
            // No room in the queue, a connect under way, or a signal that came first is waited for below.
            Err(
                rustix::io::Errno::AGAIN
                | rustix::io::Errno::INPROGRESS
                | rustix::io::Errno::ALREADY
                | rustix::io::Errno::INTR,
            ) => {}
            // Any other refusal is final and names the address.
            Err(error) => return Err(refused(named.as_str(), error.into())),
        }
        // `saturating_duration_since` answers zero once the bound is spent.
        let left: Duration = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            // `timed_out` builds the failure the bound's end answers with.
            return Err(timed_out(named.as_str(), within));
        }
        // `Timespec` is the wait's length in seconds and nanoseconds.
        let waiting = rustix::event::Timespec {
            tv_sec: i64::try_from(left.as_secs()).unwrap_or(i64::MAX),
            tv_nsec: left.subsec_nanos().into(),
        };
        // `PollFd::new` watches the socket for being writable.
        let mut watched = [rustix::event::PollFd::new(
            &socket,
            rustix::event::PollFlags::OUT,
        )];
        // `poll` waits for the socket or the time; only an interrupted wait is repeated.
        match rustix::event::poll(&mut watched, Some(&waiting)) {
            // Ready or not, the connect is asked again: only it can say whether a peer took the socket.
            Ok(_ready) => {}
            // `INTR` is a signal ending the wait, which is tried again with what is left.
            Err(rustix::io::Errno::INTR) => continue,
            // Any other poll failure names the address.
            Err(error) => return Err(refused(named.as_str(), error.into())),
        }
    }
    // `UnixStream::from` takes ownership of the connected socket.
    let stream = UnixStream::from(socket);
    // Restore blocking mode so later reads and writes behave as before.
    stream.set_nonblocking(false)?;
    return Ok(stream);
}
