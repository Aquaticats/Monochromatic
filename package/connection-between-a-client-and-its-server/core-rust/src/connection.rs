//! The connection between a program's client and its server,
//! offered under one module name on every system.

/// The address and runtime folder of the account on Unix.
/// What:
///     `pub use` re-exports the names other folders call under `connection`.
/// Why:
///     A caller writes `connection::address_for` on every Unix system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Address, addressFor, addressOfThisLogin, runtimeFolder } from './connection_address_on_unix.ts';
/// ```
#[cfg(unix)]
pub use crate::connection_address_on_unix::{
    Address,
    address_for,
    address_of_this_login,
    runtime_folder,
};
/// The handler shape of a Unix listener's clients.
#[cfg(unix)]
pub use crate::connection_handler_on_unix::ConnectionHandler;
/// The listening socket of a Unix listener.
#[cfg(unix)]
pub use crate::connection_listener_on_unix::{
    Listener,
    listen,
};
/// One end of a conversation and the client's connect on Unix.
#[cfg(unix)]
pub use crate::connection_on_unix::{
    Connection,
    connect,
};
/// The calls Windows offers,
/// each answering that the connection is not built yet.
/// What:
///     `pub use` re-exports each name by hand,
/// so a path still shows which file defines it.
/// Why:
///     A program compiled on Windows finds the same names as on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Address, Connection, Listener, Stop, address_for, address_of_this_login, connect, listen, runtime_folder } from './connection_on_windows.ts';
/// ```
#[cfg(windows)]
pub use crate::connection_on_windows::{
    Address,
    Connection,
    ConnectionHandler,
    Listener,
    Stop,
    address_for,
    address_of_this_login,
    connect,
    listen,
    runtime_folder,
};
/// The stop handle of a Unix listener.
#[cfg(unix)]
pub use crate::connection_stop_on_unix::Stop;
