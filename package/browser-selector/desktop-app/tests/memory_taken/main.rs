#![allow(
    dead_code,
    reason = "this test uses part of the composed wayland test's harness; its unused helpers serve that test's other files"
)]
//! Tests of what a waiting picker server keeps in memory for its next window,
//! run by the task `test.memory-taken` of this package:
//! the real server and its helpers in one cgroup of their own,
//! its memory reclaimed until nothing more goes,
//! and the major page faults of its windows counted.
//!
//! The helpers here are the real files of the wayland test,
//! so this test needs what that harness needs and nothing more.

/// The fixture browsers of a disposable home.
/// What:
///     `mod name;` makes the file of that name part of this test program.
/// Why:
///     The composed test's helpers make a home with browsers for the picker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fixtures.ts';
/// ```
#[path = "../picker_in_a_nested_wayland_session/fixtures.rs"]
mod fixtures;
/// A desktop for the real client.
/// What:
///     `running_client` gives the test a disposable home,
///     runtime folder and compositor.
/// Why:
///     The server runs in a real headless session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './running_client.ts';
/// ```
#[path = "../picker_in_a_nested_wayland_session/running_client.rs"]
mod running_client;
/// A compositor hosting a program and the server's answers.
/// What:
///     `running_server` starts the headless compositor and answers the server's messages.
/// Why:
///     The test starts the real server in the compositor itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './running_server.ts';
/// ```
#[path = "../picker_in_a_nested_wayland_session/running_server.rs"]
mod running_server;
/// The pages a waiting server's next window needs kept in memory.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module under that module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './server_pages_in_memory_on_linux.ts';
/// ```
#[path = "server_pages_in_memory_on_linux.rs"]
mod server_pages_in_memory;
