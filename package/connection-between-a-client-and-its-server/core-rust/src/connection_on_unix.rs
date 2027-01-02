//! The connection between a client and its server on Linux and macOS.
//!
//! On Linux it is an abstract Unix socket:
//! a name the kernel holds and no file,
//! so nothing stays behind when a process dies.
//! On macOS it is a socket file in a private folder of the account,
//! replacing the file of a dead server the way the Git program does.
//!
//! Everything about the connection stands here:
//! its address,
//! listening,
//! accepting,
//! connecting,
//! which user is on the other end,
//! and passing open files across.

/// The standard library's input and output.
/// What:
///     The module `std::io`,
/// brought in under its own name `io`;
///     `io::Result` is "a value,
/// or why reading or writing failed".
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
/// The operating system's text as bytes.
/// What:
///     `OsStrExt` gives the bytes of a path.
/// Why:
///     The address is made from the bytes of the account's folder and the program's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStrExt;
/// The address of a Unix socket.
/// What:
///     `SocketAddr` here is the address of a socket on this machine.
/// Why:
///     On Linux the abstract name is such an address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `type Address = string`.
/// ```
#[cfg(target_os = "linux")]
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
///     `Path` is a path someone else owns.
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
///     `PathBuf` is a path this value owns.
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
///     `Arc` is a counted reference,
/// freed when the last clone goes.
/// Why:
///     The thread that stops accepting and the accepting thread share the stop flag and its signal.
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

/// The one-call form of the fingerprint.
/// What:
///     `Digest` gives `Sha256` its `digest` function.
/// Why:
///     The whole input is at hand,
/// so one call does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex');
/// ```
use sha2::Digest;
/// A fingerprint of bytes.
/// What:
///     `Sha256` turns bytes into 32 bytes that differ for different input.
/// Why:
///     A program's name and the account's folder are turned into a short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::Sha256;
/// A borrowed open file descriptor.
/// What:
///     `BorrowedFd` is a borrowed handle to an open file,
/// which is not closed when dropped.
///     Its sibling `OwnedFd` closes the file when dropped.
/// Why:
///     The caller keeps ownership of the file it sends.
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
/// Make an abstract socket address.
/// What:
///     `SocketAddrExt` gives the Linux address `from_abstract_name`.
/// Why:
///     The server's address on Linux is such a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node an abstract name is a path that starts with a zero byte: `\0name`.
/// ```
#[cfg(target_os = "linux")]
use std::os::linux::net::SocketAddrExt;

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
///     The start of a socket's readable part.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     It separates a connection's socket from any other program's.
///     The fingerprint keeps the name under the Linux limit of 107 bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_START = 'monochromatic-';
/// ```
const NAME_START: &str = "monochromatic-";

/// What:
///     The most open files one call passes across.
///     The sibling of `MAX_MESSAGE_BYTES`:
///     this bounds file descriptors,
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
///     Where the server listens and the client connects.
///     `struct` wraps the platform's address in a type of its own,
///     whose inside other files cannot reach.
/// Why:
///     Other files hold and pass an address without knowing what it is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Address = { readonly name: string };
/// ```
#[derive(Clone)]
pub struct Address(
    /// The platform's address:
    /// an abstract name on Linux,
    /// a file path on macOS.
    Bind,
);

/// What:
///     The platform's own address.
///     The Linux variant wraps a kernel abstract name;
///     the macOS variant wraps a path.
/// Why:
///     Each system's socket call takes its own shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bind = { kind: 'abstract', addr: SocketAddr } | { kind: 'path', path: string };
/// ```
#[derive(Clone)]
enum Bind {
    /// Linux's kernel-held abstract name.
    #[cfg(target_os = "linux")]
    Abstract(SocketAddr),
    /// macOS's socket file path.
    #[cfg(target_os = "macos")]
    Path(PathBuf),
}

/// What:
///     A short hexadecimal fingerprint of `program_name` and `folder`.
/// Why:
///     A program and the account's folder make one address,
///     and different programs or accounts never meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fingerprint = (program: string, folder: string) =>
///   createHash('sha256').update(`${program}\0${folder}`).digest('hex');
/// ```
fn fingerprint(
    program_name: &str,
    folder: &Path,
) -> String {
    // `Sha256::new()` starts a running fingerprint; `.update` feeds it bytes in order.
    let mut hasher = Sha256::new();
    hasher.update(program_name.as_bytes());
    hasher.update([0]);
    hasher.update(folder.as_os_str().as_bytes());
    // `.finalize()` answers the 32 bytes; each is written as two hexadecimal digits.
    let digest = hasher.finalize();
    let mut text = String::new();
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    return text;
}

/// What:
///     The address of `program_name`'s server in `folder`.
///     `&Path` is a path lent to read.
/// Why:
///     The caller names the program and the account's private folder;
///     both sides build the same address from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_for(programName: string, folder: string): Address;
/// ```
pub fn address_for(
    program_name: &str,
    folder: &Path,
) -> io::Result<Address> {
    // What: `.as_os_str().as_bytes()` views the path as bytes before it is folded into the fingerprint.
    // Why:  A path need not be UTF-8.
    let hash = fingerprint(program_name, folder);
    // What: On Linux the whole name goes into an abstract address; `?` returns at once when it fails.
    // Why:  The name lives in the kernel and leaves no file.
    #[cfg(target_os = "linux")]
    {
        // What: `let mut name = ... .to_owned()` copies the fixed start into text that can grow.
        // Why:  The fingerprint is appended to it.
        let mut name: String = NAME_START.to_owned();
        name.push_str(&hash);
        // What: `SocketAddr::from_abstract_name` builds a name that is no file; `Ok(...)` wraps the success.
        // Why:  This is the address.
        return Ok(Address(Bind::Abstract(SocketAddr::from_abstract_name(
            name.as_bytes(),
        )?)));
    }
    // What: On macOS the name is a file in the folder; the first half of the fingerprint keeps the path short.
    // Why:  A socket path has a small byte limit.
    #[cfg(target_os = "macos")]
    {
        // `.get(..32)` is the first 32 hexadecimal digits; `.unwrap_or(&hash)` keeps the whole text if shorter.
        let short = hash.get(..32).unwrap_or(&hash);
        // `folder.join(...)` appends the socket file's name; `Ok(...)` wraps the success.
        return Ok(Address(Bind::Path(folder.join(format!("m-{short}.sock")))));
    }
}

/// What:
///     The folder the login keeps its private temporary files in,
///     read from `XDG_RUNTIME_DIR`.
///     `io::Result<PathBuf>` is "the path,
///     or why there is none".
/// Why:
///     The address is made from it,
///     and so is the path of a display named without its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runtimeFolder(): string; // throws when there is none
/// ```
pub fn runtime_folder() -> io::Result<PathBuf> {
    // What: `std::env::var_os` reads one variable as "a value or nothing"; `.map(PathBuf::from)` turns it into a
    //       path and `.filter(|folder| ...)` keeps only a full path.
    // Why:  A relative folder would name a different place in every current folder.
    let named = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|folder| return folder.is_absolute());
    // What: On Linux the variable is the folder; `.ok_or_else` turns "nothing" into the failure that says which.
    // Why:  Without it there is no address.
    #[cfg(target_os = "linux")]
    {
        return named.ok_or_else(|| {
            return io::Error::new(
                io::ErrorKind::NotFound,
                "XDG_RUNTIME_DIR is not set to a full path",
            );
        });
    }
    // What: On macOS a login usually has no such variable, so a private folder under its home takes its place,
    //       made readable by its owner alone (`0o700`).
    // Why:  A socket file must stand in a folder only this account can enter.
    #[cfg(target_os = "macos")]
    {
        if let Some(folder) = named {
            return Ok(folder);
        }
        // `HOME` is the account's home folder.
        let home = std::env::var_os("HOME").map(PathBuf::from).ok_or_else(|| {
            return io::Error::new(
                io::ErrorKind::NotFound,
                "neither XDG_RUNTIME_DIR nor HOME is set",
            );
        })?;
        // `.join(...)` names the private folder inside the home folder.
        let folder = home.join("Library/Caches/monochromatic-connection");
        // `DirBuilder` makes a folder; `.recursive(true)` accepts one already there and `.mode(0o700)` closes it to
        // other accounts before `.create(&folder)?` makes it.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        return Ok(folder);
    }
}

/// What:
///     The address of `program_name`'s server for this login.
/// Why:
///     The server and the client ask for it without naming what it is made from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_of_this_login(programName: string): Address;
/// ```
pub fn address_of_this_login(program_name: &str) -> io::Result<Address> {
    // `&runtime_folder()?` lends the folder and returns at once when there is none.
    return address_for(program_name, &runtime_folder()?);
}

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
    UnixStream,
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
            use std::os::fd::AsRawFd;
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
        // `rustix::cmsg_space!` sizes the control buffer for the most descriptors one call may pass; each slot
        // starts unset.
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
        {
            use std::os::fd::AsRawFd;
            for file in &files {
                // SAFETY: `file` is this open descriptor; setting its close-on-exec flag changes no bytes.
                let _ = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };
            }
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
fn other_end_is_this_user(stream: &UnixStream) -> io::Result<bool> {
    // On Linux `SO_PEERCRED` records the user when the connection is made.
    #[cfg(target_os = "linux")]
    let uid = {
        let credentials = rustix::net::sockopt::socket_peercred(stream)?;
        credentials.uid.as_raw()
    };
    // On macOS `getpeereid` asks the local peer the same.
    #[cfg(target_os = "macos")]
    let uid = {
        use std::os::fd::AsRawFd;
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
    // Each system's bind takes its own address shape.
    let stream = match &address.0 {
        #[cfg(target_os = "linux")]
        Bind::Abstract(socket) => UnixStream::connect_addr(socket)?,
        #[cfg(target_os = "macos")]
        Bind::Path(path) => UnixStream::connect(path)?,
    };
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
///     Connects without the user check,
///     to wake the accepting thread.
/// Why:
///     The listener must be woken by a connection that does not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectRaw(address: Address): void
/// ```
fn connect_raw(address: &Address) -> io::Result<UnixStream> {
    return match &address.0 {
        #[cfg(target_os = "linux")]
        Bind::Abstract(socket) => Ok(UnixStream::connect_addr(socket)?),
        #[cfg(target_os = "macos")]
        Bind::Path(path) => Ok(UnixStream::connect(path)?),
    };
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
        let _ = connect_raw(&self.address);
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Claim = { path: string }; // removed on drop
/// ```
#[cfg(target_os = "macos")]
struct TakeoverClaim(
    /// The lock file this claim made;
    /// the file is removed when the claim drops.
    PathBuf,
);

/// Releases the claim when it goes out of scope.
#[cfg(target_os = "macos")]
impl Drop for TakeoverClaim {
    fn drop(&mut self) {
        // The lock file's path is removed; a failure leaves an old lock a later claim ignores by age.
        let _ = std::fs::remove_file(&self.0);
    }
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
#[cfg(target_os = "macos")]
fn bind_path(path: &Path) -> io::Result<Option<UnixListener>> {
    use std::os::unix::fs::FileTypeExt;
    // First try the plain bind; a free path returns at once.
    let listener = match UnixListener::bind(path) {
        Ok(listener) => return Ok(Some(listener)),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => error,
        Err(error) => return Err(error),
    };
    // What: Another process taking the address over owns a lock file beside it; this one leaves it alone.
    // Why:  Unlinking now would remove the socket the other process is binding.
    let lock_path = path.with_extension("sock.taking-over");
    let claim = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock_path)
    {
        Ok(file) => {
            drop(file);
            TakeoverClaim(lock_path)
        }
        // An existing lock means another process is taking over now.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(None),
        Err(error) => return Err(error),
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
        Bind::Abstract(address_name) => match UnixListener::bind_addr(address_name) {
            Ok(bound) => bound,
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => return Ok(None),
            Err(error) => return Err(error),
        },
        #[cfg(target_os = "macos")]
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
    /// Why:
    ///     One thread accepts from start to end,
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
                Ok(true) => handle(Connection(stream)),
                Ok(false) => write_line("refused a connection from another user"),
                // `format!` builds the line; `{error}` puts the failure's text into it.
                Err(error) => write_line(&format!(
                    "refused a connection whose user could not be read: {error}"
                )),
            }
        };
        // `drop` frees the socket now; `.set(())` tells whoever waits that it is closed.
        drop(self.socket);
        #[cfg(target_os = "macos")]
        if let Bind::Path(path) = &self.stop.address.0 {
            // A path socket leaves its file behind on close, so the server removes its own.
            let _ = std::fs::remove_file(path);
        }
        let _ = self.stop.closed.set(());
        return outcome;
    }
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "connection_tests.rs"]
mod connection_tests;
