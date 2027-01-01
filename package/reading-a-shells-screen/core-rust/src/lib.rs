//! What:
//!  Test support that starts a shell on a pseudo-terminal,
//!  feeds its bytes to an emulated terminal,
//!  and reads the screen a person would see.
//! Why:
//!  A test of a shell hook must type into a real interactive shell on a controlling terminal,
//!  and only the screen rows tell what a person sees there.
//!  The same session,
//!  screen snapshot and terminal answers stood as copies in two packages,
//!  and this package is their one home (AGENTS.md rule XPK).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_screen_of_a_shell_session.rs`:
//!   one screen's rows,
//!   wrap marks and cursor position.
//! - `answers_to_what_a_shell_asks_its_terminal.rs`:
//!   the answers to cursor position,
//!   color and size queries.
//! - `a_shell_session_on_a_pseudo_terminal.rs`:
//!   the running shell,
//!   sending text,
//!   waiting and its clean end.
//! - `changing_the_window_size_of_a_shell_session.rs`:
//!   gives a running session a window of another size.
//! - `starting_a_shell_on_a_pseudo_terminal.rs`:
//!   the program,
//!   its arguments,
//!   environment and screen size to start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './the_screen_of_a_shell_session.ts';
//! export * from './answers_to_what_a_shell_asks_its_terminal.ts';
//! export * from './a_shell_session_on_a_pseudo_terminal.ts';
//! export * from './changing_the_window_size_of_a_shell_session.ts';
//! export * from './starting_a_shell_on_a_pseudo_terminal.ts';
//! ```

// What:
// The whole crate exists only on Unix, where these pseudo-terminal calls exist.
// Why:
// Windows uses a pseudo console through `portable-pty`, which each Windows test fixture drives itself.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') { /* the module is empty */ }
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The screen snapshot and its text helpers.
mod the_screen_of_a_shell_session;

/// The listener that answers what a shell asks its terminal.
mod answers_to_what_a_shell_asks_its_terminal;

/// One running shell on a pseudo-terminal and its emulated screen.
mod a_shell_session_on_a_pseudo_terminal;

/// Gives a running session a window of another size.
mod changing_the_window_size_of_a_shell_session;

/// The values needed to start a shell on a pseudo-terminal.
mod starting_a_shell_on_a_pseudo_terminal;

/// Hands out the snapshot of one emulated screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ScreenSnapshot } from './the_screen_of_a_shell_session.ts';
/// ```
pub use crate::the_screen_of_a_shell_session::ScreenSnapshot;

/// Hands out one running shell on a pseudo-terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ScreenSession } from './a_shell_session_on_a_pseudo_terminal.ts';
/// ```
pub use crate::a_shell_session_on_a_pseudo_terminal::ScreenSession;

/// Hands out what is needed to start a shell on a pseudo-terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { ShellToStart } from './starting_a_shell_on_a_pseudo_terminal.ts';
/// ```
pub use crate::starting_a_shell_on_a_pseudo_terminal::ShellToStart;

/// Hands out the function that starts a shell on a pseudo-terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { startShell } from './starting_a_shell_on_a_pseudo_terminal.ts';
/// ```
pub use crate::starting_a_shell_on_a_pseudo_terminal::start_shell;
