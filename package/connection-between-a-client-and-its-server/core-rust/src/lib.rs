//! The connection between a program's client and its server,
//! one for each account.
//!
//! A program uses this crate when its client talks to a server that keeps running for the account:
//! the address made from the program's name and the account's private folder,
//! a server that accepts many clients at once,
//! a client that connects or reports that nobody answers,
//! both sides refusing a peer of another user,
//! bounded messages between the sides,
//! open files passed across on Linux and macOS,
//! and an end of the conversation noticed at once on both sides.
//!
//! On Linux the socket is abstract,
//! held by the kernel,
//! so nothing stays behind when a server dies.
//! On macOS it is a socket file in a private folder of the account,
//! and a dead server's file is replaced
//! the way the Git program replaces its commit service's.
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
//! - `connection_on_unix.rs` / `connection_on_windows.rs`:
//!   the socket and who is on it,
//!   behind the one module name `connection`.
//! - `connection_tests.rs` and `messages_tests.rs`:
//!   the tests of the files they belong to,
//!   kept beside them.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The connection between a client and its server.
/// What:
///     `#[path = "..."] pub mod name;` makes the named file a module of this crate under that module name,
///     and `pub` offers it to the programs.
/// Why:
///     Each file's name says which system takes it,
/// and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as connection from './connection_on_unix.ts';
/// ```
#[cfg(unix)]
#[path = "connection_on_unix.rs"]
pub mod connection;
/// The Windows connection,
/// not built yet.
#[cfg(windows)]
#[path = "connection_on_windows.rs"]
pub mod connection;
/// A program's own lines on standard error.
pub mod lines_written_to_standard_error;
/// How a list of fields travels.
pub mod messages;
