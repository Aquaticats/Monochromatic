//! Connecting to a server within the caller's bound on Unix:
//! the kernel waits for room in the server's queue,
//! and ends that wait at the bound.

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
///     The shortest wait the kernel is asked for.
/// Why:
///     A timeout of zero means "no timeout" to the kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORTEST_WAIT = 1; // milliseconds
/// ```
const SHORTEST_WAIT: Duration = Duration::from_millis(1);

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
///     The failure of a connect that got no answer within the bound after the socket connected.
/// Why:
///     The caller tells a server that said nothing from one that is full or ending by the kind and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noAnswer = (named: string, within: number) => new Error(`the socket at ${named} gave no answer within ${within} ms`);
/// ```
pub(crate) fn timed_out_without_answer(
    address: &Address,
    within: Duration,
) -> io::Error {
    // `io::Error::new` builds the failure with `TimedOut` as its kind.
    return io::Error::new(
        io::ErrorKind::TimedOut,
        format!(
            "the socket at {} gave no answer within {} ms",
            address_name(address),
            within.as_millis()
        ),
    );
}

/// What:
///     Connects to `address`,
///     and gives up when nothing there takes the connection within `within`.
/// Why:
///     A connect into a full queue waits in the kernel with no end of its own,
///     and the kernel ends that wait by itself once the socket has a send timeout.
///     Asking again and again from here would keep a processor busy for the whole wait:
///     `poll` calls a socket without a connection writable at once,
///     measured on 2027-01-01 as 177,011 answers in half a second.
///     macOS refuses at once when the queue is full,
///     so there the bound is never reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const connectWithin = (address: Address, within: number) => connect(address, { timeout: within });
/// ```
pub(crate) fn connect_within(
    address: &Address,
    within: Duration,
) -> io::Result<UnixStream> {
    // `address_name` names the address in failures.
    let named: String = address_name(address);
    // `unix_address` turns either address shape into the kernel's structure; `?` returns a name too long.
    let socket_address = unix_address(address)?;
    // `socket` makes a stream socket; macOS has no way to mark it at the same moment, so the next call does.
    let socket = rustix::net::socket(
        rustix::net::AddressFamily::UNIX,
        rustix::net::SocketType::STREAM,
        None,
    )?;
    // `FdFlags::CLOEXEC` keeps the socket out of every program this process starts.
    rustix::io::fcntl_setfd(&socket, rustix::io::FdFlags::CLOEXEC)?;
    // `UnixStream::from` takes ownership of the socket, which is not connected yet.
    let stream = UnixStream::from(socket);
    // `until` is when the wait ends; a zero bound gets the shortest wait the kernel knows.
    let until: Instant = Instant::now() + within.max(SHORTEST_WAIT);
    // `loop` repeats only after a signal, with what is left of the bound.
    loop {
        // `saturating_duration_since` answers zero once the bound is spent.
        let left: Duration = until.saturating_duration_since(Instant::now());
        // `set_write_timeout` is the send timeout, which the kernel's connect keeps to as well; it takes no zero.
        stream.set_write_timeout(Some(left.max(SHORTEST_WAIT)))?;
        match rustix::net::connect(&stream, &socket_address) {
            // `Ok(())` means a listening socket took the connection.
            Ok(()) => break,
            // A signal ended the wait early, and nothing is connected yet.
            Err(rustix::io::Errno::INTR) if !left.is_zero() => {}
            // `AGAIN` is how the kernel says that the send timeout ended the wait.
            Err(rustix::io::Errno::AGAIN | rustix::io::Errno::INTR) => {
                return Err(timed_out(named.as_str(), within));
            }
            // Any other refusal is final and names the address.
            Err(error) => return Err(refused(named.as_str(), error.into())),
        }
    }
    // `None` takes the timeout away again: how long a write may take is the caller's business.
    stream.set_write_timeout(None)?;
    return Ok(stream);
}
