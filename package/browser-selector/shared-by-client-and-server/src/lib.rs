//! What the browser selector's picker server and its client both use:
//! the words of the server program's command line,
//! the messages between the two,
//! the connection that carries them
//! and the desktop session they compare.
//!
//! It is a crate of its own because the client must load nothing beyond the C library,
//! and the picker's own library links GIO,
//! SQLite and Slint.
//!
//! What only Linux has stands in files whose names say so,
//! behind module names that do not,
//! so another system's file can take the place of each.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_line_of_the_server_program.rs`:
//!   the server program's name and the argument that makes it the picker on its own.
//! - `lines_written_to_standard_error.rs`:
//!   a program's own lines.
//! - `messages_between_client_and_server.rs`:
//!   how a list of fields travels.
//! - `native_text_as_bytes_on_unix.rs`:
//!   paths and arguments as bytes.
//! - `requests_and_answers_of_client_and_server.rs`:
//!   what the client and the server say.
//! - `connection_between_client_and_server_on_linux.rs`:
//!   the socket and who is on it.
//! - `desktop_session_on_linux.rs`:
//!   which desktop session a program runs on,
//!   and whether Wayland is offered.
//! - `file_pages_asked_of_a_helper_on_linux.rs`:
//!   what a waiting server asks a helper program to hold in memory.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The connection between the client and the server.
/// What:
///     `#[path = "..."] pub mod name;` makes the named file a module of this crate under that module name,
///     and `pub` offers it to the programs.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as connectionBetweenClientAndServer from './connection_between_client_and_server_on_linux.ts';
/// ```
#[path = "connection_between_client_and_server_on_linux.rs"]
pub mod connection_between_client_and_server;
/// The desktop session a program runs in.
#[path = "desktop_session_on_linux.rs"]
pub mod desktop_session;
/// What a waiting server asks a helper program to hold in memory.
/// What:
///     `#[path = "..."] pub mod name;` makes the named file a module under that name,
///     and `pub` offers it to the programs.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as filePagesAskedOfAHelper from './file_pages_asked_of_a_helper_on_linux.ts';
/// ```
#[path = "file_pages_asked_of_a_helper_on_linux.rs"]
pub mod file_pages_asked_of_a_helper;
/// The operating system's text as bytes.
#[path = "native_text_as_bytes_on_unix.rs"]
pub mod native_text;

/// The server program's name and command line.
/// What:
///     `pub mod name;` makes the file of that name a module of this crate and offers it to the programs.
/// Why:
///     The client starts the program that the server's build makes,
///     so both sides spell these words in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as commandLineOfTheServerProgram from './command_line_of_the_server_program.ts';
/// ```
pub mod command_line_of_the_server_program;
/// A program's own lines on standard error.
pub mod lines_written_to_standard_error;
/// How a list of fields travels.
pub mod messages_between_client_and_server;
/// What the client and the server say to each other.
pub mod requests_and_answers_of_client_and_server;
