//! The connection between the client and the server,
//! as Linux makes it:
//! an abstract Unix socket,
//! a socket whose name lives in the kernel and is no file,
//! so nothing stays behind when a process dies.
//!
//! Everything about the connection stands in this file:
//! its address,
//! listening,
//! accepting,
//! connecting
//! and which user is on the other end.
//! A socket file in a private folder or a named pipe takes this file's place on another system:
//! other files name only what this one offers,
//! and nothing of what it is made of.

/// The standard library's input and output.
/// What:
///     The module `std::io`,
///     brought in under its own name `io`;
///     `io::Result` is "a value,
///     or why reading or writing failed".
/// Why:
///     Every step on a socket can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// The reading half of a stream.
/// What:
///     `Read` is the standard trait (a set of methods,
///     like a TS interface) of anything bytes come from.
/// Why:
///     A connection is offered to the message reader as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// The writing half of a stream.
/// What:
///     `Write` is the standard trait of anything bytes go to.
/// Why:
///     A connection is offered to the message writer as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::Write;
/// Make an abstract socket address.
/// What:
///     `SocketAddrExt` is the Linux addition to the standard socket address that gives it `from_abstract_name`.
/// Why:
///     The server's address is such a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
use std::os::linux::net::SocketAddrExt;
/// Read a path as bytes.
/// What:
///     `OsStrExt` is the Unix addition to the operating system's text that gives it `as_bytes`.
/// Why:
///     The name of the socket is made from the bytes of a folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStrExt;
/// The address of a Unix socket.
/// What:
///     `SocketAddr` here is the address of a socket on this machine,
///     not the network address of the same name in `std::net`.
/// Why:
///     The server and the client must use the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `type Address = string`.
/// ```
use std::os::unix::net::SocketAddr;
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
///     Its sibling `TcpStream` is the same over the network.
/// Why:
///     The client and the server talk over one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The folder the address is made from is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
///     the sibling of the borrowed `Path`.
/// Why:
///     The runtime folder is read from the environment and handed to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// Share a value between threads.
/// What:
///     `Arc` is a counted reference:
///     each clone points at the same value,
///     which is freed when the last one goes.
///     Its sibling `Rc` does the same within one thread only.
/// Why:
///     The thread that asks the server to stop accepting and the thread that accepts share two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: every object is a shared reference.
/// ```
use std::sync::Arc;
/// A value that is set once and can be waited for.
/// What:
///     `OnceLock` holds nothing until it is set,
///     and `wait` blocks a thread until then.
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
///     Its sibling `std::sync::Mutex<bool>` locks around a plain one.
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
///     `Ordering` says what else other threads must see together with the change;
///     `SeqCst` is the strongest and simplest to reason about.
/// Why:
///     The accepting thread must see the flag set when the connection that wakes it arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::atomic::Ordering;

/// The one-call form of the fingerprint.
/// What:
///     `Digest` is the trait that gives `Sha256` its `digest` function.
///     A method of a trait can be called only where the trait is imported.
/// Why:
///     The whole input is at hand,
///     so one call does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
use sha2::Digest;
/// A fingerprint of bytes.
/// What:
///     `Sha256` turns any number of bytes into 32 bytes that are different for different input.
/// Why:
///     An abstract name has a limit of 107 bytes and a folder's path has a far higher one,
///     so the name carries the path's fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Sha256;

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
///     The start of the socket's name.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     It tells this server's socket apart from any other program's,
///     also in a listing of sockets.
///     38 bytes of name and 64 of fingerprint stay below the limit of 107.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_START = 'monochromatic-browser-selector-server-';
/// ```
const NAME_START: &str = "monochromatic-browser-selector-server-";

/// What:
///     Where the server listens and the client connects.
///     `struct Address(SocketAddr)` wraps one value in a type of its own,
///     whose inside other files cannot reach.
///     `#[derive(Clone)]` lets it be copied with `.clone()`.
/// Why:
///     Other files hold and pass an address without knowing what it is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Address = { readonly name: string };
/// ```
#[derive(Clone)]
pub struct Address(
    /// The abstract socket name the server listens on.
    SocketAddr,
);

/// What:
///     The server's address for one runtime folder,
///     the folder of a user's login that only that user can open.
///     `&Path` is a path lent to read.
/// Why:
///     The name comes from the folder and nothing else,
///     so two runtime folders never share a server and every program of one login finds the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addressForRuntimeFolder(folder: string): Address;
/// ```
pub fn address_for_runtime_folder(folder: &Path) -> io::Result<Address> {
    // What:     `.as_os_str().as_bytes()` views the path as its bytes and `Sha256::digest` fingerprints them.
    // Why:      See the import.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fingerprint = createHash('sha256').update(folder).digest();
    // ```
    let fingerprint = Sha256::digest(folder.as_os_str().as_bytes());
    // What:     `.to_owned()` copies the fixed text into text that can grow; `let mut` allows that.
    // Why:      The fingerprint is appended to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let name = NAME_START;
    // ```
    let mut name = NAME_START.to_owned();
    // What:     `for byte in fingerprint.iter()` walks the bytes. `format!("{byte:02x}")` writes one as two
    //           hexadecimal digits; the `!` marks a macro, code that writes code. `push_str(&...)` appends the
    //           text lent to it.
    // Why:      A name of letters and digits is readable in a listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // name += fingerprint.toString('hex');
    // ```
    for byte in fingerprint.iter() {
        name.push_str(&format!("{byte:02x}"));
    }
    // What:     `SocketAddr::from_abstract_name` builds an address that names no file; `?` returns at once when
    //           that fails; `Ok(...)` is the success case of `Result` and `Address(...)` wraps it.
    // Why:      This is the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: `\0${name}` };
    // ```
    return Ok(Address(SocketAddr::from_abstract_name(name.as_bytes())?));
}

/// What:
///     The folder the desktop gives this login for sockets,
///     read from `XDG_RUNTIME_DIR`.
///     `io::Result<PathBuf>` is "the path,
///     or why there is none".
/// Why:
///     The address is made from it,
///     and so is the path of a display that is named without its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runtimeFolder(): string; // throws when the variable is not a full path
/// ```
pub fn runtime_folder() -> io::Result<PathBuf> {
    // What:     `std::env::var_os` reads one variable of the environment as an `Option`, Rust's "a value or
    //           nothing"; `.map(PathBuf::from)` turns a value into a path and leaves nothing as nothing.
    //           `.filter(|folder| ...)` keeps the path only when the test holds; `|folder| ...` is an arrow
    //           function with its parameter between the bars.
    // Why:      The specification of the variable wants a full path; a relative one would name a different folder
    //           in every current folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = isAbsolute(process.env.XDG_RUNTIME_DIR ?? '') ? process.env.XDG_RUNTIME_DIR : undefined;
    // ```
    let folder = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|folder| return folder.is_absolute());
    // What:     `.ok_or_else(f)` turns "nothing" into the failure that `f` builds.
    // Why:      Without the folder there is no address, and the message says which variable is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder === undefined) throw new Error('XDG_RUNTIME_DIR is not set to a full path');
    // return folder;
    // ```
    return folder.ok_or_else(|| {
        return io::Error::new(
            io::ErrorKind::NotFound,
            "XDG_RUNTIME_DIR is not set to a full path",
        );
    });
}

/// What:
///     The address of this login's server.
/// Why:
///     The server and the client ask for it without naming what it is made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addressOfThisLogin(): Address;
/// ```
pub fn address_of_this_login() -> io::Result<Address> {
    // `&runtime_folder()?` lends the folder to the function and returns at once when there is none.
    return address_for_runtime_folder(&runtime_folder()?);
}

/// What:
///     One end of a conversation between the client and the server.
///     The wrapped `UnixStream` is not reachable from other files.
/// Why:
///     Other files read and write it and know nothing else about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Connection = Duplex;
/// ```
pub struct Connection(
    /// The socket's end.
    UnixStream,
);

/// The steps on a connection besides reading and writing.
impl Connection {
    /// What:
    ///     A second handle on the same connection.
    ///     `&self` is `this` lent to read,
    ///     and `Self` is the type itself.
    /// Why:
    ///     One thread reads while another writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clone(): Connection
    /// ```
    pub fn try_clone(&self) -> io::Result<Self> {
        // What:     `self.0` is the wrapped value; `try_clone` duplicates the handle and `Connection` wraps it.
        // Why:      See above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this; // one object serves both directions in Node
        // ```
        return Ok(Self(self.0.try_clone()?));
    }

    /// What:
    ///     Ends both directions of the conversation.
    ///     What was written before still reaches the other end.
    /// Why:
    ///     Both ends see the end of the stream,
    ///     also the thread of this program that is waiting to read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void // socket.destroySoon()
    /// ```
    pub fn finish(&self) {
        // What:     `.shutdown(...)` closes the named directions; `std::net::Shutdown::Both` names both. `let _`
        //           discards the answer.
        // Why:      It fails only when the connection is over already, which is what is wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // socket.end();
        // ```
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }

    /// What:
    ///     The number of the process at the other end,
    ///     as the kernel recorded it when the connection was made:
    ///     for a client,
    ///     the process that listens on the address.
    ///     `i32` is a 32-bit signed number (not `u32` or `i64`),
    ///     which is what a process number is on Linux.
    /// Why:
    ///     The tests tell one server from another by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processOfTheOtherEnd(): number
    /// ```
    pub fn process_of_the_other_end(&self) -> io::Result<i32> {
        // What:     `rustix::net::sockopt::socket_peercred` asks for the credentials of the other end; `&self.0`
        //           lends the socket, and `?` returns at once when the kernel refuses. `.pid` is the process number
        //           in a type of its own, and `.as_raw_pid()` gives the plain number. `Ok(...)` is the success case.
        // Why:      The kernel records the number itself, so the other end cannot forge it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return getPeerCredentials(socket).pid; // no Node equivalent
        // ```
        return Ok(rustix::net::sockopt::socket_peercred(&self.0)?
            .pid
            .as_raw_pid());
    }

    /// What:
    ///     Whether the other end has closed its side without sending anything more.
    ///     `rustix::net::recv` with `RecvFlags::PEEK` and `RecvFlags::DONTWAIT` looks at the first byte
    ///     without taking it.
    /// Why:
    ///     A client that leaves while the server reads its file must not get a window later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasLeft(): boolean
    /// ```
    pub fn has_left(&self) -> io::Result<bool> {
        // What:     `[0u8; 1]` is a one-byte buffer; `recv` answers the buffer and the number of bytes.
        //           `PEEK` leaves the bytes in the socket and `DONTWAIT` returns at once when nothing is there.
        // Why:      Zero bytes on a stream socket is the other end's end, and anything else means it still talks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const [, count] = recv(fd, [0], MSG_PEEK | MSG_DONTWAIT); return count === 0; }
        // catch (error) { if (error.code === 'EAGAIN') return false; throw error; }
        // ```
        let mut buffer = [0u8; 1];
        // What:     `match` on the `Result` of `recv`: bytes seen or nothing there, or an error.
        // Why:      `WouldBlock` means the socket is quiet, not that the client left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (result) { case 0: return true; case 1: return false; case 'EAGAIN': return false; default: throw result; }
        // ```
        return match rustix::net::recv(
            &self.0,
            &mut buffer[..],
            rustix::net::RecvFlags::PEEK | rustix::net::RecvFlags::DONTWAIT,
        ) {
            // `Ok((_, 0))` is the success case with zero bytes: the stream ended.
            Ok((_, 0)) => Ok(true),
            // `Ok((_, _))` is any positive count: the other end still sent something.
            Ok((_, _)) => Ok(false),
            // `Err(rustix::io::Errno::WOULDBLOCK)` is the would-block error of a non-blocking read.
            Err(rustix::io::Errno::WOULDBLOCK) => Ok(false),
            // `.into()` converts the kernel error into the standard input and output error.
            Err(error) => Err(error.into()),
        };
    }

    /// What:
    ///     Makes a read that gets nothing for `limit` fail.
    ///     `std::time::Duration` is a span of time with its unit in the type.
    /// Why:
    ///     A test must not wait forever for a server that does not answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setReadLimit(limitMs: number): void
    /// ```
    pub fn set_read_limit(
        &self,
        limit: std::time::Duration,
    ) -> io::Result<()> {
        // `Some(limit)` is "there is a limit"; `None` would mean waiting without one.
        return self.0.set_read_timeout(Some(limit));
    }
}

/// What:
///     `impl Read for Connection` gives the type the standard reading methods.
/// Why:
///     The message reader takes anything that reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Connection implements Readable { }
/// ```
impl Read for Connection {
    /// Reads from the socket into `buffer` and answers how many bytes came.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        // What:     `&mut [u8]` lends a run of bytes to be written, and `usize` is a count the size of an address,
        //           the sibling of `u32` and `u64`, which the trait asks for.
        // Why:      The call is passed on to the socket.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.socket.read(buffer);
        // ```
        return self.0.read(buffer);
    }
}

/// The standard writing methods,
/// passed on to the socket.
impl Write for Connection {
    /// Writes some of `buffer` and answers how many bytes went.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        return self.0.write(buffer);
    }

    /// Sends what is buffered;
    /// a socket buffers nothing of its own.
    fn flush(&mut self) -> io::Result<()> {
        return self.0.flush();
    }
}

/// What:
///     Asks the kernel which user is at the other end of `stream` and compares with this program's user.
/// Why:
///     Any user of the machine can connect to an abstract name,
///     and can take a name before this user does.
///     Both sides check:
///     the server opens no window for another user,
///     and the client starts no program another user's server names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherEndIsThisUser(socket: Socket): boolean;
/// ```
fn other_end_is_this_user(stream: &UnixStream) -> io::Result<bool> {
    // What:     `rustix` is a library of safe calls into the kernel. `socket_peercred` asks for the credentials
    //           of the other end (the option the kernel calls `SO_PEERCRED`).
    // Why:      The kernel records them when the connection is made; the other side cannot forge them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const credentials = getPeerCredentials(socket); // no Node equivalent
    // ```
    let credentials = rustix::net::sockopt::socket_peercred(stream)?;
    // What:     `rustix::process::geteuid()` is the user this program acts as.
    // Why:      The kernel reports the other end's in the same sense.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return credentials.uid === process.geteuid();
    // ```
    return Ok(credentials.uid == rustix::process::geteuid());
}

/// What:
///     Connects to the server at `address`.
/// Why:
///     The client's side of the connection,
///     which refuses a server of another user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function connect(address: Address): Connection; // throws when nobody listens
/// ```
pub fn connect(address: &Address) -> io::Result<Connection> {
    // What:     `connect_addr` connects to an address value; `&address.0` lends the wrapped one.
    // Why:      An abstract name is no path, so the plain `connect` cannot take it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = createConnection(address.name);
    // ```
    let stream = UnixStream::connect_addr(&address.0)?;
    // What:     `!` before a value is "not". `Err(...)` is the failure case of `Result`.
    // Why:      See `other_end_is_this_user`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!otherEndIsThisUser(stream)) throw new Error('the server belongs to another user');
    // ```
    if !other_end_is_this_user(&stream)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the server on this address belongs to another user",
        ));
    }
    return Ok(Connection(stream));
}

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
    ///     A server of a newer build can take the name as soon as this returns.
    /// Gotcha:
    ///     The listener must be serving on another thread,
    ///     or this waits for good.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async stopAndWait(): Promise<void>
    /// ```
    pub fn stop_and_wait(&self) {
        // What:     `.get()` answers `Some` once the value is set; `.is_some()` asks whether it is.
        // Why:      A second request to stop finds the work done. Connecting then could reach a new server that
        //           has taken the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.isClosed) return;
        // ```
        if self.closed.get().is_some() {
            return;
        }
        // What:     `.store(true, Ordering::SeqCst)` sets the shared flag.
        // Why:      The accepting thread reads it after its next connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.asked.value = true;
        // ```
        self.asked.store(true, Ordering::SeqCst);
        // What:     A connection to the listener's own address, discarded at once.
        // Why:      It wakes the thread that is waiting for a connection. It fails when nobody listens any more,
        //           which is what is wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // createConnection(this.address.name).destroy();
        // ```
        let _ = UnixStream::connect_addr(&self.address.0);
        // `.wait()` blocks this thread until the value is set.
        self.closed.wait();
    }
}

/// What:
///     Binds the server's socket.
///     `io::Result<Option<Listener>>` is "a listener,
///     nothing because another program holds the address,
///     or a failure".
/// Why:
///     Binding is atomic,
///     so of two servers that start at once exactly one gets the address,
///     with no lock and no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listen(address: Address): Listener | undefined;
/// ```
pub fn listen(address: &Address) -> io::Result<Option<Listener>> {
    // What:     `match` picks a branch by the case of the `Result`: `Ok(socket)` on success, `Err(error)` with
    //           the failure. `if error.kind() == ...` narrows the second branch to one kind of failure.
    // Why:      "Address in use" means another server runs; any other failure is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { socket = createServer().listen(address.name); }
    // catch (error) { if (error.code === 'EADDRINUSE') return undefined; throw error; }
    // ```
    let socket = match UnixListener::bind_addr(&address.0) {
        Ok(socket) => socket,
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => return Ok(None),
        Err(error) => return Err(error),
    };
    // What:     `Arc::new(AtomicBool::new(false))` is a shared flag that starts unset, and `OnceLock::new()` a value
    //           not yet set. `address.clone()` copies the address into the record. `Some(...)` is "there is a
    //           value", one case of an `Option`.
    // Why:      The listener and its stop handle share them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { socket, stop: { asked: { value: false }, closed: Promise.withResolvers(), address } };
    // ```
    return Ok(Some(Listener {
        socket,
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
    ///     `self` without `&` takes the listener,
    ///     so it cannot be used afterwards;
    ///     `impl FnMut(Connection)` is any function or closure that takes a connection
    ///     and may change what it holds.
    /// Why:
    ///     One thread does the accepting from start to end,
    ///     and the name is free when it is done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async serve(handle: (connection: Connection) => void): Promise<void>
    /// ```
    pub fn serve(
        self,
        mut handle: impl FnMut(Connection),
    ) -> io::Result<()> {
        // What:     `loop` repeats until `break value`, and the whole loop then has that value.
        // Why:      The value says whether accepting ended on request or because it failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (;;) { const stream = await accept(); if (asked) break; handle(stream); }
        // ```
        let outcome = loop {
            // What:     `.accept()` blocks until somebody connects and answers the stream and the peer's address,
            //           a pair taken apart by `(stream, _)`.
            // Why:      A failure ends the accepting: trying again at once could fail again at once, for good.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stream = await once(server, 'connection');
            // ```
            let stream = match self.socket.accept() {
                Ok((stream, _)) => stream,
                Err(error) => break Err(error),
            };
            if self.stop.asked.load(Ordering::SeqCst) {
                break Ok(());
            }
            match other_end_is_this_user(&stream) {
                Ok(true) => handle(Connection(stream)),
                Ok(false) => write_line("refused a connection from another user"),
                // `format!` builds the line; `{error}` puts the failure's text into it.
                Err(error) => write_line(&format!(
                    "refused a connection whose user could not be read: {error}"
                )),
            }
        };
        // What:     `drop` frees a value now instead of at the end of the function; `.set(())` sets the shared
        //           value, with `()`, "no value".
        // Why:      The name is free before anybody waiting is told so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // server.close(); closed.resolve();
        // ```
        drop(self.socket);
        let _ = self.stop.closed.set(());
        return outcome;
    }
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "connection_between_client_and_server_on_linux_tests.rs"]
mod connection_between_client_and_server_on_linux_tests;
