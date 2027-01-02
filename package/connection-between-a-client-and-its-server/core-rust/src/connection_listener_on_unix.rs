//! The server's listening side on Unix:
//! binding the address,
//! replacing a dead server's socket file on every Unix,
//! accepting many clients in turn,
//! and stopping from another thread.

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Binding and accepting can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Make an abstract socket address on Linux.
/// What:
///     `SocketAddrExt` adds `from_abstract_name` to the standard Unix socket address.
/// Why:
///     Binding an abstract name on Linux needs that address shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
#[cfg(target_os = "linux")]
use std::os::linux::net::SocketAddrExt;
/// Test whether a file is a socket.
/// What:
///     `FileTypeExt` adds `is_socket` to a file's type on Unix.
/// Why:
///     Only a socket file left by a dead server is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: statSync(path).isSocket().
/// ```
use std::os::unix::fs::FileTypeExt;
/// A socket that waits for connections.
/// What:
///     `UnixListener` is a socket bound to an address that hands out connections.
/// Why:
///     The server listens with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::os::unix::net::UnixListener;
/// One end of a connection.
/// What:
///     `UnixStream` is a connection over a socket on this machine.
/// Why:
///     Connecting tests whether a socket file still answers,
/// and wakes the accepting thread.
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
///     A socket file's path is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// Share a value between threads.
/// What:
///     `Arc` is a counted reference,
/// freed when the last clone goes.
/// Why:
///     The stopping thread and the accepting thread share the stop flag and its signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: every object is a shared reference.
/// ```
use std::sync::Arc;
/// A value that is set once and can be waited for.
/// What:
///     `OnceLock` holds nothing until set,
/// and `wait` blocks a thread until then.
/// Why:
///     Whoever stops the listener waits until its socket is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise with its resolver: `Promise.withResolvers<void>()`.
/// ```
use std::sync::OnceLock;
/// A true or false that threads can change safely.
/// What:
///     `AtomicBool` is a boolean several threads may read and write at once.
/// Why:
///     One flag needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let asked = false`.
/// ```
use std::sync::atomic::AtomicBool;
/// How strongly a change to a shared flag is ordered.
/// What:
///     `Ordering` says what other threads must see together with the change.
/// Why:
///     The accepting thread must see the flag set when its waking connection arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::atomic::Ordering;

/// What:
///     The address and its inside,
///     from the address file beside this file.
/// Why:
///     Listening needs the platform's address shape.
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
///     The check of the peer's user,
///     from the connection file beside this file.
/// Why:
///     The server opens nothing for another user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherEndIsThisUser } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::other_end_is_this_user;
/// The writer of a server's own lines,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top.
/// Why:
///     A refused connection is worth a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from './lines_written_to_standard_error.ts';
/// ```
use crate::lines_written_to_standard_error::write_line;

/// What:
///     The server's listening socket,
///     with the handle that stops it.
/// Why:
///     Accepting and stopping belong together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Listener = { socket: Server; stop: Stop };
/// ```
pub struct Listener {
    /// The bound socket;
    /// its name is free again when this is dropped.
    socket: UnixListener,
    /// How another thread stops the accepting.
    stop: Stop,
}

/// What:
///     A handle another thread keeps to stop the accepting.
///     Each field is shared (`Arc`) with the listener.
/// Why:
///     The accepting thread is blocked in the kernel and has to be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Stop = { asked: { value: boolean }; closed: PromiseWithResolvers<void>; address: Address };
/// ```
#[derive(Clone)]
pub struct Stop {
    /// Set when somebody wants no more connections accepted.
    asked: Arc<AtomicBool>,
    /// Set once the listening socket is closed.
    closed: Arc<OnceLock<()>>,
    /// Where to connect to wake the accepting thread.
    address: Address,
}

/// Stopping the listener.
impl Stop {
    /// What:
    ///     Asks the listener to close its socket and returns once it is closed.
    /// Why:
    ///     A server of a newer build can take the address as soon as this returns.
    /// Gotcha:
    ///     The listener must be serving on another thread,
    ///     or this waits for good.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async stopAndWait(): Promise<void>
    /// ```
    pub fn stop_and_wait(&self) {
        // `.get()` answers `Some` once set; a second stop finds the work done.
        if self.closed.get().is_some() {
            return;
        }
        // `store(true, SeqCst)` sets the shared flag the accepting thread reads.
        self.asked.store(true, Ordering::SeqCst);
        // A connection to the listener's own address wakes the accepting thread; its answer is discarded.
        let _ = crate::connection_on_unix::connect_raw(&self.address);
        // `.wait()` blocks this thread until the value is set.
        self.closed.wait();
    }
}

/// What:
///     Claims the right to replace a stale socket file,
///     one process at a time.
/// Why:
///     Two servers meeting one stale file could both remove and bind,
///     leaving one on a name no path holds.
///     The kernel holds the lock and gives it back when this file closes or its process dies,
///     so a file left behind by a killed taker locks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claim = { file: File }; // flock held until close
/// ```
struct TakeoverClaim {
    /// The lock file whose open descriptor holds the kernel's lock;
    /// closing it releases the lock.
    _file: std::fs::File,
}

/// What:
///     Takes the takeover lock beside `path`,
///     or says another process holds it.
/// Why:
///     The lock is the kernel's on an open file,
///     never the file's mere existence,
///     so a killed holder leaves no lock held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimTakeover = (path: string) => { const f = openSync(lockPath, 'a+'); return tryFlock(f) ? { held: f } : undefined; };
/// ```
fn claim_takeover(path: &Path) -> io::Result<Option<TakeoverClaim>> {
    // `with_extension` names the lock file beside the socket file.
    let lock_path = path.with_extension("sock.taking-over");
    // `OpenOptions::new()` opens the lock file whether it already exists or not; `?` returns its refusal.
    // The file is never written, so `.truncate(false)` keeps an old taker's empty file as it was.
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)?;
    // `flock` takes the kernel's exclusive lock without waiting; a held lock answers `WOULDBLOCK`.
    return match rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
        // `Ok(())` means this process holds the takeover lock now.
        Ok(()) => Ok(Some(TakeoverClaim {
            _file: file,
        })),
        // A held lock means another process is taking over now.
        Err(error)
            if error == rustix::io::Errno::WOULDBLOCK || error == rustix::io::Errno::AGAIN =>
        {
            Ok(None)
        }
        // Any other refusal is the caller's to read.
        Err(error) => Err(error.into()),
    };
}

/// What:
///     Binds a socket file,
///     taking over one a dead server left.
/// Why:
///     A killed server's socket file refuses connections and blocks the next bind,
///     while a live server's file answers and is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bind_path(path: string): Listener | undefined;
/// ```
fn bind_path(path: &Path) -> io::Result<Option<UnixListener>> {
    // First try the plain bind; a free path returns at once.
    match UnixListener::bind(path) {
        Ok(listener) => return Ok(Some(listener)),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => {}
        Err(error) => return Err(error),
    }
    // What: Another process taking the address over holds the kernel's lock; this one leaves it alone.
    // Why:  Unlinking now would remove the socket the other process is binding.
    let claim = match claim_takeover(path)? {
        // `Some(claim)` is this process's right to take the stale file over.
        Some(claim) => claim,
        // `None` means another process is taking the address over now.
        None => return Ok(None),
    };
    // Only a socket file is taken over, and any other file is the person's.
    let is_socket = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta.file_type().is_socket(),
        Err(_) => false,
    };
    // Only a refused connection proves no server holds the socket.
    let refused = matches!(
        UnixStream::connect(path),
        Err(error) if error.kind() == io::ErrorKind::ConnectionRefused
    );
    if !is_socket || !refused {
        drop(claim);
        return Ok(None);
    }
    // Remove the dead server's file and bind this server's own; the claim guards the three calls.
    std::fs::remove_file(path)?;
    let bound = UnixListener::bind(path)?;
    drop(claim);
    return Ok(Some(bound));
}

/// What:
///     Binds the server's socket.
///     `io::Result<Option<Listener>>` is "a listener,
///     nothing because another server holds the address,
///     or a failure".
/// Why:
///     Binding is atomic,
///     so of two servers that start at once exactly one gets the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listen(address: Address): Listener | undefined;
/// ```
pub fn listen(address: &Address) -> io::Result<Option<Listener>> {
    // Each system's bind takes its own address shape.
    let bound_socket = match &address.0 {
        #[cfg(target_os = "linux")]
        Bind::Abstract(address_name) => {
            // `from_abstract_name` builds the standard address shape the listener binds to.
            let socket_address =
                std::os::unix::net::SocketAddr::from_abstract_name(address_name.as_bytes())?;
            match UnixListener::bind_addr(&socket_address) {
                Ok(bound) => bound,
                Err(error) if error.kind() == io::ErrorKind::AddrInUse => return Ok(None),
                Err(error) => return Err(error),
            }
        }
        #[cfg(any(target_os = "macos", test))]
        Bind::Path(path) => match bind_path(path)? {
            Some(bound) => bound,
            None => return Ok(None),
        },
    };
    // `Arc::new` shares the flag and the close signal; `address.clone()` copies the address into the record.
    return Ok(Some(Listener {
        socket: bound_socket,
        stop: Stop {
            asked: Arc::new(AtomicBool::new(false)),
            closed: Arc::new(OnceLock::new()),
            address: address.clone(),
        },
    }));
}

/// Accepting connections.
impl Listener {
    /// What:
    ///     A handle that stops this listener from another thread.
    /// Why:
    ///     The listener itself moves to the accepting thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopHandle(): Stop
    /// ```
    pub fn stop_handle(&self) -> Stop {
        // `.clone()` copies the handle; its parts are shared, not copied.
        return self.stop.clone();
    }

    /// What:
    ///     Hands each connection from this user to `handle` until a stop is asked,
    ///     then closes the socket.
    ///     `_most_handlers` is the number of handlers that may run at once,
    ///     which the accepting thread will read in the next edit.
    /// Why:
    ///     One thread accepts from start to end,
    ///     and the name is free when it is done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async serve(mostHandlers: number, handle: (connection: Connection) => void): Promise<void>
    /// ```
    pub fn serve(
        self,
        _most_handlers: usize,
        handle: impl Fn(crate::connection_on_unix::Connection) + Send + Sync + 'static,
    ) -> io::Result<()> {
        // `loop` repeats until `break value`, and the loop has that value.
        let outcome = loop {
            // `.accept()` blocks until somebody connects and answers the stream and its address.
            let stream = match self.socket.accept() {
                Ok((stream, _)) => stream,
                Err(error) => break Err(error),
            };
            if self.stop.asked.load(Ordering::SeqCst) {
                break Ok(());
            }
            match other_end_is_this_user(&stream) {
                Ok(true) => handle(crate::connection_on_unix::Connection(stream)),
                Ok(false) => write_line("refused a connection from another user"),
                // `format!` builds the line; `{error}` puts the failure's text into it.
                Err(error) => write_line(&format!(
                    "refused a connection whose user could not be read: {error}"
                )),
            }
        };
        // What: Remove the socket file while this listener still owns it, before closing the socket.
        // Why:  A new server that takes the path over between the two calls must not lose its own file.
        match &self.stop.address.0 {
            #[cfg(any(target_os = "macos", test))]
            Bind::Path(path) => {
                // A path socket leaves its file behind on close, so the server removes its own.
                let _ = std::fs::remove_file(path);
            }
            #[cfg(target_os = "linux")]
            Bind::Abstract(_name) => {}
        }
        // `drop` frees the socket now; `.set(())` tells whoever waits that it is closed.
        drop(self.socket);
        let _ = self.stop.closed.set(());
        return outcome;
    }
}

/// The tests of the listening server stand beside it.
#[cfg(test)]
#[path = "connection_listener_on_unix_tests.rs"]
mod connection_listener_on_unix_tests;
