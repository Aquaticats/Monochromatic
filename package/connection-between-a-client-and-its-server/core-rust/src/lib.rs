//! The connection between a program's client and its server,
//! one for each account.
//!
//! A program uses this crate when its client talks to a server that keeps running for the account:
//! the address made from the program's name and the account's private folder,
//! a server that accepts many clients at once,
//! a client that connects within its caller's bound or reports that nobody answers,
//! both sides refusing a peer of another user,
//! bounded messages between the sides,
//! open files passed across on Linux and macOS,
//! and an end of the conversation noticed at once on both sides.
//!
//! On Linux the socket is abstract,
//! held by the kernel,
//! so nothing stays behind when a server dies.
//! On every Unix the path code works for a socket file,
//! and macOS uses it in a private folder of the account;
//! a dead server's file is replaced under a kernel lock that a killed holder releases.
//! On Windows nothing is built yet,
//! and every call answers with that sentence.
//!
//! It links no async runtime and nothing beyond the C library the platform gives it,
//! so a client built on it keeps that promise too.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `lines_written_to_standard_error.rs`:
//!   a program's own lines.
//! - `messages.rs`:
//!   how a list of fields travels.
//! - `connection_address_on_unix.rs`:
//!   the address made from a program's name and the account's folder.
//! - `connection_connect_within_a_bound_on_unix.rs`:
//!   the client's connect that ends at its caller's bound.
//! - `connection_on_unix.rs`:
//!   one connection,
//!   passing open files,
//!   who is on the other end and connecting.
//! - `connection_stop_on_unix.rs`:
//!   the handle another thread keeps to stop the listener.
//! - `connection_handler_on_unix.rs`:
//!   the handler shape,
//!   waiting for a client and winning a lost reserve back.
//! - `connection_listener_on_unix.rs`:
//!   the listening socket,
//!   taking over a dead server's socket file and accepting clients.
//! - `connection_on_windows.rs`:
//!   the Windows connection,
//!   not built yet.
//! - `connection.rs`:
//!   the `connection` module every system's programs call.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The address of a program's server on Unix.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module under that name.
/// Why:
///     The file's name says which system takes it,
/// and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connectionAddress from './connection_address_on_unix.ts';
/// ```
#[cfg(unix)]
#[path = "connection_address_on_unix.rs"]
mod connection_address_on_unix;
/// Connecting within the caller's bound on Unix.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module under that name.
/// Why:
///     The bounded connect stands beside the connection it answers for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connectionConnectWithinABound from './connection_connect_within_a_bound_on_unix.ts';
/// ```
#[cfg(unix)]
#[path = "connection_connect_within_a_bound_on_unix.rs"]
mod connection_connect_within_a_bound_on_unix;
/// The handler shape and reserve recovery of a Unix listener.
#[cfg(unix)]
#[path = "connection_handler_on_unix.rs"]
mod connection_handler_on_unix;
/// The listening side on Unix.
#[cfg(unix)]
#[path = "connection_listener_on_unix.rs"]
mod connection_listener_on_unix;
/// One connection on Unix.
#[cfg(unix)]
#[path = "connection_on_unix.rs"]
mod connection_on_unix;
/// The Windows connection,
/// not built yet.
#[cfg(windows)]
#[path = "connection_on_windows.rs"]
mod connection_on_windows;
/// The stop handle of a Unix listener.
#[cfg(unix)]
#[path = "connection_stop_on_unix.rs"]
mod connection_stop_on_unix;

/// The connection between a client and its server.
/// What:
///     `pub mod connection;` makes the file `connection.rs` a module and offers its re-exports.
/// Why:
///     Programs call it `connection` on every system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as connection from './connection.ts';
/// ```
pub mod connection;
/// A program's own lines on standard error.
pub mod lines_written_to_standard_error;
/// How a list of fields travels.
pub mod messages;
