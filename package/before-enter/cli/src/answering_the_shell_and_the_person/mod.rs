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
//! - `fitting_text_into_rows.rs`
//! - `laying_out_the_question.rs`
//! - `keys_in_the_newer_encodings.rs`
//! - `asking_on_the_terminal.rs`
//! - `asking_about_a_held_line.rs`
//! - `hook_text_for_each_shell.rs`
//! - `running_the_command_line.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './answer_for_the_hook';
//! export * from './desktop_notification';
//! export * from './mistakes_already_shown';
//! export * from './fitting_text_into_rows';
//! export * from './laying_out_the_question';
//! export * from './keys_in_the_newer_encodings';
//! export * from './asking_on_the_terminal';
//! export * from './asking_about_a_held_line';
//! export * from './hook_text_for_each_shell';
//! export * from './running_the_command_line';
//! ```

/// Writes the answer in the layout the hook reads.
pub mod answer_for_the_hook;

/// Shows a warning on the desktop.
pub mod desktop_notification;

/// Remembers which mistakes a shell session was told.
pub mod mistakes_already_shown;

/// Cuts texts into rows that a terminal can show.
pub mod fitting_text_into_rows;

/// Writes the question about a held line as rows of text.
pub mod laying_out_the_question;

/// Translates keys from the newer encodings of terminals into the classic one.
pub mod keys_in_the_newer_encodings;

/// Shows the question and waits for the answer.
pub mod asking_on_the_terminal;

/// Asks about a held line and words the decision for the hook.
pub mod asking_about_a_held_line;

/// Holds the code that each shell runs at startup.
pub mod hook_text_for_each_shell;

/// Runs `init`,
/// `check` and `explain`.
pub mod running_the_command_line;
