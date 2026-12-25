//! Tests of the picker server,
//! its client and the picker on its own,
//! each running the real programs inside the headless nested compositor with a runtime folder and a home of its own.
//! Run through `pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.wayland`,
//! which builds the compositor first;
//! the tests that need no compositor run with the `test` task.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `fixtures.rs`:
//!   the fixture browsers of a disposable home.
//! - `running_server.rs`:
//!   a compositor hosting a program,
//!   and a client's side of the server played by the test.
//! - `running_client.rs`:
//!   a desktop for the real client.
//! - `client_file_in_memory_on_linux.rs`:
//!   the client's file kept in memory while the server runs.
//! - `server_pages_in_memory_on_linux.rs`:
//!   the pages a waiting server's next window needs kept in memory.
//! - `choosing_a_row.rs`:
//!   what a choice answers and what the browser gets.
//! - `windows_of_requests.rs`:
//!   several windows,
//!   cancelling,
//!   closing and vanishing.
//! - `server_lifetime.rs`:
//!   another build,
//!   the idle stop,
//!   a second server and a lost compositor.
//! - `the_picker_on_its_own.rs`:
//!   the picker without a server.
//! - `without_a_compositor.rs`:
//!   what needs no window.
//! - `the_client.rs`:
//!   how a link travels through the real client and server.
//! - `server_replacements.rs`:
//!   what the client does when it cannot use the server it meets.

/// What:
///     `mod name;` makes the file of that name part of this test program.
/// Why:
///     The tests are spread over files by what they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './choosing_a_row.ts';
/// ```
mod choosing_a_row;
/// The fixture browsers.
mod fixtures;
/// A server in its compositor.
mod running_server;
/// A desktop for the real client.
mod running_client;
/// The client's file kept in memory while the server runs.
///
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this test program under that
///     module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './client_file_in_memory_on_linux.ts';
/// ```
#[path = "client_file_in_memory_on_linux.rs"]
mod client_file_in_memory;
/// The pages a waiting server's next window needs kept in memory.
///
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this test program under that
///     module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './server_pages_in_memory_on_linux.ts';
/// ```
#[path = "server_pages_in_memory_on_linux.rs"]
mod server_pages_in_memory;
/// What the client does when it cannot use a server.
mod server_replacements;
/// The real client with the real server.
mod the_client;
/// The server's life.
mod server_lifetime;
/// The picker that runs on its own.
mod the_picker_on_its_own;
/// The windows of requests.
mod windows_of_requests;
/// What needs no window.
mod without_a_compositor;
