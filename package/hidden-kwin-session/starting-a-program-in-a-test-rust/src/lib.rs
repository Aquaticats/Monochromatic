//! A hidden KWin for a test:
//! a KWin with no screen and folders,
//! display and session bus of its own,
//! and what a test reads there:
//! how long threads ran and waited,
//! what a program's first window went through,
//! and which files and programs it opened.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `scheduler_times.rs`:
//!   how long each thread ran and waited for a processor.
//! - `major_page_faults.rs`:
//!   how often a process waited for memory to come from the disk.
//! - `messages_of_wayland_debug.rs`:
//!   the lines of `WAYLAND_DEBUG` as records.
//! - `window_seen_in_messages.rs`:
//!   one new window followed through them.
//! - `files_and_programs_opened.rs`:
//!   what `strace` saw opened and run.
//! - `private_session_bus.rs`:
//!   a D-Bus session bus of a test's own.
//! - `activation_token.rs`:
//!   a permission to take the focus.
//! - `kwin_fake_input.rs`:
//!   keys sent through KWin's fake input protocol.
//! - `kwin_for_a_test.rs`:
//!   the hidden KWin.

// What:     `#![cfg(...)]` compiles the whole crate only where the condition holds; `target_os = "linux"` is
//           that condition.
// Why:      KWin, `/proc` and `strace` are Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent: a module has no platform condition.
// ```
#![cfg(target_os = "linux")]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// A permission to take the focus.
pub mod activation_token;
/// Files and programs opened.
pub mod files_and_programs_opened;
/// The Qt 6 probe and KWin window report script used by the input method test.
pub mod ime_probe;
/// Keys through KWin's fake input protocol.
pub mod kwin_fake_input;
/// The hidden KWin.
pub mod kwin_for_a_test;
/// Waits for memory from the disk.
pub mod major_page_faults;
/// The lines of `WAYLAND_DEBUG`.
pub mod messages_of_wayland_debug;
/// The session's bus.
pub mod private_session_bus;
/// How long threads ran and waited.
pub mod scheduler_times;
/// One new window.
pub mod window_seen_in_messages;
