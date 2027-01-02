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
/// A value several handles may share.
/// What:
///     `Arc` counts the handles that hold one value and frees it after the last goes.
///     Its siblings are `Rc` (one thread only) and `Box` (one owner).
/// Why:
///     Two threads of one connection share its single open file,
///     so a second handle takes no second descriptor from a full file table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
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
///     The one field the server sends to say it has taken a connection.
///     Its siblings say the server is full or is ending.
/// Why:
///     `connect` returns only after hearing this field,
///     so a client is never told it is served by a server that has not taken its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_ANSWER_SERVED = 'served';
/// ```
pub(crate) const CONNECTION_ANSWER_SERVED: &[u8] = b"served";

/// What:
///     The one field the server sends to say every handler place is taken.
/// Why:
///     `connect` turns it into an error a caller can tell apart from a refused connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_ANSWER_FULL = 'full';
/// ```
pub(crate) const CONNECTION_ANSWER_FULL: &[u8] = b"full";

/// What:
///     The one field the server sends to say it is ending and takes no new work.
/// Why:
///     A connection already accepted when the stop was asked learns why it is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_ANSWER_ENDING = 'ending';
/// ```
pub(crate) const CONNECTION_ANSWER_ENDING: &[u8] = b"ending";

/// What:
///     One end of a conversation between the client and the server.
///     The wrapped shared `UnixStream` is not reachable from other files.
/// Why:
///     Other files read,
///     write and pass files over it and know nothing else about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Connection = Duplex;
/// ```
pub struct Connection(
    /// The socket's end,
    /// shared by every handle of this connection.
    pub(crate) Arc<UnixStream>,
);

/// The steps on a connection besides reading and writing.
impl Connection {
    /// What:
    ///     A second handle on the same connection,
    ///     sharing its one open file.
    /// Why:
    ///     One thread reads while another writes,
    ///     and a full file table must not need a second descriptor for the same client.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// anotherHandle(): Connection
    /// ```
    pub fn another_handle(&self) -> io::Result<Self> {
        // `Arc::clone` copies the shared reference and opens no second file.
        // `Ok(...)` keeps the same answer shape as the unbuilt Windows stub.
        return Ok(Self(Arc::clone(&self.0)));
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
            return Ok(rustix::net::sockopt::socket_peercred(&*self.0)?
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
                    (&*self.0).as_raw_fd(),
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
            &*self.0,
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
            &*self.0,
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
            &*self.0,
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
        // `&mut [u8]` lends a run of bytes to be written; another handle lends the one shared socket.
        let mut socket: &UnixStream = &self.0;
        return socket.read(buffer);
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
        // Another handle lends the one shared socket to write on.
        let mut socket: &UnixStream = &self.0;
        return socket.write(buffer);
    }

    /// Sends what is buffered;
    /// a socket buffers nothing of its own.
    fn flush(&mut self) -> io::Result<()> {
        // Another handle lends the one shared socket to flush.
        let mut socket: &UnixStream = &self.0;
        return socket.flush();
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
///     The failure for a server that closed before it answered a connection.
/// Why:
///     A client that arrived while the server ended learns the same from a refused connect and from a closed answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endedBeforeAnswer = () => Object.assign(new Error('the server ended before it answered the connection'), { kind: 'ConnectionRefused' });
/// ```
fn ended_before_answer() -> io::Error {
    // `io::Error::new` keeps the refused kind and builds words for the caller.
    return io::Error::new(
        io::ErrorKind::ConnectionRefused,
        "the server ended before it answered the connection",
    );
}

/// What:
///     Connects to the server at `address`,
///     waiting no longer than `within` for the server's answer.
/// Why:
///     The client's side of the connection,
///     which refuses a server of another user,
///     gives up when a full queue accepts nothing within the bound,
///     and tells a full server (`ErrorKind::WouldBlock`) from one that refuses or ends
///     (`ErrorKind::ConnectionRefused`) from one that answered nothing (`ErrorKind::TimedOut`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function connect(address: Address, within: number): Connection; // throws a full, refused or timed-out error
/// ```
pub fn connect(
    address: &Address,
    within: Duration,
) -> io::Result<Connection> {
    // `Instant::now()` marks the start so the whole wait, connect and answer, stays within the bound.
    let began = std::time::Instant::now();
    // `connect_within` does the bounded connect; a path gone means the same refusal as a closed socket.
    let stream =
        match crate::connection_connect_within_a_bound_on_unix::connect_within(address, within) {
            Ok(stream) => stream,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(io::Error::new(io::ErrorKind::ConnectionRefused, error));
            }
            Err(error) => return Err(error),
        };
    // `!` is "not"; `Err(...)` is the failure case of `Result`.
    if !other_end_is_this_user(&stream)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the server on this address belongs to another user",
        ));
    }
    // `.saturating_sub` answers what is left of the bound, or zero.
    let left: Duration = within.saturating_sub(began.elapsed());
    if left.is_zero() {
        return Err(
            crate::connection_connect_within_a_bound_on_unix::timed_out_without_answer(
                address, within,
            ),
        );
    }
    // `Arc::new(stream)` shares the connected socket among every handle of this connection.
    let mut connection = Connection(Arc::new(stream));
    // `.set_read_timeout(Some(left))` bounds the wait for the server's one-message answer.
    connection.set_read_limit(left)?;
    // `read_message` reads that answer; the timeout below turns a wait that ran out into its own failure.
    let answer = crate::messages::read_message(&mut connection);
    // `.set_read_timeout(None)` takes the bound away again so later reads wait as the caller asks.
    connection.0.set_read_timeout(None)?;
    // `match` on the read separates a message, an end and a bound that ran out.
    let fields = match answer {
        Ok(Some(fields)) => fields,
        Ok(None) => return Err(ended_before_answer()),
        Err(error)
            if error.kind() == io::ErrorKind::WouldBlock
                || error.kind() == io::ErrorKind::TimedOut =>
        {
            return Err(
                crate::connection_connect_within_a_bound_on_unix::timed_out_without_answer(
                    address, within,
                ),
            );
        }
        Err(error)
            if error.kind() == io::ErrorKind::UnexpectedEof
                || error.kind() == io::ErrorKind::ConnectionReset =>
        {
            return Err(ended_before_answer());
        }
        Err(error) => return Err(error),
    };
    // `as_slice()` views the fields; one field is the server's whole answer.
    match fields.as_slice() {
        [said] if said.as_slice() == CONNECTION_ANSWER_SERVED => {}
        [said] if said.as_slice() == CONNECTION_ANSWER_FULL => {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "the server is full",
            ));
        }
        [said] if said.as_slice() == CONNECTION_ANSWER_ENDING => {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionRefused,
                "the server is ending",
            ));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server's answer to the connection was not understood",
            ));
        }
    }
    return Ok(connection);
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
        #[cfg(any(target_os = "macos", test))]
        Bind::Path(path) => Ok(UnixStream::connect(path)?),
    };
}

/// The tests of the connection stand beside it.
#[cfg(test)]
#[path = "connection_tests.rs"]
mod connection_tests;
