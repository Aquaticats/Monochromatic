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
/// A value that answers once later.
/// What:
///     `Future` is the trait of a value still to be produced;
///     here it is the reserve library's recovery.
/// Why:
///     The reserve library's `win_back` is async,
/// and the accepting thread polls it once to its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Promise.
/// ```
use std::future::Future;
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
#[cfg(any(target_os = "macos", test))]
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
/// The number behind an open descriptor.
/// What:
///     `AsRawFd` lends the kernel's number for a file.
///     Its sibling is `AsFd`,
/// which lends the descriptor as a handle.
/// Why:
///     `poll` watches the listening socket's number until a client waits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number from `fs.openSync`.
/// ```
use std::os::fd::AsRawFd;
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
#[cfg(any(target_os = "macos", test))]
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
///     `Context` ties a polled future to the waker it would wake;
///     `Poll` is its answer so far,
///     ready with a value or pending;
///     `Waker` is the handle it would wake.
/// Why:
///     The accepting thread polls the reserve library's always-ready recovery future once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the promise executor's resolve and the promise's state.
/// ```
use std::task::{
    Context,
    Poll,
    Waker,
};

/// What:
///     One open file kept in reserve for a full file table.
/// Why:
///     The shared library keeps the number of an answered client with `dup2`
///     and wins the reserve back after another open took its freed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::OpenFileInReserve;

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
///     The check of the peer's user
///     and the three one-field answers the server sends when it takes a connection,
///     from the connection file beside this file.
/// Why:
///     The server opens nothing for another user,
///     and the client learns whether it is served,
///     turned away,
///     or met with an ending server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherEndIsThisUser, CONNECTION_ANSWER_SERVED, CONNECTION_ANSWER_FULL, CONNECTION_ANSWER_ENDING } from './connection_on_unix.ts';
/// ```
use crate::connection_on_unix::{
    CONNECTION_ANSWER_ENDING,
    CONNECTION_ANSWER_FULL,
    CONNECTION_ANSWER_SERVED,
    Connection,
    other_end_is_this_user,
};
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
///     How long the accepting thread waits before asking again for a descriptor.
/// Why:
///     The open-the-door helper waits 50 ms after a failed accept
///     (`package/secret-store/cli/src/starting_programs/limits_of_the_door.rs:87`);
///     the same pause keeps a retry with no reserve off the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_WITHOUT_A_DESCRIPTOR = 50; // milliseconds
/// ```
const RETRY_WITHOUT_A_DESCRIPTOR: std::time::Duration = std::time::Duration::from_millis(50);

/// What:
///     Whether a handler thread is still running.
/// Why:
///     The accepting thread keeps only running handlers to join when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handlerIsRunning = (handler: Worker) => !handler.isFinished;
/// ```
fn handler_is_running(handler: &std::thread::JoinHandle<()>) -> bool {
    return !handler.is_finished();
}

/// What:
///     Counts one running handler and lowers the count when the handler ends,
///     also when it panics.
/// Why:
///     A handler that panics must free its place so the next client is served.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ActiveHandler { constructor(private active: { value: number }) {} release() { this.active.value -= 1; } }
/// ```
struct ActiveHandler {
    /// How many handlers are running now,
    /// shared with the accepting thread.
    active: Arc<std::sync::atomic::AtomicUsize>,
}

/// What:
///     Drops the running-handler count by one when the handler ends.
/// Why:
///     Rust runs `drop` on the way out of a panic too,
///     so a failed handler frees its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // finally { active.value -= 1; }
/// ```
impl Drop for ActiveHandler {
    /// What:
    ///     `fetch_sub(1, SeqCst)` lowers the shared count by one.
    /// Why:
    ///     Another client takes the free place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.active.value -= 1;
    /// ```
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What:
///     Sends the server's one-field answer on `stream` without waiting for the client to read.
/// Why:
///     A client that never reads must still hear that the server is full or ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sendAnswer = (stream: Socket, answer: Uint8Array) => stream.write(messageOf([answer]), () => {});
/// ```
fn send_answer(
    stream: &UnixStream,
    answer: &[u8],
) {
    // `encode_message` puts the field in the library's message format; a failure leaves nothing to send.
    if let Ok(message) = crate::messages::encode_message(&[answer]) {
        // `send` with `DONTWAIT` writes what the socket buffer holds and returns at once when it is full or the
        // client is gone.
        let _ = rustix::net::send(stream, message.as_slice(), rustix::net::SendFlags::DONTWAIT);
    }
}

/// What:
///     Runs one accepted connection and,
///     when asked,
///     ends the client that has said nothing longest.
/// Why:
///     A server whose file table is full wins a lost reserve back by ending its longest silent client,
///     and the listener knows no program's protocol to choose that client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ConnectionHandler { handle(connection: Connection): void; endLongestSilent(): boolean; }
/// ```
pub trait ConnectionHandler: Send + Sync + 'static {
    /// What:
    ///     Runs `connection` on this handler's own handler thread.
    /// Why:
    ///     Every accepted client is the caller's to serve.
    fn handle(&self, connection: Connection);

    /// What:
    ///     Ends the client that has said nothing longest and answers whether one was ended.
    /// Why:
    ///     The listener frees a full table's place to win its reserve back,
    ///     and a handler with no silent client answers false.
    fn end_longest_silent(&self) -> bool {
        return false;
    }
}

/// What:
///     Gives a plain closure the handler shape,
///     with no silent client to end.
/// Why:
///     A server that tracks silent connections writes its own handler,
///     and every other caller still passes one closure.
impl<F> ConnectionHandler for F
where
    F: Fn(Connection) + Send + Sync + 'static,
{
    /// Runs the closure on the connection.
    fn handle(&self, connection: Connection) {
        self(connection);
    }
}

/// What:
///     Waits until a client is queued on `socket` or `stop` is asked.
/// Why:
///     An accept takes an open file even while nobody comes,
///     so the reserve is given up only once a client waits.
fn wait_until_a_client_waits(
    socket: &UnixListener,
    stop: &Stop,
) -> io::Result<()> {
    // `pollfd` tells the kernel which descriptor to watch and which event it should report.
    let mut descriptor = libc::pollfd {
        fd: socket.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        // A stop asked before the wait ends the loop at once.
        if stop.asked.load(Ordering::SeqCst) {
            return Ok(());
        }
        // SAFETY: `descriptor` names this live listener socket and `poll` reads only its own fields.
        let ready: libc::c_int = unsafe { libc::poll(&raw mut descriptor, 1, -1) };
        if ready > 0 {
            return Ok(());
        }
        if ready < 0 {
            // What: `last_os_error` turns the kernel's refusal into an `io::Error`.
            // Why:  a signal that interrupted the wait must ask again.
            let problem: io::Error = io::Error::last_os_error();
            if problem.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(problem);
        }
    }
}

/// What:
///     Wins a lost reserve back,
///     ending the handler's longest silent connection while the table stays full.
/// Why:
///     A lost reserve must stand again before the next client is taken.
fn win_the_reserve_back(
    reserve: &OpenFileInReserve,
    handler: &dyn ConnectionHandler,
) -> bool {
    // What: `win_back` is an async call whose callback is already ready, so one poll finishes it.
    // Why:  the accepting thread is synchronous and waits for the library's recovery once.
    let mut winning =
        std::pin::pin!(reserve.win_back(|| return std::future::ready(handler.end_longest_silent())));
    // `Context` carries the waker the future would use; an always-ready future never wakes.
    let mut context: Context<'_> = Context::from_waker(Waker::noop());
    return match winning.as_mut().poll(&mut context) {
        // `Ok(won)` says whether a reserve is held now.
        Poll::Ready(Ok(won)) => won,
        // A failure other than a full table is a line the caller must read.
        Poll::Ready(Err(problem)) => {
            write_line(&format!("the reserve could not be won back: {problem}"));
            false
        }
        // Every future this closure makes is already ready, so a pending wait never happens.
        Poll::Pending => unreachable!("the reserve callback answers without waiting"),
    };
}

/// What:
///     The server's listening socket,
///     with the handle that stops it
///     and one open file kept in reserve for a moment with no open file left.
/// Why:
///     Accepting and stopping belong together,
///     and the shared reserve keeps the answered client's number with `dup2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Listener = { socket: Server; stop: Stop; reserve: OpenFileInReserve | undefined };
/// ```
pub struct Listener {
    /// The bound socket;
    /// its name is free again when this is dropped.
    socket: UnixListener,
    /// How another thread stops the accepting.
    stop: Stop,
    /// One open file kept in reserve for the moment an accept finds no open file left.
    reserve: Option<OpenFileInReserve>,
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
#[cfg(any(target_os = "macos", test))]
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
#[cfg(any(target_os = "macos", test))]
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
#[cfg(any(target_os = "macos", test))]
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
    // What: `OpenFileInReserve::open` opens one standing file and one held file in reserve.
    // Why:  a full table can answer one client and keep the answered client's number as the next reserve.
    let reserve: Option<OpenFileInReserve> = Some(OpenFileInReserve::open()?);
    // `Arc::new` shares the flag and the close signal; `address.clone()` copies the address into the record.
    return Ok(Some(Listener {
        socket: bound_socket,
        stop: Stop {
            asked: Arc::new(AtomicBool::new(false)),
            closed: Arc::new(OnceLock::new()),
            address: address.clone(),
        },
        reserve,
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
    ///     Takes each connection from this user on the accepting thread,
    ///     answers it served,
    ///     full or ending,
    ///     and hands it to `handle` on a thread of its own,
    ///     at most `most_handlers` handlers at once,
    ///     until a stop is asked;
    ///     then closes the socket first and waits for the running handlers afterwards.
    /// Why:
    ///     One thread accepts from start to end,
    ///     and the accepting thread waits for no handler,
    ///     so a packed,
    ///     silent or panicking client holds up nobody.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async serve(mostHandlers: number, handle: (connection: Connection) => void): Promise<void>
    /// ```
    pub fn serve(
        self,
        most_handlers: usize,
        handle: impl ConnectionHandler,
    ) -> io::Result<()> {
        // Destructuring takes the socket, the stop handle and the reserve out of `self`.
        let Listener {
            socket,
            stop,
            reserve: held_reserve,
        } = self;
        // `held_reserve` keeps one open file in reserve for a full table while the server runs.
        let reserve: Option<OpenFileInReserve> = held_reserve;
        // `Arc::new(handle)` shares the handler with every handler thread.
        let shared_handle: Arc<dyn ConnectionHandler> = Arc::new(handle);
        // How many handlers run now; the accepting thread reads and raises it, handlers lower it.
        let active: Arc<std::sync::atomic::AtomicUsize> =
            Arc::new(std::sync::atomic::AtomicUsize::new(0));
        // `Vec::new()` holds the running handler threads so the server can wait for them at its end.
        let mut handlers: Vec<std::thread::JoinHandle<()>> = Vec::new();
        // `loop` repeats until `break value`, and the loop has that value.
        let outcome = loop {
            // Dropping handles of handlers that already ended keeps the list to the running ones.
            handlers.retain(handler_is_running);
            // What: A lost reserve is won back before the next client is taken.
            // Why:  a client with no open file left must not meet a server with no reserve to answer it.
            if let Some(reserve) = reserve.as_ref() {
                if !reserve.is_held() && !win_the_reserve_back(reserve, shared_handle.as_ref()) {
                    write_line(
                        "the reserve is not held and no silent connection is left to end; asking again after a pause",
                    );
                    std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                    continue;
                }
            }
            // `.accept()` blocks until somebody connects and answers the stream and its address.
            let stream = match socket.accept() {
                Ok((stream, _)) => stream,
                // `raw_os_error` is the kernel's error number behind the failure.
                Err(error) => match error.raw_os_error() {
                    // A signal or a client that left before it was taken leaves the server as it was.
                    Some(libc::EINTR | libc::ECONNABORTED | libc::EAGAIN) => continue,
                    // `EMFILE` and `ENFILE` say no descriptor is left; the others end the server.
                    Some(libc::EMFILE | libc::ENFILE) => {
                        // What: Wait until a client is queued before giving the reserve up.
                        // Why:  an accept takes an open file even while nobody comes, so a client must wait first.
                        if let Err(problem) = wait_until_a_client_waits(&socket, &stop) {
                            write_line(&format!(
                                "waiting for a client with no open file left failed: {problem}"
                            ));
                            std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                            continue;
                        }
                        // A stop asked with no descriptor left still ends the server at once.
                        if stop.asked.load(Ordering::SeqCst) {
                            break Ok(());
                        }
                        let Some(reserve) = reserve.as_ref() else {
                            // With no reserve, wait for a descriptor to be free again instead of ending.
                            write_line(&format!(
                                "no descriptor is left and no reserve is held; asking again after a pause: {error}"
                            ));
                            std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                            continue;
                        };
                        // What: Win the reserve back if another open took its freed number.
                        // Why:  a client must not be taken while no reserve is held.
                        if !reserve.is_held() && !win_the_reserve_back(reserve, shared_handle.as_ref()) {
                            std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                            continue;
                        }
                        // What: Give the held file up so this accept has one place.
                        // Why:  the thread that gives it up is the one that takes it back.
                        if !reserve.give_up() {
                            std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                            continue;
                        }
                        let stream = match socket.accept() {
                            Ok((stream, _)) => stream,
                            Err(again) => match again.raw_os_error() {
                                Some(libc::EINTR | libc::ECONNABORTED | libc::EAGAIN) => {
                                    if !win_the_reserve_back(reserve, shared_handle.as_ref()) {
                                        std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                                    }
                                    continue;
                                }
                                Some(libc::EMFILE | libc::ENFILE) => {
                                    write_line(&format!(
                                        "another open took the freed number before the next client was taken: {again}"
                                    ));
                                    if !win_the_reserve_back(reserve, shared_handle.as_ref()) {
                                        std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                                    }
                                    continue;
                                }
                                _ => break Err(again),
                            },
                        };
                        // A stop asked while no descriptor was left still gets its answer at once.
                        if stop.asked.load(Ordering::SeqCst) {
                            send_answer(&stream, CONNECTION_ANSWER_ENDING);
                            break Ok(());
                        }
                        send_answer(&stream, CONNECTION_ANSWER_FULL);
                        // What: Turn the accepted connection's own number into the next reserve.
                        // Why:  closing the connection first would leave its number free for another open.
                        if let Err(problem) = reserve.keep_number_of(stream) {
                            write_line(&format!(
                                "the accepted connection's number could not become the reserve: {problem}"
                            ));
                            if !win_the_reserve_back(reserve, shared_handle.as_ref()) {
                                std::thread::sleep(RETRY_WITHOUT_A_DESCRIPTOR);
                            }
                        }
                        continue;
                    }
                    // What: Any other failure ends the server with its error.
                    // Why:  `EBADF`, `ENOTSOCK` or `EINVAL` says the listening socket itself can no longer accept,
                    //       so retrying would spin without ever taking a client.
                    _ => break Err(error),
                },
            };
            if stop.asked.load(Ordering::SeqCst) {
                send_answer(&stream, CONNECTION_ANSWER_ENDING);
                break Ok(());
            }
            match other_end_is_this_user(&stream) {
                Ok(true) => {}
                Ok(false) => {
                    write_line("refused a connection from another user");
                    continue;
                }
                // `format!` builds the line; `{error}` puts the failure's text into it.
                Err(error) => {
                    write_line(&format!(
                        "refused a connection whose user could not be read: {error}"
                    ));
                    continue;
                }
            }
            if active.load(Ordering::SeqCst) >= most_handlers {
                send_answer(&stream, CONNECTION_ANSWER_FULL);
                continue;
            }
            active.fetch_add(1, Ordering::SeqCst);
            // `Arc::clone` shares the handler and the count with the handler thread.
            let active_for_handler = Arc::clone(&active);
            let handle_for_handler = Arc::clone(&shared_handle);
            // `channel()` passes the connection to the handler thread only after its thread exists.
            let (sender, receiver) = std::sync::mpsc::channel();
            let spawned = std::thread::Builder::new()
                .name("connection-handler".to_owned())
                .spawn(move || {
                    // `_active_handler` frees the place when this thread returns or panics.
                    let _active_handler = ActiveHandler {
                        active: active_for_handler,
                    };
                    // `let Ok(...) else` leaves when the accepting thread ended without sending a connection.
                    let Ok(connection) = receiver.recv() else {
                        return;
                    };
                    handle_for_handler.handle(connection);
                });
            match spawned {
                Ok(handler) => {
                    handlers.push(handler);
                    send_answer(&stream, CONNECTION_ANSWER_SERVED);
                    // `.send(Connection(Arc::new(stream)))` hands the connection over; no failure is expected now.
                    if sender.send(Connection(Arc::new(stream))).is_err() {
                        write_line("a handler ended before it took its connection");
                    }
                }
                Err(error) => {
                    active.fetch_sub(1, Ordering::SeqCst);
                    send_answer(&stream, CONNECTION_ANSWER_FULL);
                    write_line(&format!("a handler could not be started: {error}"));
                }
            }
        };
        // What: Remove the socket file while this listener still owns it, before closing the socket.
        // Why:  A new server that takes the path over between the two calls must not lose its own file.
        match &stop.address.0 {
            #[cfg(any(target_os = "macos", test))]
            Bind::Path(path) => {
                // A path socket leaves its file behind on close, so the server removes its own.
                let _ = std::fs::remove_file(path);
            }
            #[cfg(target_os = "linux")]
            Bind::Abstract(_name) => {}
        }
        // `drop` frees the socket now; `.set(())` tells whoever waits that it is closed.
        drop(socket);
        let _ = stop.closed.set(());
        // What: Wait for everything already handed to a handler, after the door is closed.
        // Why:  The server ends only when its work is done, and a client that arrives meanwhile is refused at once.
        for handler in handlers {
            // A handler that panicked ended; its place was freed when its thread unwound.
            let _ = handler.join();
        }
        return outcome;
    }
}

/// The tests of the listening server stand beside it.
#[cfg(test)]
#[path = "connection_listener_on_unix_tests.rs"]
mod connection_listener_on_unix_tests;
