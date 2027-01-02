//! One end of the connection between a client and its server on Unix,
//! and the client's side of connecting:
//! who is at the other end,
//! bounded open files passed across,
//! and an end noticed at once.

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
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
///     `Read` is the standard trait of anything bytes come from.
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
/// Borrow a raw file descriptor number.
/// What:
///     `AsRawFd` gives the number behind a file on macOS's calls.
/// Why:
///     macOS's peer check and descriptor flags take the raw number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number from `fs.openSync`.
/// ```
#[cfg(target_os = "macos")]
use std::os::fd::AsRawFd;
/// A borrowed open file descriptor.
/// What:
///     `BorrowedFd` is a borrowed handle to an open file,
/// not closed when dropped.
/// Why:
///     The caller keeps ownership of the files it sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number from `fs.openSync`.
/// ```
use std::os::fd::BorrowedFd;
/// An owned open file descriptor.
/// What:
///     `OwnedFd` closes the file when dropped.
/// Why:
///     The receiver gets its own handle to the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number.
/// ```
use std::os::fd::OwnedFd;
/// Make an abstract socket address on Linux.
/// What:
///     `SocketAddrExt` adds `from_abstract_name` to the standard Unix socket address.
/// Why:
///     Waking a listener through a Linux abstract name needs that address shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
#[cfg(target_os = "linux")]
use std::os::linux::net::SocketAddrExt;
/// One end of a connection.
/// What:
///     `UnixStream` is a connection over a socket on this machine.
/// Why:
///     The client and the server talk over one.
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
///     A caller bounds how long a connect may take.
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
///     Connecting takes the platform's address shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bind } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::{
    Address,
    Bind,
};

/// What:
///     The most open files one call passes across.
///     The sibling of `MAX_MESSAGE_BYTES`:
///     this bounds descriptors,
///     that bounds message bytes.
/// Why:
///     The receiving buffer is fixed,
///     so an endless list of descriptors cannot overrun it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_OPEN_FILES = 64;
/// ```
const MAX_OPEN_FILES: usize = 64;

/// What:
///     One end of a conversation between the client and the server.
///     The wrapped `UnixStream` is not reachable from other files.
/// Why:
///     Other files read,
///     write and pass files over it and know nothing else about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Connection = Duplex;
/// ```
pub struct Connection(
    /// The socket's end.
    pub(crate) UnixStream,
);

/// The steps on a connection besides reading and writing.
impl Connection {
    /// What:
    ///     A second handle on the same connection.
    /// Why:
    ///     One thread reads while another writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clone(): Connection
    /// ```
    pub fn try_clone(&self) -> io::Result<Self> {
        // `self.0` is the wrapped socket; `try_clone` duplicates the handle and `Self(...)` wraps it.
        return Ok(Self(self.0.try_clone()?));
    }

    /// What:
    ///     Ends both directions of the conversation,
    ///     after what was written reaches the other end.
    /// Why:
    ///     Both ends see the end of the stream,
    ///     also the thread waiting to read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void // socket.destroySoon()
    /// ```
    pub fn finish(&self) {
        // `.shutdown(...)` closes both directions; `let _` discards the answer, which fails only when already over.
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }

    /// What:
    ///     The number of the process at the other end as the kernel recorded it.
    ///     `i32` is a 32-bit signed number,
    ///     the sibling of `u32` and `i64`.
    /// Why:
    ///     The tests tell one server from another by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processOfTheOtherEnd(): number
    /// ```
    pub fn process_of_the_other_end(&self) -> io::Result<i32> {
        // On Linux the kernel's peer credentials carry the process number.
        #[cfg(target_os = "linux")]
        {
            return Ok(rustix::net::sockopt::socket_peercred(&self.0)?
                .pid
                .as_raw_pid());
        }
        // On macOS the local peer's process number is its own socket option.
        #[cfg(target_os = "macos")]
        {
            // `pid` is filled by the kernel; `length` says how many bytes of it it may write.
            let mut pid: libc::pid_t = 0;
            let mut length: libc::socklen_t = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
            // SAFETY: the descriptor is this live connection and `pid` is writable for `length` bytes.
            let read = unsafe {
                libc::getsockopt(
                    self.0.as_raw_fd(),
                    libc::SOL_LOCAL,
                    libc::LOCAL_PEERPID,
                    std::ptr::from_mut(&mut pid).cast(),
                    &mut length,
                )
            };
            if read != 0 {
                return Err(io::Error::last_os_error());
            }
            return Ok(pid);
        }
    }

    /// What:
    ///     Whether the other end has closed its side without sending anything more.
    /// Why:
    ///     A client that leaves while the server reads its file must not get a window later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasLeft(): boolean
    /// ```
    pub fn has_left(&self) -> io::Result<bool> {
        // `[0u8; 1]` is a one-byte buffer; `PEEK` leaves bytes and `DONTWAIT` returns when nothing is there.
        let mut buffer = [0u8; 1];
        return match rustix::net::recv(
            &self.0,
            &mut buffer[..],
            rustix::net::RecvFlags::PEEK | rustix::net::RecvFlags::DONTWAIT,
        ) {
            // Zero bytes on a stream socket is the other end's end.
            Ok((_, 0)) => Ok(true),
            // Anything else means the other end still talks.
            Ok((_, _)) => Ok(false),
            // Would-block means the socket is quiet, not that the client left.
            Err(rustix::io::Errno::WOULDBLOCK) => Ok(false),
            // `.into()` converts the kernel error into the standard error.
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
        // `Some(limit)` is "there is a limit"; `None` would wait without one.
        return self.0.set_read_timeout(Some(limit));
    }

    /// What:
    ///     Passes copies of the open files `files` to the other end in one message.
    ///     `&[BorrowedFd]` lends the caller's handles;
    ///     it keeps them open.
    /// Why:
    ///     The server writes to the terminal and the files the client already opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sendOpenFiles(files: number[]): void
    /// ```
    pub fn send_open_files(
        &self,
        files: &[BorrowedFd<'_>],
    ) -> io::Result<()> {
        if files.len() > MAX_OPEN_FILES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "too many open files to pass",
            ));
        }
        // `cmsg_space!` sizes the control buffer; each slot starts unset.
        let mut space =
            [std::mem::MaybeUninit::<u8>::uninit(); rustix::cmsg_space!(ScmRights(MAX_OPEN_FILES))];
        // `SendAncillaryBuffer::new` views the space; `.push` adds the descriptors, refusing when it does not fit.
        let mut control = rustix::net::SendAncillaryBuffer::new(&mut space);
        if !control.push(rustix::net::SendAncillaryMessage::ScmRights(files)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "too many open files to pass",
            ));
        }
        // A descriptor must ride with at least one data byte; the byte itself carries no meaning.
        let marker: [u8; 1] = *b"f";
        // `IoSlice` views the marker; `sendmsg` sends it with the control buffer.
        let sent = rustix::net::sendmsg(
            &self.0,
            &[std::io::IoSlice::new(&marker)],
            &mut control,
            rustix::net::SendFlags::empty(),
        )?;
        if sent != marker.len() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "the open files were not sent whole",
            ));
        }
        return Ok(());
    }

    /// What:
    ///     Receives the open files the other end passed,
    ///     as handles this side owns.
    /// Why:
    ///     The server writes into the file the client opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveOpenFiles(): number[]
    /// ```
    pub fn receive_open_files(&self) -> io::Result<Vec<OwnedFd>> {
        // `cmsg_space!` sizes the control buffer for the most files one call may pass; each slot starts unset.
        let mut space =
            [std::mem::MaybeUninit::<u8>::uninit(); rustix::cmsg_space!(ScmRights(MAX_OPEN_FILES))];
        // `RecvAncillaryBuffer::new` views the space for the kernel to fill.
        let mut control = rustix::net::RecvAncillaryBuffer::new(&mut space);
        // The marker byte is received with its descriptors.
        let mut marker = [0u8; 1];
        // On Linux `MSG_CMSG_CLOEXEC` closes the received handles at exec; macOS has no such flag here.
        #[cfg(target_os = "linux")]
        let flags = rustix::net::RecvFlags::CMSG_CLOEXEC;
        #[cfg(target_os = "macos")]
        let flags = rustix::net::RecvFlags::empty();
        // `recvmsg` receives the byte and fills `control` with the descriptors.
        let received = rustix::net::recvmsg(
            &self.0,
            &mut [std::io::IoSliceMut::new(&mut marker)],
            &mut control,
            flags,
        )?;
        if received.bytes == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the connection ended before the open files came",
            ));
        }
        // `.drain()` walks the control messages; each `ScmRights` holds received descriptors.
        let mut files: Vec<OwnedFd> = Vec::new();
        for message in control.drain() {
            // Other control messages are not expected here and ignored.
            if let rustix::net::RecvAncillaryMessage::ScmRights(received_files) = message {
                files.extend(received_files);
            }
        }
        #[cfg(target_os = "macos")]
        for file in &files {
            // SAFETY: `file` is this open descriptor; setting its close-on-exec flag changes no bytes.
            let _ = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
        }
        return Ok(files);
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
        // `&mut [u8]` lends a run of bytes to be written; the call passes it to the socket.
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
///     Whether `uid` is the user this process acts as.
/// Why:
///     The kernel reports the peer's user number;
///     one comparison decides refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isThisUser = (uid: number) => uid === process.geteuid();
/// ```
fn is_this_user(uid: rustix::process::RawUid) -> bool {
    return uid == rustix::process::geteuid().as_raw();
}

/// What:
///     Asks the kernel which user is at the other end of `stream` and compares it with this process's user.
/// Why:
///     Any user of the machine can connect to the address;
///     both sides check so the server opens nothing for another user and the client runs nothing another user names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherEndIsThisUser(socket: Socket): boolean;
/// ```
pub(crate) fn other_end_is_this_user(stream: &UnixStream) -> io::Result<bool> {
    // On Linux `SO_PEERCRED` records the user when the connection is made.
    #[cfg(target_os = "linux")]
    let uid = {
        let credentials = rustix::net::sockopt::socket_peercred(stream)?;
        credentials.uid.as_raw()
    };
    // On macOS `getpeereid` asks the local peer the same.
    #[cfg(target_os = "macos")]
    let uid = {
        // `peer_uid` and `peer_gid` are filled by the kernel from the peer's credentials.
        let mut peer_uid: libc::uid_t = 0;
        let mut peer_gid: libc::gid_t = 0;
        // SAFETY: the descriptor is this live connection and both pointers are writable.
        let read = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut peer_uid, &mut peer_gid) };
        if read != 0 {
            return Err(io::Error::last_os_error());
        }
        peer_uid
    };
    // The kernel reports the peer's user in the same sense `geteuid()` reports this process's.
    return Ok(is_this_user(uid));
}

/// What:
///     Connects to the server at `address`,
///     waiting no longer than `within`.
/// Why:
///     The client's side of the connection,
///     which refuses a server of another user,
///     and gives up when a full queue accepts nothing within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function connect(address: Address, within: number): Connection; // throws when nobody listens
/// ```
pub fn connect(
    address: &Address,
    within: Duration,
) -> io::Result<Connection> {
    // `connect_within` does the bounded connect; `?` returns its failure at once.
    let stream = connect_within(address, within)?;
    // `!` is "not"; `Err(...)` is the failure case of `Result`.
    if !other_end_is_this_user(&stream)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the server on this address belongs to another user",
        ));
    }
    return Ok(Connection(stream));
}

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
fn connect_within(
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

/// What:
///     Connects without the user check,
///     to wake the accepting thread.
/// Why:
///     The listener must be woken by a connection that does not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectRaw(address: Address): void
/// ```
pub(crate) fn connect_raw(address: &Address) -> io::Result<UnixStream> {
    return match &address.0 {
        #[cfg(target_os = "linux")]
        // `from_abstract_name` turns the name text into the standard abstract address.
        Bind::Abstract(name) => {
            let socket_address =
                std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())?;
            Ok(UnixStream::connect_addr(&socket_address)?)
        }
        Bind::Path(path) => Ok(UnixStream::connect(path)?),
    };
}

/// The tests of the connection stand beside it.
#[cfg(test)]
#[path = "connection_tests.rs"]
mod connection_tests;
