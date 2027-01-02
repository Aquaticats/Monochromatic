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
//! - `font_thread_of_the_server.rs`:
//!   which thread opens the installed fonts.
//! - `fixtures.rs`:
//!   the fixture browsers of a disposable home.
//! - `running_server.rs`:
//!   a compositor hosting a program,
//!   and a client's side of the server played by the test.
//! - `running_client.rs`:
//!   a desktop for the real client.
//! - `client_file_in_memory_on_linux.rs`:
//!   the client's file kept in memory while the server runs.
//! - `choosing_a_row.rs`:
//!   what a choice answers and what the browser gets.
//! - `browser_list_followed.rs`:
//!   the browser list kept in memory and read again after its folders change.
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
//! - `the_client_ends.rs`:
//!   cancelling the real client and a killed client.
//! - `server_replacements.rs`:
//!   what the client does when it cannot use the server it meets.

/// The browser list kept in memory and followed.
mod browser_list_followed;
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
/// The client's file kept in memory while the server runs.
///
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this test program under that module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './client_file_in_memory_on_linux.ts';
/// ```
#[path = "client_file_in_memory_on_linux.rs"]
mod client_file_in_memory;
/// The fixture browsers.
mod fixtures;
/// Which thread of the server reads the fonts.
mod font_thread_of_the_server;
/// A desktop for the real client.
mod running_client;
/// A server in its compositor.
mod running_server;
/// The server's life.
mod server_lifetime;
/// What the client does when it cannot use a server.
mod server_replacements;
/// The real client with the real server.
mod the_client;
/// The real client's ending.
mod the_client_ends;
/// The picker that runs on its own.
mod the_picker_on_its_own;
/// The shared check of the six states against the real server program.
mod the_server_answers_in_every_state;
/// The windows of requests.
mod windows_of_requests;
/// What needs no window.
mod without_a_compositor;
