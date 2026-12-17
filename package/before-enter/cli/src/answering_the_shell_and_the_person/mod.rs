//! What:
//! Talks to the shell and to the person:
//! the command line,
//! the hooks,
//! the answer and the notifications.
//! Why:
//! This is the only part that prints or remembers anything,
//! so the rest can be tested without a shell.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `answer_for_the_hook.rs`
//! - `desktop_notification.rs`
//! - `mistakes_already_shown.rs`
//! - `hook_text_for_each_shell.rs`
//! - `running_the_command_line.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './answer_for_the_hook';
//! export * from './desktop_notification';
//! export * from './mistakes_already_shown';
//! export * from './hook_text_for_each_shell';
//! export * from './running_the_command_line';
//! ```

/// Writes the answer in the layout the hook reads.
pub mod answer_for_the_hook;

/// Shows a warning on the desktop.
pub mod desktop_notification;

/// Remembers which mistakes a shell session was told.
pub mod mistakes_already_shown;

/// Holds the code that each shell runs at startup.
pub mod hook_text_for_each_shell;

/// Runs `init`,
/// `check` and `explain`.
pub mod running_the_command_line;
