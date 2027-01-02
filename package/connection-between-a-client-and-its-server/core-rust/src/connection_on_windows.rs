//! The connection between a client and its server on Windows.
//!
//! Not built yet:
//! the named pipe that will take the Unix socket's place is open work.
//! Every call answers with that sentence so a program that reaches this crate still compiles on Windows.

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Every call here answers one.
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
/// A borrowed handle to an open file.
/// What:
///     `BorrowedHandle` is a borrowed Windows handle that is not closed when dropped.
/// Why:
///     The Unix call takes a borrowed descriptor in the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number.
/// ```
use std::os::windows::io::BorrowedHandle;
/// An owned handle to an open file.
/// What:
///     `OwnedHandle` closes the file when dropped.
/// Why:
///     The receiver would own the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number.
/// ```
use std::os::windows::io::OwnedHandle;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The address takes the account's folder like the Unix one.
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
///     The runtime folder is read from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     The sentence every call answers with on Windows.
/// Why:
///     A program knows at once what is missing instead of guessing a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_BUILT = 'the connection between a client and its server is not built yet on Windows';
/// ```
fn not_built() -> io::Error {
    // `Unsupported` marks a call this build does not offer.
    return io::Error::new(
        io::ErrorKind::Unsupported,
        "the connection between a client and its server is not built yet on Windows",
    );
}

/// What:
///     Where the server would listen and the client would connect.
/// Why:
///     Other files hold and pass an address without knowing what it is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Address = Record<string, never>;
/// ```
#[derive(Clone)]
pub struct Address;

/// What:
///     The address of `program_name`'s server in `folder`.
/// Why:
///     Programs build an address before they meet the missing pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_for(programName: string, folder: string): Address;
/// ```
pub fn address_for(
    _program_name: &str,
    _folder: &Path,
) -> io::Result<Address> {
    return Ok(Address);
}

/// What:
///     The folder the login keeps its private temporary files in.
/// Why:
///     Programs read it before building the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runtimeFolder(): string;
/// ```
pub fn runtime_folder() -> io::Result<PathBuf> {
    // `var_os` reads one variable as "a value or nothing"; `.map(PathBuf::from)` turns it into a path.
    let folder = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|folder| return folder.is_absolute());
    // `.ok_or_else` turns "nothing" into the failure.
    return folder.ok_or_else(|| {
        return io::Error::new(
            io::ErrorKind::NotFound,
            "XDG_RUNTIME_DIR is not set to a full path",
        );
    });
}

/// What:
///     The address of `program_name`'s server for this login.
/// Why:
///     The client asks for it before connecting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function address_of_this_login(programName: string): Address;
/// ```
pub fn address_of_this_login(program_name: &str) -> io::Result<Address> {
    return address_for(program_name, &runtime_folder()?);
}

/// What:
///     One end of a conversation between the client and the server.
/// Why:
///     Programs read and write messages over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Connection = Duplex;
/// ```
pub struct Connection;

/// The steps on a connection besides reading and writing.
impl Connection {
    /// What:
    ///     A second handle on the same connection,
    ///     which Windows does not offer yet.
    /// Why:
    ///     The caller finds the sentence instead of a missing symbol.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// anotherHandle(): Connection
    /// ```
    pub fn another_handle(&self) -> io::Result<Self> {
        return Err(not_built());
    }

    /// What:
    ///     Ends both directions of the conversation.
    /// Why:
    ///     The message loops call it when they end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void
    /// ```
    pub fn finish(&self) {}

    /// What:
    ///     The number of the process at the other end.
    /// Why:
    ///     A test tells servers apart by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// processOfTheOtherEnd(): number
    /// ```
    pub fn process_of_the_other_end(&self) -> io::Result<i32> {
        return Err(not_built());
    }

    /// What:
    ///     Whether the other end has closed its side.
    /// Why:
    ///     The server checks it before opening a window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasLeft(): boolean
    /// ```
    pub fn has_left(&self) -> io::Result<bool> {
        return Err(not_built());
    }

    /// What:
    ///     Makes a read that gets nothing for `limit` fail.
    /// Why:
    ///     A test must not wait forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setReadLimit(limitMs: number): void
    /// ```
    pub fn set_read_limit(
        &self,
        _limit: std::time::Duration,
    ) -> io::Result<()> {
        return Err(not_built());
    }

    /// What:
    ///     Passes the open files `files` to the other end.
    /// Why:
    ///     The server will write into the files the client opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sendOpenFiles(files: number[]): void
    /// ```
    pub fn send_open_files(
        &self,
        _files: &[BorrowedHandle<'_>],
    ) -> io::Result<()> {
        return Err(not_built());
    }

    /// What:
    ///     Receives the open files the other end passed.
    /// Why:
    ///     The server writes into them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiveOpenFiles(): number[]
    /// ```
    pub fn receive_open_files(&self) -> io::Result<Vec<OwnedHandle>> {
        return Err(not_built());
    }
}

/// The standard reading methods,
/// which Windows does not offer yet.
impl Read for Connection {
    /// Reads from the connection into `buffer`.
    fn read(
        &mut self,
        _buffer: &mut [u8],
    ) -> io::Result<usize> {
        return Err(not_built());
    }
}

/// The standard writing methods,
/// which Windows does not offer yet.
impl Write for Connection {
    /// Writes some of `buffer`.
    fn write(
        &mut self,
        _buffer: &[u8],
    ) -> io::Result<usize> {
        return Err(not_built());
    }

    /// Sends what is buffered.
    fn flush(&mut self) -> io::Result<()> {
        return Err(not_built());
    }
}

/// What:
///     Connects to the server at `address`,
///     waiting no longer than `within`.
/// Why:
///     The client's side of the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function connect(address: Address, within: number): Connection;
/// ```
pub fn connect(
    _address: &Address,
    _within: std::time::Duration,
) -> io::Result<Connection> {
    return Err(not_built());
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
pub struct Listener;

/// What:
///     Runs one accepted connection and,
///     when asked,
///     ends the client that has said nothing longest.
/// Why:
///     The Unix listener asks its handler for a silent client to end,
///     and Windows answers the same shape before its listener is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ConnectionHandler { handle(connection: Connection): void; endLongestSilent(): boolean; }
/// ```
pub trait ConnectionHandler: Send + Sync + 'static {
    /// Runs `connection` on this handler's own handler thread.
    fn handle(
        &self,
        connection: Connection,
    );

    /// Ends the client that has said nothing longest and answers whether one was ended.
    fn end_longest_silent(&self) -> bool {
        return false;
    }
}

/// What:
///     A handle another thread keeps to stop the accepting.
/// Why:
///     The accepting thread has to be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Stop = Record<string, never>;
/// ```
#[derive(Clone)]
pub struct Stop;

/// Stopping the listener.
impl Stop {
    /// What:
    ///     Asks the listener to close its socket and returns once it is closed.
    /// Why:
    ///     A server of a newer build can take the address as soon as this returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stopAndWait(): Promise<void>
    /// ```
    pub fn stop_and_wait(&self) {}
}

/// What:
///     Binds the server's socket.
/// Why:
///     Of two servers that start at once exactly one gets the address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listen(address: Address): Listener | undefined;
/// ```
pub fn listen(_address: &Address) -> io::Result<Option<Listener>> {
    return Err(not_built());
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
        return Stop;
    }

    /// What:
    ///     Hands each connection from this user to `handle` until a stop is asked.
    ///     `_most_handlers` is the number of handlers that may run at once.
    /// Why:
    ///     One thread accepts from start to end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async serve(mostHandlers: number, handle: (connection: Connection) => void): Promise<void>
    /// ```
    pub fn serve(
        self,
        _most_handlers: usize,
        _handle: impl Fn(Connection) + Send + Sync + 'static,
    ) -> io::Result<()> {
        return Err(not_built());
    }

    /// What:
    ///     Hands each connection from this user to a handler that can also end its longest silent client.
    /// Why:
    ///     The Unix listener serves this shape,
    ///     and Windows answers it before its listener is built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async serveWithHandler(mostHandlers: number, handle: ConnectionHandler): Promise<void>
    /// ```
    pub fn serve_with_handler(
        self,
        _most_handlers: usize,
        _handle: impl ConnectionHandler,
    ) -> io::Result<()> {
        return Err(not_built());
    }
}
